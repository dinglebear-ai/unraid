//! One long piece of work at a time, which goes on after the reply.

use std::{
    panic::{AssertUnwindSafe, catch_unwind},
    sync::{
        Arc, Mutex, MutexGuard, PoisonError,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

use chrono::{DateTime, SecondsFormat, Utc};
use serde_json::{Value, json};

use super::{
    protocol::{ErrorCode, HostError},
    storage::{Locations, Storage},
};

const LIMIT: Duration = Duration::from_secs(4 * 60 * 60);
/// A disk or pool keeps at least this much of its space free.
const KEEP_FREE_PERCENT: u64 = 5;
/// The same for the folder that is written to. A ZFS dataset reports only its own
/// data and the free space as its size, so a percentage says little there.
const KEEP_FREE_BYTES: u64 = 5 << 30;

#[derive(Debug, Default)]
pub(super) struct Tasks {
    /// The last one, running or not. A restart of the helper forgets it.
    last: Mutex<Option<Arc<Task>>>,
}

#[derive(Debug)]
pub(super) struct Task {
    id: String,
    what: String,
    started_at: DateTime<Utc>,
    started: Instant,
    cancelled: AtomicBool,
    step: Mutex<String>,
    result: Mutex<Option<Result<Value, HostError>>>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Tasks {
    pub fn start(
        &self,
        what: String,
        work: impl FnOnce(&Task) -> Result<Value, HostError> + Send + 'static,
    ) -> Result<Value, HostError> {
        let mut last = lock(&self.last);
        if let Some(running) = last.as_ref().filter(|task| task.is_running()) {
            return Err(HostError::new(
                ErrorCode::Unavailable,
                format!(
                    "Only one of these runs at a time, and this is still going: {}.",
                    running.what
                ),
            ));
        }
        let task = Arc::new(Task {
            id: format!("task-{}", Utc::now().timestamp_millis()),
            what,
            started_at: Utc::now(),
            started: Instant::now(),
            cancelled: AtomicBool::new(false),
            step: Mutex::new("starting".to_owned()),
            result: Mutex::new(None),
        });
        let worker = Arc::clone(&task);
        std::thread::Builder::new()
            .name("task".into())
            .spawn(move || {
                let result =
                    catch_unwind(AssertUnwindSafe(|| work(&worker))).unwrap_or_else(|_| {
                        Err(HostError::new(
                            ErrorCode::Internal,
                            "It crashed. The helper's log says why.",
                        ))
                    });
                tracing::info!(id = %worker.id, what = %worker.what, ?result, "task ended");
                *lock(&worker.result) = Some(result);
            })
            .map_err(|error| HostError::new(ErrorCode::Internal, error.to_string()))?;
        let reply = json!({"started": true, "task": task.describe()});
        *last = Some(task);
        Ok(reply)
    }

    pub fn status(&self) -> Value {
        match lock(&self.last).as_ref() {
            Some(task) => task.describe(),
            None => json!({"state": "none", "note": "Nothing has run since the helper started."}),
        }
    }

    /// Without an ID it cancels whatever runs.
    pub fn cancel(&self, id: Option<&str>) -> Result<Value, HostError> {
        if let Some(task) = lock(&self.last).as_ref() {
            if id.is_some_and(|id| id != task.id) {
                return Err(HostError::new(
                    ErrorCode::NotFound,
                    format!(
                        "That job isn't the last one any more, so nothing was cancelled. The last \
                         one is {}: {}.",
                        task.id, task.what
                    ),
                ));
            }
            task.cancelled.store(true, Ordering::Relaxed);
        }
        Ok(self.status())
    }

    /// Stop what is running and give it a moment to tidy up, for when the helper
    /// itself is stopping.
    pub fn stop_all(&self) {
        let last = lock(&self.last).clone();
        if let Some(task) = last {
            task.cancelled.store(true, Ordering::Relaxed);
            let until = Instant::now() + Duration::from_secs(4);
            while task.is_running() && Instant::now() < until {
                std::thread::sleep(Duration::from_millis(50));
            }
        }
    }
}

impl Task {
    fn is_running(&self) -> bool {
        lock(&self.result).is_none()
    }

    pub fn step(&self, step: impl Into<String>) {
        *lock(&self.step) = step.into();
    }

    /// Whether to go on. Long steps ask this all the time.
    pub fn check(&self, space: &Space) -> Result<(), HostError> {
        let stop = |why: String| Err(HostError::new(ErrorCode::Unavailable, why));
        if self.cancelled.load(Ordering::Relaxed) {
            return stop("It was cancelled.".to_owned());
        }
        if self.started.elapsed() > LIMIT {
            return stop("It took more than 4 hours and was stopped.".to_owned());
        }
        match space.short_of() {
            Some(disk) => stop(format!("{disk} is nearly full, so it was stopped.")),
            None => Ok(()),
        }
    }

    fn describe(&self) -> Value {
        let result = lock(&self.result);
        let (state, outcome) = match result.as_ref() {
            None => ("running", json!({"step": *lock(&self.step)})),
            Some(Ok(value)) => ("done", value.clone()),
            Some(Err(error)) => ("failed", json!({"error": error.message})),
        };
        json!({
            "id": self.id,
            "what": self.what,
            "state": state,
            "started_at": self.started_at.to_rfc3339_opts(SecondsFormat::Secs, true),
            "result": outcome,
        })
    }
}

/// Where work that writes needs room. The default is for work that only reads or
/// deletes.
#[derive(Default)]
pub(super) struct Space {
    /// The disks and pools that had room when the work began, and their size.
    disks: Vec<(String, std::path::PathBuf, u64)>,
    /// The folder that is written to.
    target: Option<std::os::fd::OwnedFd>,
}

impl Space {
    /// Refuses at once if `target` has no room.
    pub fn for_writing(
        locations: &Locations,
        storage: &Storage,
        target: &std::os::fd::OwnedFd,
    ) -> Result<Self, HostError> {
        let failed =
            |error: std::io::Error| HostError::new(ErrorCode::Unavailable, error.to_string());
        let mut all = Self {
            target: Some(target.try_clone().map_err(failed)?),
            disks: storage
                .disks
                .iter()
                .filter(|disk| disk.mounted)
                .map(|disk| {
                    let size = disk.size_bytes.unwrap_or(0);
                    (disk.name.clone(), locations.mnt.join(&disk.name), size)
                })
                .collect(),
        };
        if all.target_is_short() {
            return Err(HostError::new(
                ErrorCode::Unavailable,
                "There is too little space left where this would write, so nothing was done.",
            ));
        }
        all.disks.retain(|(_, path, size)| !is_full(path, *size));
        Ok(all)
    }

    fn target_is_short(&self) -> bool {
        let found = self.target.as_ref().map(rustix::fs::fstatvfs);
        found.is_some_and(|disk| disk.is_ok_and(|disk| is_short(&disk, 0, KEEP_FREE_BYTES)))
    }

    fn short_of(&self) -> Option<&str> {
        if self.target_is_short() {
            return Some("The disk it writes to");
        }
        self.disks
            .iter()
            .find(|(_, path, size)| is_full(path, *size))
            .map(|(name, ..)| name.as_str())
    }
}

/// `size` is what Unraid says, which for a ZFS pool is more than it reports itself.
fn is_full(path: &std::path::Path, size: u64) -> bool {
    rustix::fs::statvfs(path).is_ok_and(|disk| is_short(&disk, size, 0))
}

fn is_short(disk: &rustix::fs::StatVfs, size: u64, at_least: u64) -> bool {
    let size = disk.f_blocks.saturating_mul(disk.f_frsize).max(size);
    let keep = (size / 100 * KEEP_FREE_PERCENT).max(at_least);
    disk.f_bavail.saturating_mul(disk.f_frsize) < keep
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wait(tasks: &Tasks) -> Value {
        for _ in 0..200 {
            let status = tasks.status();
            if status["state"] != "running" {
                return status;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        panic!("it never ended");
    }

    #[test]
    fn one_runs_at_a_time_and_can_be_cancelled() {
        let tasks = Tasks::default();
        tasks
            .start("first".into(), |task| {
                loop {
                    task.check(&Space::default())?;
                    std::thread::sleep(Duration::from_millis(5));
                }
            })
            .unwrap();
        let second = tasks.start("second".into(), |_| Ok(Value::Null));
        assert!(second.unwrap_err().message.contains("first"));
        assert!(tasks.cancel(Some("task-0")).is_err());
        assert_eq!(tasks.status()["state"], "running");
        let id = tasks.status()["id"].as_str().unwrap().to_owned();
        tasks.cancel(Some(&id)).unwrap();
        assert_eq!(wait(&tasks)["result"]["error"], "It was cancelled.");
    }

    #[test]
    fn a_zfs_pool_counts_as_full_by_its_real_size() {
        let mut disk = rustix::fs::statvfs("/").unwrap();
        // 10 GB of its own data, and 20 GB free in a pool of 1 TB.
        (disk.f_frsize, disk.f_blocks, disk.f_bavail) = (1_000_000, 30_000, 20_000);
        assert!(!is_short(&disk, 0, 0));
        assert!(is_short(&disk, 1_000_000_000_000, 0));
        disk.f_bavail = 4_000;
        assert!(is_short(&disk, 0, KEEP_FREE_BYTES));
    }

    #[test]
    fn a_crash_ends_the_task_and_not_the_helper() {
        let tasks = Tasks::default();
        tasks.start("bad".into(), |_| panic!("on purpose")).unwrap();
        assert_eq!(wait(&tasks)["state"], "failed");
        tasks.start("good".into(), |_| Ok(json!({"a": 1}))).unwrap();
        assert_eq!(wait(&tasks)["result"]["a"], 1);
    }
}
