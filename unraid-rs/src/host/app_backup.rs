//! Backups of one app: its data folders and its template.
//!
//! The app is stopped meanwhile and started again whatever happens. Backups
//! hold passwords, so only root can open them. Nothing here deletes a backup.

use std::{
    ffi::OsString,
    fs::{self, File, OpenOptions},
    io::{ErrorKind, Read, Write},
    os::{fd::OwnedFd, unix::fs::OpenOptionsExt},
    path::{Path, PathBuf},
};

use rusqlite::{Connection, OpenFlags};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::{
    docker::{App, Docker},
    folders::{self, Place, existing_private, path_of, private, reaches},
    program::run_long,
    protocol::{ErrorCode, HostError},
    storage::{Locations, Storage, known_version},
    tasks::{Space, Task, Tasks},
};

/// In the share that the backups go to.
pub(super) const FOLDER: &str = "runraid-backups";
/// In the appdata folder, for unpacking. It is emptied before and after use. For an
/// app on its own ZFS dataset it is in there, and is taken away afterwards.
const WORK: &str = ".runraid-work";
/// Starts the name of the folder that keeps what a restore replaced in a dataset.
const KEPT: &str = ".before-restore-";
/// Starts the name of a backup that isn't complete.
const PART: &str = ".part-";
const MANIFEST: &str = "backup.json";
const TEMPLATE: &str = "template.xml";
const MAX_NOTES: usize = 30;
const MAX_MANIFEST: u64 = 256 * 1024;
const MAX_DATABASES: usize = 500;
/// How often and how long to try starting an app that was left stopped. After a
/// start of the array, Docker needs a while.
const TRIES: u32 = 20;
const BETWEEN_TRIES: std::time::Duration = std::time::Duration::from_secs(15);

#[derive(Debug, Clone)]
pub(super) struct Sources {
    pub docker: PathBuf,
    pub docker_config: PathBuf,
    pub templates: PathBuf,
    /// The settings of the Appdata Backup plugin.
    pub plugin_config: PathBuf,
    /// Holds the ID of an app that is stopped for now.
    pub stopped: PathBuf,
    /// Holds the ID of an app whose folders are being swapped, and what to tell its
    /// owner if that is cut off. The app must not start on a mix of old and new.
    pub half_restored: PathBuf,
}

impl Default for Sources {
    fn default() -> Self {
        Self {
            docker: "/var/run/docker.sock".into(),
            docker_config: "/boot/config/docker.cfg".into(),
            templates: "/boot/config/plugins/dockerMan/templates-user".into(),
            plugin_config: "/boot/config/plugins/appdata.backup/config.json".into(),
            stopped: "/var/run/unraid-mcp/stopped-app".into(),
            half_restored: "/var/run/unraid-mcp/half-restored".into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Manifest {
    app: String,
    image: String,
    created: String,
    template: bool,
    folders: Vec<Archive>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Archive {
    /// Where the folder was, such as `/mnt/user/appdata/plex`.
    path: PathBuf,
    file: String,
    sha256: String,
}

fn fail(message: impl Into<String>) -> HostError {
    HostError::new(ErrorCode::Unavailable, message)
}

fn io(what: &str) -> impl Fn(std::io::Error) -> HostError + '_ {
    move |error| fail(format!("{what}: {error}"))
}

/// A file name of ours, never a path.
fn is_plain(name: &str) -> bool {
    !name.is_empty() && !name.starts_with('.') && !name.contains(['/', '\0'])
}

// ── what there is to back up ──────────────────────────────────────────────────

struct Plan {
    app: App,
    folders: Vec<Place>,
    template: Option<PathBuf>,
    left_out: Vec<String>,
    /// Other running apps that have the folders too, or can change what is in them.
    shared_with: Vec<String>,
    /// The app is running and can change what is unpacked beside its folders.
    reaches_beside: bool,
    /// Every app, for who else can open the backups.
    others: Vec<App>,
}

/// Each folder once, in a fixed order.
fn distinct(mut folders: Vec<Place>) -> Vec<Place> {
    // An app can have one folder twice: on its pool, and through /mnt/user, which
    // shows the pools and disks as one. Then the second counts for both.
    let all = folders.clone();
    for folder in &mut folders {
        if all
            .iter()
            .any(|other| other.root == "user" && other.overlaps(folder))
        {
            folder.root = "user".to_owned();
        }
    }
    // A folder inside another one is in its archive already.
    let all = folders.clone();
    folders.retain(|one| {
        !all.iter().any(|other| {
            other.root == one.root && other.rest != one.rest && one.rest.starts_with(&other.rest)
        })
    });
    folders.sort_by(|a, b| (&a.root, &a.rest).cmp(&(&b.root, &b.rest)));
    folders.dedup();
    folders
}

impl Plan {
    fn new(locations: &Locations, sources: &Sources, name: &str) -> Result<Self, HostError> {
        let appdata = folders::appdata(&locations.mnt, &sources.docker_config)?;
        let mut apps = Docker::new(&sources.docker)?.apps()?;
        let Some(found) = apps.iter().position(|app| app.name == name) else {
            let names: Vec<&str> = apps.iter().map(|app| app.name.as_str()).collect();
            return Err(HostError::new(
                ErrorCode::NotFound,
                format!(
                    "There is no app {name:?}. This box has: {}.",
                    names.join(", ")
                ),
            ));
        };
        let app = apps.swap_remove(found);
        let (mut folders, mut left_out) = (Vec::new(), Vec::new());
        for mount in &app.mounts {
            let place = Place::parse(&locations.mnt, Path::new(&mount.source)).filter(|place| {
                mount.r#type == "bind"
                    && mount.writable
                    && place.share == appdata.share
                    && place.rest != appdata.rest
                    && place.rest.starts_with(&appdata.rest)
            });
            match place {
                // One that is missing stays, because a restore can bring it back.
                Some(place)
                    if fs::metadata(place.path(&locations.mnt))
                        .is_ok_and(|found| !found.is_dir()) =>
                {
                    left_out.push(format!("the file {} ({})", mount.source, mount.destination));
                }
                Some(place) => folders.push(place),
                None if mount.r#type == "volume" => {
                    left_out.push(format!("volume {} ({})", mount.name, mount.destination));
                }
                None => left_out.push(format!("{} ({})", mount.source, mount.destination)),
            }
        }
        let folders = distinct(folders);
        let shared_with = apps
            .iter()
            .filter(|other| other.running)
            .filter(|other| {
                other.mounts.iter().any(|mount| {
                    let source = Path::new(&mount.source);
                    let given = Place::parse(&locations.mnt, source);
                    folders.iter().any(|folder| {
                        given.as_ref().is_some_and(|given| given.overlaps(folder))
                            || (mount.writable && reaches(&locations.mnt, source, folder))
                    })
                })
            })
            .map(|other| other.name.clone())
            .collect();
        let beside = folders.iter().filter_map(|folder| {
            let (above, _) = folder.parent()?;
            Some(Place {
                rest: above.rest.join(WORK),
                ..above
            })
        });
        let reaches_beside = app.running
            && beside
                .into_iter()
                .any(|work| can_change(&app, &locations.mnt, &work));
        let template = sources.templates.join(format!("my-{}.xml", app.name));
        Ok(Self {
            template: (is_plain(&app.name) && template.is_file()).then_some(template),
            app,
            folders,
            left_out,
            shared_with,
            reaches_beside,
            others: apps,
        })
    }

    /// Apps that were given the share the backups go to. One that runs as root
    /// can open them, whatever their rights say.
    fn can_open(&self, mnt: &Path, target: &Place) -> Vec<&str> {
        let folder = Place {
            rest: FOLDER.into(),
            ..target.clone()
        };
        let can = |app: &&App| {
            let mut sources = app.mounts.iter().map(|mount| Path::new(&mount.source));
            sources.any(|source| reaches(mnt, source, &folder))
        };
        let all = std::iter::once(&self.app).chain(&self.others);
        all.filter(can).map(|app| app.name.as_str()).collect()
    }

    /// An app that runs as root could put a link in the way of what is unpacked, and
    /// have it written somewhere else on this box.
    fn ensure_alone(&self) -> Result<(), HostError> {
        let mut apps = self.shared_with.clone();
        if self.reaches_beside {
            apps.push(self.app.name.clone());
        }
        if apps.is_empty() {
            return Ok(());
        }
        Err(fail(format!(
            "These running apps use the same folders or can change them, so stop them first: {}.",
            apps.join(", ")
        )))
    }

    /// Refuse if the app was started, even for a moment, or changed since `before`.
    fn ensure_still_stopped(&self, before: &App) -> Result<(), HostError> {
        if self.app.id == before.id && !self.app.running && self.app.started_at == before.started_at
        {
            return Ok(());
        }
        Err(fail(format!(
            "Something started or changed {} meanwhile, so this can't be relied on.",
            self.app.name
        )))
    }

    /// Docker deletes some containers when they stop, and then nothing can start
    /// them again.
    fn ensure_it_can_stop(&self) -> Result<(), HostError> {
        if self.app.running && self.app.removed_when_stopped {
            return Err(fail(format!(
                "{} was made with --rm, so Docker would delete it when it is stopped. Take that out \
                 of its settings first.",
                self.app.name
            )));
        }
        Ok(())
    }

    /// Running apps that use this one's network, and lose it when this one stops.
    fn on_its_network(&self) -> Vec<&str> {
        let uses = |other: &&App| {
            other
                .network_mode
                .strip_prefix("container:")
                .is_some_and(|of| of == self.app.id || of == self.app.name)
        };
        let running = self.others.iter().filter(|other| other.running);
        running
            .filter(uses)
            .map(|other| other.name.as_str())
            .collect()
    }

    fn describe(&self, locations: &Locations, storage: &Storage) -> Value {
        let mnt = &locations.mnt;
        json!({
            "app": self.app.name,
            "stops_the_app": self.app.running,
            "folders": self.folders.iter().map(|place| place.path(mnt)).collect::<Vec<_>>(),
            "template": self.template.is_some(),
            "not_part_of_it": self.left_out,
            "running_apps_that_use_the_same_folders": self.shared_with,
            "apps_that_need_a_restart_after_it": self.on_its_network(),
            "stays_stopped_while_a_restore_unpacks": self.folders.iter().any(
                |place| dataset(place, locations, storage).is_some()),
            "cant_be_restored_from_here": self.with_mounts(locations, storage),
        })
    }

    /// Folders that have another file system in them. Those can't be swapped for a
    /// restored folder: what is mounted there would come back over it. A folder that
    /// is one ZFS dataset gets other contents instead.
    fn with_mounts(&self, locations: &Locations, storage: &Storage) -> Vec<PathBuf> {
        let has_one = |place: &&Place| {
            let disks = storage.disks.iter().map(|disk| disk.name.as_str());
            disks
                .filter(|disk| place.root == "user" || place.root == *disk)
                .chain([place.root.as_str()])
                .any(|root| {
                    let there = Place {
                        root: root.to_owned(),
                        ..(*place).clone()
                    };
                    storage.mounts.any_below(&there.path(&locations.mnt))
                })
        };
        let found = self
            .folders
            .iter()
            .filter(has_one)
            .filter(|place| dataset(place, locations, storage).is_none());
        found.map(|place| place.path(&locations.mnt)).collect()
    }
}

/// The folder on its own disk, if it is there only and is one ZFS dataset with
/// nothing else mounted in it.
fn dataset(place: &Place, locations: &Locations, storage: &Storage) -> Option<Place> {
    let on = |disk: &str| Place {
        root: disk.to_owned(),
        ..place.clone()
    };
    let mut found = storage
        .disks
        .iter()
        .filter(|disk| disk.mounted && (place.root == "user" || place.root == disk.name))
        .map(|disk| on(&disk.name))
        .filter(|there| there.path(&locations.mnt).symlink_metadata().is_ok());
    let (Some(one), None) = (found.next(), found.next()) else {
        return None;
    };
    let path = one.path(&locations.mnt);
    let is_one = storage
        .mounts
        .is_child_dataset(&locations.mnt.join(&one.root), &path)
        && !storage.mounts.any_inside(&path)
        && (place.root != "user" || !storage.mounts.any_below(&place.path(&locations.mnt)));
    is_one.then_some(one)
}

fn can_change(app: &App, mnt: &Path, place: &Place) -> bool {
    let mut given = app.mounts.iter().filter(|mount| mount.writable);
    given.any(|mount| reaches(mnt, Path::new(&mount.source), place))
}

/// How the app is after [`while_stopped`].
struct After {
    was_running: bool,
    /// Why it couldn't be started again.
    still_stopped: Option<String>,
}

impl After {
    fn tell(self, reply: &mut Value, app: &str) {
        reply["app_running"] = json!(self.was_running && self.still_stopped.is_none());
        if let Some(why) = self.still_stopped {
            reply["problem"] = json!(format!("This is done, but {app} IS STILL STOPPED. {why}"));
        }
    }
}

/// Keep the app stopped during `work`, and start it again whatever comes of it.
/// `work` gets a check of whether the app really stayed stopped.
fn while_stopped(
    locations: &Locations,
    sources: &Sources,
    plan: &Plan,
    task: &Task,
    alone: bool,
    work: impl FnOnce(&dyn Fn() -> Result<(), HostError>) -> Result<(), HostError>,
) -> Result<After, HostError> {
    // The plan can be hours old by now.
    let now = Plan::new(locations, sources, &plan.app.name)?;
    let app = &now.app;
    if app.id != plan.app.id || now.folders != plan.folders {
        return Err(fail(format!(
            "{} was changed meanwhile, so its data was left alone.",
            app.name
        )));
    }
    if alone {
        now.ensure_alone()?;
    }
    let still_stopped = || {
        let now = Plan::new(locations, sources, &app.name)?;
        now.ensure_still_stopped(app)?;
        if alone { now.ensure_alone() } else { Ok(()) }
    };
    if !app.running {
        return work(&still_stopped).map(|()| After {
            was_running: false,
            still_stopped: None,
        });
    }
    now.ensure_it_can_stop()?;
    // It runs, so its owner has dealt with a restore that was cut off earlier.
    if half_restored(sources, &app.id).is_some() {
        let _ = fs::remove_file(&sources.half_restored);
    }
    // The note below holds one app.
    if let Ok(id) = fs::read_to_string(&sources.stopped)
        && let Some(other) = now.others.iter().find(|other| other.id == id)
        && !other.running
    {
        return Err(fail(format!(
            "An earlier backup or restore left {} stopped. Start it first, so that it isn't forgotten.",
            other.name
        )));
    }
    let docker = Docker::new(&sources.docker)?;
    // If this process dies, the next one starts the app from this note.
    write_private(&sources.stopped, app.id.as_bytes())
        .map_err(io("Couldn't note which app gets stopped"))?;
    task.step(format!("stopping {}", app.name));
    let stopped = docker.set_running(&app.id, false);
    let stop_failed = stopped.is_err();
    let result = stopped.and_then(|()| {
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| work(&still_stopped)))
            .unwrap_or_else(|_| Err(fail("It crashed. The helper's log says why.")))
    });
    if let Some(half) = half_restored(sources, &app.id) {
        return Err(fail(match result {
            Err(error) => format!("{} {half}", error.message),
            Ok(()) => half,
        }));
    }
    task.step(format!("starting {}", app.name));
    let start = || {
        // It may still be stopping, and a start means nothing until it has.
        if stop_failed {
            docker.set_running(&app.id, false)?;
        }
        docker.set_running(&app.id, true)
    };
    let started = start().or_else(|_| start());
    if started.is_ok() {
        let _ = fs::remove_file(&sources.stopped);
    }
    match (result, started) {
        (result, Ok(())) => result.map(|()| After {
            was_running: true,
            still_stopped: None,
        }),
        (Ok(()), Err(error)) => Ok(After {
            was_running: true,
            still_stopped: Some(error.message),
        }),
        (Err(first), Err(second)) => Err(fail(format!(
            "{} Also, {} {}. {}",
            first.message,
            app.name,
            if stop_failed {
                "MAY BE STOPPED NOW"
            } else {
                "IS STILL STOPPED"
            },
            second.message
        ))),
    }
}

/// What to tell about the app `id` if its folders are a mix of old and restored ones.
fn half_restored(sources: &Sources, id: &str) -> Option<String> {
    let note = fs::read_to_string(&sources.half_restored).ok()?;
    let (of, text) = note.split_once('\n')?;
    (of == id).then(|| text.to_owned())
}

/// Whether the app was started after the note about it was written, which settles it.
fn started_since(note: &Path, app: &App) -> bool {
    let written = fs::metadata(note).and_then(|found| found.modified()).ok();
    let started = chrono::DateTime::parse_from_rfc3339(&app.started_at).ok();
    written
        .zip(started)
        .is_some_and(|(written, started)| started > chrono::DateTime::<chrono::Utc>::from(written))
}

/// Start an app that an earlier helper stopped and never started again.
pub(super) fn recover(sources: &Sources, tasks: &Tasks) {
    let Ok(id) = fs::read_to_string(&sources.stopped) else {
        return;
    };
    let sources = sources.clone();
    let what = "start an app that was left stopped".to_owned();
    let begun = tasks.start(what, move |task| {
        if let Some(half) = half_restored(&sources, &id) {
            return Err(fail(half));
        }
        let start = || {
            let docker = Docker::new(&sources.docker)?;
            // The owner may have started it, and may want it stopped by now.
            let apps = docker.apps()?;
            if let Some(app) = apps.iter().find(|app| app.id == id)
                && started_since(&sources.stopped, app)
            {
                return Ok(());
            }
            // It may still be stopping, and a start means nothing until it has.
            docker.set_running(&id, false)?;
            docker.set_running(&id, true)
        };
        let mut started = start();
        for _ in 1..TRIES {
            if started.is_ok() {
                break;
            }
            // An app that was made anew has another ID, so nothing is left to start.
            let apps = Docker::new(&sources.docker).and_then(|docker| docker.apps());
            if apps.is_ok_and(|apps| !apps.iter().any(|app| app.id == id)) {
                fs::remove_file(&sources.stopped).map_err(io("Couldn't clear the note"))?;
                return Ok(json!({"gone": id}));
            }
            task.check(&Space::default())?;
            std::thread::sleep(BETWEEN_TRIES);
            started = start();
        }
        started.map_err(|error| {
            fail(format!(
                "An app was stopped for a backup or restore and IS STILL STOPPED: container {id}. {}",
                error.message
            ))
        })?;
        fs::remove_file(&sources.stopped).map_err(io("Couldn't clear the note"))?;
        Ok(json!({"started": id}))
    });
    if let Err(error) = begun {
        tracing::error!(%error, "couldn't look after an app that was left stopped");
    }
}

fn write_private(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let _ = fs::remove_file(path);
    let mut file = new_file(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}

fn new_file(path: &Path) -> std::io::Result<File> {
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)
}

/// Remove what an interrupted run left in one of our own folders.
fn sweep(folder: &OwnedFd, prefix: &str) -> Result<(), HostError> {
    let failed = io("Couldn't clear old files");
    for entry in fs::read_dir(path_of(folder)).map_err(&failed)? {
        let entry = entry.map_err(&failed)?;
        if entry.file_name().to_string_lossy().starts_with(prefix) {
            let is_dir = entry.file_type().map_err(&failed)?.is_dir();
            let path = entry.path();
            if is_dir {
                fs::remove_dir_all(path)
            } else {
                fs::remove_file(path)
            }
            .map_err(&failed)?;
        }
    }
    Ok(())
}

// ── take a backup ─────────────────────────────────────────────────────────────

fn destination(storage: &Storage, share: &str) -> Result<Place, HostError> {
    if storage.shares.iter().any(|known| known.name == share) {
        return Ok(Place {
            root: "user".to_owned(),
            share: share.to_owned(),
            rest: PathBuf::new(),
        });
    }
    let names: Vec<&str> = storage
        .shares
        .iter()
        .map(|share| share.name.as_str())
        .collect();
    Err(HostError::invalid(format!(
        "There is no share {share:?}. This box has: {}.",
        names.join(", ")
    )))
}

pub(super) fn backup(
    locations: &Locations,
    sources: &Sources,
    tasks: &Tasks,
    app: &str,
    share: &str,
    dry_run: bool,
) -> Result<Value, HostError> {
    known_version(locations)?;
    let storage = Storage::read(locations)?;
    let target = destination(&storage, share)?;
    let plan = Plan::new(locations, sources, app)?;
    if plan.folders.is_empty() {
        return Err(fail(format!(
            "{app} has no folder of its own in the appdata share. It uses: {}.",
            plan.left_out.join(", ")
        )));
    }
    plan.ensure_it_can_stop()?;
    let mut described = plan.describe(locations, &storage);
    described["apps_that_may_open_the_backup"] = json!(plan.can_open(&locations.mnt, &target));
    if dry_run {
        return Ok(json!({"started": false, "dry_run": true, "plan": described}));
    }
    let (locations, sources) = (locations.clone(), sources.clone());
    let mut reply = tasks.start(format!("back up {app}"), move |task| {
        run_backup(&locations, &sources, &storage, &target, &plan, task)
    })?;
    reply["plan"] = described;
    Ok(reply)
}

fn run_backup(
    locations: &Locations,
    sources: &Sources,
    storage: &Storage,
    target: &Place,
    plan: &Plan,
    task: &Task,
) -> Result<Value, HostError> {
    let root = private(&target.open(locations, storage)?, FOLDER)?;
    // First, because leftovers may be what fills the disk.
    sweep(&root, PART)?;
    let space = Space::for_writing(locations, storage, &root)?;
    let go_on = || task.check(&space);
    let now = chrono::Utc::now();
    let name = format!("{}-{}", plan.app.name, now.format("%Y%m%d-%H%M%S"));
    let part = format!("{PART}{name}");
    let folder = private(&root, &part)?;
    let mut written = Vec::new();
    let result = (|| {
        // Opened before the app stops, so a folder that is missing costs no time.
        let opened = plan
            .folders
            .iter()
            .map(|place| place.open(locations, storage))
            .collect::<Result<Vec<_>, _>>()?;
        let after = while_stopped(locations, sources, plan, task, false, |still_stopped| {
            for (number, (source, place)) in opened.iter().zip(&plan.folders).enumerate() {
                // An interrupted restore can have left gigabytes in here.
                let _ = clear_work(source);
                task.step(format!("packing folder {} of {}", number + 1, opened.len()));
                let file = new_file(&path_of(&folder).join(format!("{number}.tar.zst")))
                    .map_err(io("Couldn't make the archive"))?;
                written.push(file.try_clone().map_err(io("Couldn't make the archive"))?);
                let snapshots = snapshot_folders(place, locations, storage);
                let mut args = vec![
                    "-c",
                    "--zstd",
                    // Or an app could fill a disk with a file that is one big hole.
                    "--sparse",
                    "--anchored",
                    // What an earlier restore replaced isn't the app's data.
                    "--exclude=./.before-restore-*",
                    "--exclude=./.runraid-work",
                    "--no-wildcards",
                ];
                args.extend(snapshots.iter().map(String::as_str));
                args.extend(["--numeric-owner", "--acls", "--xattrs", "-f", "-", "."]);
                run_long("tar", &args, source, None, Some(file), &go_on)?;
            }
            still_stopped()
        })?;
        task.step("writing it to the disk");
        for file in written {
            file.sync_all().map_err(io("Couldn't save the archive"))?;
        }
        let mut archives = Vec::new();
        for (number, place) in plan.folders.iter().enumerate() {
            task.step("adding checksums");
            let file = format!("{number}.tar.zst");
            archives.push(Archive {
                path: place.path(&locations.mnt),
                sha256: sha256(&folder, &file, &go_on)?,
                file,
            });
        }
        if let Some(template) = &plan.template {
            let text = fs::read(template).map_err(io("Couldn't read the app's template"))?;
            write_private(&path_of(&folder).join(TEMPLATE), &text)
                .map_err(io("Couldn't save the app's template"))?;
        }
        let manifest = Manifest {
            app: plan.app.name.clone(),
            image: plan.app.image_name.clone(),
            created: now.to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
            template: plan.template.is_some(),
            folders: archives,
        };
        let text = serde_json::to_vec_pretty(&manifest).map_err(|error| fail(error.to_string()))?;
        write_private(&path_of(&folder).join(MANIFEST), &text)
            .map_err(io("Couldn't save the list of folders"))?;
        rustix::fs::renameat(&root, &part, &root, &name)
            .map_err(|error| fail(format!("Couldn't name the backup: {error}")))?;
        // Unraid's own file system under /mnt/user may not do this for a folder.
        let _ = rustix::fs::fsync(&folder).and_then(|()| rustix::fs::fsync(&root));
        Ok(after)
    })();
    if result.is_err() {
        let _ = sweep(&root, PART);
    }
    let after = result?;
    let mut reply = json!({
        "backup": format!("{}/{name}", target.share),
        "bytes": size_of(&folder),
        "not_part_of_it": plan.left_out,
        "note": "Not tested yet: app_backup_check does that. Other users can't open it, but an app that \
                 runs as root and was given this share can. Backups are kept until the owner deletes them.",
    });
    after.tell(&mut reply, &plan.app.name);
    Ok(reply)
}

/// Leaves out the folders in which ZFS can show every snapshot of a dataset.
fn snapshot_folders(place: &Place, locations: &Locations, storage: &Storage) -> Vec<String> {
    let disks = storage.disks.iter().map(|disk| disk.name.clone());
    let roots = disks.filter(|disk| place.root == "user" || place.root == *disk);
    let mut all = vec!["--exclude=./.zfs".to_owned()];
    for root in roots.chain([place.root.clone()]) {
        let there = Place {
            root,
            ..place.clone()
        };
        let path = there.path(&locations.mnt);
        let inside = storage.mounts.inside(&path);
        all.extend(inside.map(|rest| format!("--exclude=./{}/.zfs", rest.display())));
    }
    all
}

fn sha256(
    folder: &OwnedFd,
    file: &str,
    go_on: &dyn Fn() -> Result<(), HostError>,
) -> Result<String, HostError> {
    let input = open_file(folder, file).map_err(io("Couldn't open the archive"))?;
    let printed = run_long("sha256sum", &[], folder, Some(input), None, go_on)?;
    match printed.split_whitespace().next() {
        Some(sum) if sum.len() == 64 => Ok(sum.to_owned()),
        _ => Err(fail("sha256sum gave no checksum.")),
    }
}

/// Open a real file, and never a link or something that would wait for a writer.
fn open_file(folder: &OwnedFd, name: &str) -> std::io::Result<File> {
    use rustix::fs::OFlags;
    let file = OpenOptions::new()
        .read(true)
        .custom_flags((OFlags::NOFOLLOW | OFlags::NONBLOCK).bits().cast_signed())
        .open(path_of(folder).join(name))?;
    if file.metadata()?.is_file() {
        return Ok(file);
    }
    Err(std::io::Error::other("it isn't a file"))
}

fn size_of(folder: &OwnedFd) -> u64 {
    fs::read_dir(path_of(folder))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| entry.metadata().ok())
        .map(|found| found.len())
        .sum()
}

// ── list backups ──────────────────────────────────────────────────────────────

/// One backup, ours or the Appdata Backup plugin's.
struct Found {
    id: String,
    app: String,
    bytes: u64,
    folder: OwnedFd,
    /// Absent for the plugin's, which is the one file named here.
    manifest: Option<Manifest>,
    file: String,
}

/// Hands each one on, because keeping the folders of hundreds open at once can
/// reach the limit for open files.
fn ours(
    locations: &Locations,
    storage: &Storage,
    notes: &mut Vec<String>,
    each: &mut dyn FnMut(Found),
) {
    for share in &storage.shares {
        let root = destination(storage, &share.name)
            .and_then(|place| place.open(locations, storage))
            .and_then(|share| existing_private(&share, FOLDER));
        let root = match root {
            Ok(Some(root)) => root,
            Ok(None) => continue,
            Err(error) => {
                notes.push(format!("{}: {}", share.name, error.message));
                continue;
            }
        };
        for name in names(&root) {
            let read = || -> Option<(OwnedFd, Manifest)> {
                let folder = existing_private(&root, &name).ok()??;
                let mut text = Vec::new();
                open_file(&folder, MANIFEST)
                    .ok()?
                    .take(MAX_MANIFEST)
                    .read_to_end(&mut text)
                    .ok()?;
                let manifest: Manifest = serde_json::from_slice(&text).ok()?;
                manifest
                    .folders
                    .iter()
                    .all(|archive| is_plain(&archive.file))
                    .then_some((folder, manifest))
            };
            match read() {
                Some((folder, manifest)) => each(Found {
                    id: format!("{}/{name}", share.name),
                    app: manifest.app.clone(),
                    bytes: size_of(&folder),
                    folder,
                    manifest: Some(manifest),
                    file: String::new(),
                }),
                None => notes.push(format!("{}/{name} can't be read.", share.name)),
            }
        }
    }
}

/// Names of ours in a folder, in order. Hidden ones aren't finished.
fn names(folder: &OwnedFd) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(path_of(folder))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| is_plain(name))
        .collect();
    names.sort();
    names
}

fn packing(file: &str) -> Option<(&str, &'static [&'static str])> {
    [
        (".tar.gz", &["--gzip"][..]),
        (".tar.zst", &["--zstd"][..]),
        (".tar", &[][..]),
    ]
    .into_iter()
    .find_map(|(ending, option)| Some((file.strip_suffix(ending)?, option)))
}

fn plugins(
    locations: &Locations,
    sources: &Sources,
    storage: &Storage,
    notes: &mut Vec<String>,
    each: &mut dyn FnMut(Found),
) {
    #[derive(Deserialize)]
    struct Settings {
        #[serde(default)]
        destination: String,
    }
    let text = match fs::read(&sources.plugin_config) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => return,
        Err(error) => {
            notes.push(format!("The Appdata Backup plugin's settings: {error}"));
            return;
        }
    };
    let root = serde_json::from_slice::<Settings>(&text)
        .ok()
        .and_then(|settings| Place::parse(&locations.mnt, Path::new(&settings.destination)))
        .ok_or_else(|| fail("its backup folder isn't in a share"))
        .and_then(|place| place.open(locations, storage));
    let root = match root {
        Ok(root) => root,
        Err(error) => {
            notes.push(format!(
                "The Appdata Backup plugin's backups: {}",
                error.message
            ));
            return;
        }
    };
    let is_set = |name: &String| {
        name.strip_prefix("ab_").is_some_and(|time| {
            time.len() == 15
                && time
                    .bytes()
                    .all(|byte| byte.is_ascii_digit() || byte == b'_')
        })
    };
    for set in names(&root).into_iter().filter(is_set) {
        let open = || below(&root, &set);
        let folder = match open() {
            Ok(folder) => folder,
            Err(error) => {
                notes.push(error.message);
                continue;
            }
        };
        for file in names(&folder) {
            let Some((app, _)) = packing(&file) else {
                continue;
            };
            let (Ok(folder), Ok(found)) =
                (open(), fs::symlink_metadata(path_of(&folder).join(&file)))
            else {
                notes.push(format!("{set}/{file} can't be read."));
                continue;
            };
            if found.is_file() {
                each(Found {
                    id: format!("{set}/{file}"),
                    app: app.to_owned(),
                    bytes: found.len(),
                    folder,
                    manifest: None,
                    file: file.clone(),
                });
            }
        }
    }
}

/// A folder right in another, not through a link.
fn below(parent: &OwnedFd, name: &str) -> Result<OwnedFd, HostError> {
    use rustix::fs::{Mode, OFlags, openat};
    let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    openat(parent, name, flags, Mode::empty())
        .map_err(|error| fail(format!("Couldn't open {name}: {error}")))
}

fn all(
    locations: &Locations,
    sources: &Sources,
    notes: &mut Vec<String>,
    each: &mut dyn FnMut(Found),
) -> Result<(), HostError> {
    let storage = Storage::read(locations)?;
    ours(locations, &storage, notes, each);
    plugins(locations, sources, &storage, notes, each);
    Ok(())
}

/// When a backup was made, as digits. Both kinds have it in their name: ours ends
/// in it, and the plugin's folder is called after it.
fn time_of(id: &str, ours: bool) -> String {
    let time = if ours {
        id.len().checked_sub(15).and_then(|start| id.get(start..))
    } else {
        id.get(3..18)
    };
    let digits = time.unwrap_or_default().chars();
    digits.filter(char::is_ascii_digit).collect()
}

/// The newest of every app first, then the second of every app, until `room` is
/// used. Then by app again. Says how many didn't fit.
fn fit(mut rows: Vec<Row>, mut room: usize) -> (Vec<Row>, usize) {
    rows.sort_by(|a, b| (&a.app, &b.time).cmp(&(&b.app, &a.time)));
    let mut seen = std::collections::BTreeMap::<String, usize>::new();
    let mut ranked: Vec<(usize, Row)> = rows
        .into_iter()
        .map(|row| {
            let rank = seen.entry(row.app.clone()).or_default();
            *rank += 1;
            (*rank, row)
        })
        .collect();
    ranked.sort_by_key(|(rank, _)| *rank);
    let all = ranked.len();
    let mut shown: Vec<Row> = ranked
        .into_iter()
        .map(|(_, row)| row)
        .take_while(|row| {
            let size = serde_json::to_string_pretty(&row.shown).map_or(0, |text| text.len() + 40);
            let fits = size <= room;
            room = room.saturating_sub(size);
            fits
        })
        .collect();
    shown.sort_by(|a, b| (&a.app, &b.time).cmp(&(&b.app, &a.time)));
    let left_out = all - shown.len();
    (shown, left_out)
}

struct Row {
    app: String,
    time: String,
    shown: Value,
}

pub(super) fn list(locations: &Locations, sources: &Sources) -> Result<Value, HostError> {
    let mut notes = Vec::new();
    let mut rows = Vec::new();
    all(locations, sources, &mut notes, &mut |found| {
        rows.push(Row {
            time: time_of(&found.id, found.manifest.is_some()),
            shown: json!({
                "backup": found.id,
                "app": found.app,
                "bytes": found.bytes,
                "created": found.manifest.as_ref().map(|manifest| &manifest.created),
                "made_by": if found.manifest.is_some() { "this server" } else { "Appdata Backup plugin" },
                "can_be_restored_here": found.manifest.is_some(),
            }),
            app: found.app,
        });
    })?;
    notes.truncate(MAX_NOTES);
    let (rows, left_out) = fit(rows, crate::health::MAX_REPORT_BYTES);
    Ok(json!({
        "backups": rows.into_iter().map(|row| row.shown).collect::<Vec<_>>(),
        "backups_left_out": left_out,
        "couldnt_read": notes,
        "note": "Being listed doesn't mean a backup is good. app_backup_check tests one. Times in the \
                 Appdata Backup plugin's names are this box's local time.",
    }))
}

fn pick(locations: &Locations, sources: &Sources, id: &str) -> Result<Found, HostError> {
    let mut picked = None;
    all(locations, sources, &mut Vec::new(), &mut |found| {
        if found.id == id {
            picked = Some(found);
        }
    })?;
    picked.ok_or_else(|| {
        HostError::new(
            ErrorCode::NotFound,
            format!("There is no backup {id:?}. app_backups lists them."),
        )
    })
}

// ── check a backup ────────────────────────────────────────────────────────────

pub(super) fn check(
    locations: &Locations,
    sources: &Sources,
    tasks: &Tasks,
    id: &str,
) -> Result<Value, HostError> {
    known_version(locations)?;
    let storage = Storage::read(locations)?;
    let found = pick(locations, sources, id)?;
    let appdata = folders::appdata(&locations.mnt, &sources.docker_config)?;
    // As in [`Plan::ensure_alone`].
    if !Docker::is_off(&sources.docker) {
        let in_work = Place {
            rest: appdata.rest.join(WORK),
            ..appdata.clone()
        };
        let apps = Docker::new(&sources.docker)?.apps()?;
        let can: Vec<&str> = apps
            .iter()
            .filter(|app| app.running && can_change(app, &locations.mnt, &in_work))
            .map(|app| app.name.as_str())
            .collect();
        if !can.is_empty() {
            return Err(fail(format!(
                "A backup is unpacked in the appdata folder for this. These running apps can change \
                 anything in there, so stop them first: {}.",
                can.join(", ")
            )));
        }
    }
    let locations = locations.clone();
    tasks.start(format!("check backup {id}"), move |task| {
        let work = private(&appdata.open(&locations, &storage)?, WORK)?;
        // First, because leftovers may be what fills the disk.
        sweep(&work, "")?;
        let space = Space::for_writing(&locations, &storage, &work)?;
        let result = run_check(&found, &work, task, &space);
        sweep(&work, "")?;
        result
    })
}

fn run_check(
    found: &Found,
    work: &OwnedFd,
    task: &Task,
    space: &Space,
) -> Result<Value, HostError> {
    let mut problems = Vec::new();
    let mut not_checked = vec!["Whether the app starts with this data.".to_owned()];
    let mut checksums = 0;
    let archives: Vec<(String, Option<String>)> = match &found.manifest {
        Some(manifest) => manifest
            .folders
            .iter()
            .map(|archive| (archive.file.clone(), Some(archive.sha256.clone())))
            .collect(),
        None => {
            not_checked.push(
                "Whether the archive is the one that was written: it has no checksum here."
                    .to_owned(),
            );
            vec![(found.file.clone(), None)]
        }
    };
    let go_on = || task.check(space);
    for (number, (file, sum)) in archives.iter().enumerate() {
        if let Some(sum) = sum {
            task.step(format!(
                "comparing checksum {} of {}",
                number + 1,
                archives.len()
            ));
            if sha256(&found.folder, file, &go_on)? != *sum {
                problems.push(format!("{file} has changed since it was written."));
                continue;
            }
            checksums += 1;
        }
        task.step(format!("unpacking {} of {}", number + 1, archives.len()));
        let into = private(work, &number.to_string())?;
        // Unpacked as root's own files, which nobody else can reach in there.
        let options = ["--no-same-owner", "--no-same-permissions"];
        if let Err(error) = unpack(&found.folder, file, &into, &options, &go_on) {
            go_on()?;
            problems.push(format!("{file} can't be unpacked. {}", error.message));
        }
    }
    task.step("testing databases");
    let mut databases = Databases::default();
    databases.look(&path_of(work), &path_of(work), &go_on)?;
    problems.append(&mut databases.bad);
    not_checked.append(&mut databases.not_checked);
    problems.truncate(100);
    not_checked.truncate(100);
    Ok(json!({
        "backup": found.id,
        "passed": problems.is_empty(),
        "problems": problems,
        "archives": archives.len(),
        "checksums_that_match": checksums,
        "files_unpacked": databases.files,
        "sqlite_databases_ok": databases.good,
        "not_checked": not_checked,
    }))
}

/// GNU tar drops a leading slash, refuses `..`, and makes links only at the end,
/// so an archive can't write outside of `into`.
fn unpack(
    from: &OwnedFd,
    file: &str,
    into: &OwnedFd,
    options: &[&str],
    go_on: &dyn Fn() -> Result<(), HostError>,
) -> Result<(), HostError> {
    let (_, packed) = packing(file).ok_or_else(|| fail("It isn't a known kind of archive."))?;
    let input = open_file(from, file).map_err(io("Couldn't open the archive"))?;
    let mut args = vec!["-x", "--numeric-owner", "-f", "-"];
    args.extend(packed);
    args.extend(options);
    run_long("tar", &args, into, Some(input), None, go_on).map(drop)
}

#[derive(Default)]
struct Databases {
    files: u64,
    good: u64,
    bad: Vec<String>,
    not_checked: Vec<String>,
}

impl Databases {
    fn look(
        &mut self,
        top: &Path,
        folder: &Path,
        go_on: &dyn Fn() -> Result<(), HostError>,
    ) -> Result<(), HostError> {
        let failed = io("Couldn't read the unpacked files");
        for entry in fs::read_dir(folder).map_err(&failed)? {
            go_on()?;
            let entry = entry.map_err(&failed)?;
            let kind = entry.file_type().map_err(&failed)?;
            let path = entry.path();
            if kind.is_dir() {
                self.look(top, &path, go_on)?;
                continue;
            }
            self.files += 1;
            let shown = || {
                let inside = path.strip_prefix(top).unwrap_or(&path);
                crate::health::clean(&inside.to_string_lossy())
            };
            match entry.file_name().to_str() {
                Some("PG_VERSION")
                    if !folder.join("../PG_VERSION").exists() && folder.join("base").is_dir() =>
                {
                    self.not_checked
                        .push(format!("The PostgreSQL database in {}.", shown()));
                }
                Some("ibdata1") => {
                    self.not_checked
                        .push(format!("The MariaDB or MySQL database in {}.", shown()));
                }
                _ => {}
            }
            if !kind.is_file() || !is_sqlite(&path) {
                continue;
            }
            if self.good + self.bad.len() as u64 >= MAX_DATABASES as u64 {
                self.not_checked
                    .push(format!("The database {}: too many.", shown()));
                continue;
            }
            let tested = test_sqlite(&path, go_on);
            go_on()?;
            match tested {
                Ok(None) => self.good += 1,
                Ok(Some(problem)) => self
                    .bad
                    .push(format!("The database {} is damaged: {problem}", shown())),
                Err(why) => self
                    .not_checked
                    .push(format!("The database {}: {why}", shown())),
            }
        }
        Ok(())
    }
}

fn is_sqlite(path: &Path) -> bool {
    let mut start = [0_u8; 16];
    File::open(path)
        .is_ok_and(|mut file| file.read_exact(&mut start).is_ok() && start == *b"SQLite format 3\0")
}

/// What is wrong with a database, or why that can't be told.
fn test_sqlite(
    path: &Path,
    go_on: &dyn Fn() -> Result<(), HostError>,
) -> Result<Option<String>, String> {
    let flags = OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    let test = || -> rusqlite::Result<String> {
        let database = Connection::open_with_flags(path, flags)?;
        // The file comes from an app, so nothing written in it gets to run.
        database.pragma_update(None, "trusted_schema", false)?;
        // A large one takes long, so this thread keeps asking whether to go on.
        let stop = database.get_interrupt_handle();
        std::thread::scope(|scope| {
            let (done, answer) = std::sync::mpsc::channel();
            scope.spawn(move || {
                let _ = done
                    .send(database.query_row("PRAGMA integrity_check(1)", [], |row| row.get(0)));
            });
            loop {
                match answer.recv_timeout(std::time::Duration::from_millis(250)) {
                    Ok(answer) => return answer,
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                        if go_on().is_err() {
                            stop.interrupt();
                        }
                    }
                    Err(_) => return Err(rusqlite::Error::InvalidQuery),
                }
            }
        })
    };
    match test() {
        Ok(answer) if answer == "ok" => Ok(None),
        Ok(problem) => Ok(Some(problem.chars().take(200).collect())),
        Err(error) => match error.sqlite_error_code() {
            Some(rusqlite::ErrorCode::DatabaseCorrupt | rusqlite::ErrorCode::NotADatabase) => {
                Ok(Some(error.to_string()))
            }
            // Some apps add functions of their own, which only they have.
            _ => Err(error.to_string()),
        },
    }
}

// ── put a backup back ─────────────────────────────────────────────────────────

pub(super) fn restore(
    locations: &Locations,
    sources: &Sources,
    tasks: &Tasks,
    id: &str,
) -> Result<Value, HostError> {
    known_version(locations)?;
    let storage = Storage::read(locations)?;
    let found = pick(locations, sources, id)?;
    let Some(manifest) = found.manifest.clone() else {
        return Err(fail(
            "The Appdata Backup plugin made this one. Restore it on that plugin's own page.",
        ));
    };
    let plan = Plan::new(locations, sources, &manifest.app)?;
    let now: Vec<PathBuf> = plan
        .folders
        .iter()
        .map(|place| place.path(&locations.mnt))
        .collect();
    let then: Vec<PathBuf> = manifest
        .folders
        .iter()
        .map(|archive| archive.path.clone())
        .collect();
    if now != then {
        return Err(fail(format!(
            "{} now uses other folders ({now:?}) than in this backup ({then:?}), so nothing was changed.",
            manifest.app
        )));
    }
    let blocked = plan.with_mounts(locations, &storage);
    if !blocked.is_empty() {
        return Err(fail(format!(
            "Nothing was changed. These have another file system in them, or are on several disks with a \
             ZFS dataset on one: {blocked:?}. The owner can unpack the backup by hand."
        )));
    }
    plan.ensure_it_can_stop()?;
    plan.ensure_alone()?;
    let (locations, sources) = (locations.clone(), sources.clone());
    tasks.start(format!("restore {id}"), move |task| {
        run_restore(
            &locations, &sources, &storage, &found, &manifest, &plan, task,
        )
    })
}

/// One folder to swap: the new one waits in `work` under `number`.
struct Swap {
    work: OwnedFd,
    number: String,
    parent: OwnedFd,
    name: String,
    old: String,
}

fn run_restore(
    locations: &Locations,
    sources: &Sources,
    storage: &Storage,
    found: &Found,
    manifest: &Manifest,
    plan: &Plan,
    task: &Task,
) -> Result<Value, HostError> {
    let stamp = chrono::Utc::now().format("%Y%m%d-%H%M%S");
    let mut swaps = Vec::new();
    let mut datasets = Vec::new();
    let mut parents = Vec::new();
    let mut kept = Vec::new();
    let result = (|| {
        let mut works = Vec::new();
        for place in &plan.folders {
            if let Some(place) = dataset(place, locations, storage) {
                datasets.push(place.open(locations, storage)?);
                works.push(None);
                continue;
            }
            // Right beside the folder, because only a rename there is instant, and
            // folders further up can be on another ZFS dataset.
            let (parent, _) = place
                .parent()
                .ok_or_else(|| fail("It has no folder above it."))?;
            let parent = parent.open(locations, storage)?;
            works.push(Some(private(&parent, WORK)?));
            parents.push(parent);
        }
        // All before the first is filled: a pool and the user share can lead to the
        // same one.
        for work in works.iter().flatten() {
            sweep(work, "")?;
        }
        let mut in_datasets = Vec::new();
        let folders = plan.folders.iter().zip(&manifest.folders).zip(works);
        for (number, ((place, archive), work)) in folders.enumerate() {
            let (parent, name) = place
                .parent()
                .ok_or_else(|| fail("It has no folder above it."))?;
            let step = format!("{} of {}", number + 1, manifest.folders.len());
            task.step(format!("checking {step}"));
            let go_on = || task.check(&Space::default());
            if sha256(&found.folder, &archive.file, &go_on)? != archive.sha256 {
                return Err(fail(format!(
                    "{} has changed since it was written, so nothing was replaced.",
                    archive.file
                )));
            }
            let Some(work) = work else {
                // So that the app isn't stopped for nothing.
                Space::for_writing(locations, storage, &datasets[in_datasets.len()])?;
                in_datasets.push((name, step, archive));
                continue;
            };
            let swap = Swap {
                work,
                number: number.to_string(),
                parent: parent.open(locations, storage)?,
                old: format!("{name}.before-restore-{stamp}"),
                name,
            };
            task.step(format!("unpacking {step}"));
            let space = Space::for_writing(locations, storage, &swap.work)?;
            let into = private(&swap.work, &swap.number)?;
            swaps.push(swap);
            unpack_all(&found.folder, &archive.file, &into, &|| task.check(&space))?;
        }
        while_stopped(locations, sources, plan, task, true, |still_stopped| {
            let mut refills = Vec::new();
            for (folder, (name, step, archive)) in datasets.iter().zip(&in_datasets) {
                // Only now, because an app that runs as root could put links in the
                // way of files that are unpacked inside its own folder.
                task.step(format!("unpacking {step}"));
                clear_work(folder)?;
                let new = private(&private(folder, WORK)?, "new")?;
                let space = Space::for_writing(locations, storage, &new)?;
                unpack_all(&found.folder, &archive.file, &new, &|| task.check(&space))?;
                refills.push(Refill {
                    folder,
                    new,
                    name,
                    old: format!("{KEPT}{stamp}"),
                });
            }
            // Stopping can take minutes, and this is the last chance to cancel.
            task.check(&Space::default())?;
            still_stopped()?;
            task.step("swapping the folders");
            let half = format!(
                "{}\nA restore of {} was cut off while it swapped folders, so the app was left stopped. \
                 What it had before is beside or in its folders, in names with before-restore-{stamp}. \
                 Restore the backup again, or move that back, and then start the app.",
                plan.app.id, plan.app.name
            );
            write_private(&sources.half_restored, half.as_bytes())
                .map_err(io("Couldn't note what is being restored"))?;
            let mut undo: Vec<Box<dyn Fn() -> bool + '_>> = Vec::new();
            let failed = |name: &str, error: String, undone: bool| {
                fail(format!(
                    "Couldn't swap {name}: {error}. {}",
                    if undone {
                        "The app has its old data."
                    } else {
                        "Some folders are still the restored ones, and the old ones are beside or in them."
                    }
                ))
            };
            // Each of them, also after one that failed. Only then is it all as before.
            let take_back = |undo: &[Box<dyn Fn() -> bool + '_>], undone: bool| {
                let undone = undo.iter().rev().fold(undone, |all, one| one() && all);
                if undone {
                    let _ = fs::remove_file(&sources.half_restored);
                }
                undone
            };
            for swap in &swaps {
                let had_one = swap.forward().map_err(|(error, undone)| {
                    failed(&swap.name, error.to_string(), take_back(&undo, undone))
                })?;
                undo.push(Box::new(move || swap.back(had_one)));
                if had_one {
                    kept.push(swap.old.clone());
                }
            }
            for refill in &refills {
                refill.forward().map_err(|(error, undone)| {
                    failed(refill.name, error.to_string(), take_back(&undo, undone))
                })?;
                undo.push(Box::new(move || refill.back().is_ok()));
                kept.push(format!("{}/{}", refill.name, refill.old));
            }
            fs::remove_file(&sources.half_restored).map_err(io("Couldn't clear a note"))
        })
    })();
    for folder in parents.iter().chain(&datasets) {
        let _ = clear_work(folder);
    }
    let after = result?;
    let mut reply = json!({
        "restored": found.id,
        "app": manifest.app,
        "old_folders_kept": kept,
        "note": "The app's data is from the backup. Its settings in Unraid weren't changed. The old \
                 folders take up space until the owner deletes them.",
    });
    after.tell(&mut reply, &manifest.app);
    Ok(reply)
}

fn unpack_all(
    from: &OwnedFd,
    file: &str,
    into: &OwnedFd,
    go_on: &dyn Fn() -> Result<(), HostError>,
) -> Result<(), HostError> {
    let as_it_was = ["--same-owner", "--same-permissions", "--acls", "--xattrs"];
    unpack(from, file, into, &as_it_was, go_on)
}

/// Take the folder for unpacking out of a dataset.
fn clear_work(folder: &OwnedFd) -> Result<(), HostError> {
    let Some(work) = existing_private(folder, WORK)? else {
        return Ok(());
    };
    sweep(&work, "")?;
    rustix::fs::unlinkat(folder, WORK, rustix::fs::AtFlags::REMOVEDIR)
        .map_err(|error| fail(format!("Couldn't remove {WORK}: {error}")))
}

/// A ZFS dataset that gets other contents. It stays where it is, so its settings,
/// snapshots and copies elsewhere go on. `new` is inside it, as only a rename there
/// is instant.
struct Refill<'a> {
    folder: &'a OwnedFd,
    new: OwnedFd,
    name: &'a str,
    old: String,
}

impl Refill<'_> {
    /// An error comes with whether everything is as it was.
    fn forward(&self) -> Result<(), (std::io::Error, bool)> {
        let old = self.make_old().map_err(|error| (error, true))?;
        let emptied = copy_rights(self.folder, &old).and_then(|()| move_all(self.folder, &old));
        if let Err(error) = emptied {
            return Err((error, self.put_back(&old).is_ok()));
        }
        move_all(&self.new, self.folder)
            .and_then(|()| copy_rights(&self.new, self.folder))
            .map_err(|error| (error, self.back().is_ok()))
    }

    fn back(&self) -> std::io::Result<()> {
        let old = self.open_old()?;
        move_all(self.folder, &self.new)?;
        self.put_back(&old)
    }

    fn put_back(&self, old: &OwnedFd) -> std::io::Result<()> {
        move_all(old, self.folder)?;
        copy_rights(old, self.folder)?;
        Ok(rustix::fs::unlinkat(
            self.folder,
            &self.old,
            rustix::fs::AtFlags::REMOVEDIR,
        )?)
    }

    fn make_old(&self) -> std::io::Result<OwnedFd> {
        rustix::fs::mkdirat(self.folder, &self.old, rustix::fs::Mode::RWXU)?;
        self.open_old()
    }

    fn open_old(&self) -> std::io::Result<OwnedFd> {
        use rustix::fs::{Mode, OFlags, openat};
        let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
        Ok(openat(self.folder, &self.old, flags, Mode::empty())?)
    }
}

/// Move what is in one folder to another, except our own folders and the one in
/// which ZFS can show snapshots.
fn move_all(from: &OwnedFd, to: &OwnedFd) -> std::io::Result<()> {
    let names = fs::read_dir(path_of(from))?
        .map(|entry| entry.map(|entry| entry.file_name()))
        .collect::<std::io::Result<Vec<OsString>>>()?;
    for name in names {
        if name == WORK || name == ".zfs" || name.as_encoded_bytes().starts_with(KEPT.as_bytes()) {
            continue;
        }
        rustix::fs::renameat(from, &name, to, &name)?;
    }
    Ok(())
}

/// Give a folder the owner, mode, ACL and other attributes of another.
fn copy_rights(from: &OwnedFd, to: &OwnedFd) -> std::io::Result<()> {
    use rustix::fs::{
        Gid, Mode, Uid, XattrFlags, fchmod, fchown, fgetxattr, flistxattr, fremovexattr, fsetxattr,
        fstat,
    };
    // The most that Linux allows for either.
    const MOST: usize = 64 * 1024;
    let list = |folder: &OwnedFd| -> std::io::Result<Vec<Vec<u8>>> {
        let mut names = Vec::with_capacity(MOST);
        match flistxattr(folder, rustix::buffer::spare_capacity(&mut names)) {
            // ZFS says this when the dataset has them switched off.
            Err(rustix::io::Errno::OPNOTSUPP) => return Ok(Vec::new()),
            other => other?,
        };
        let names = names.split(|byte| *byte == 0);
        Ok(names
            .filter(|name| !name.is_empty())
            .map(<[u8]>::to_vec)
            .collect())
    };
    let is = fstat(from)?;
    let (wanted, present) = (list(from)?, list(to)?);
    fchown(
        to,
        Some(Uid::from_raw(is.st_uid)),
        Some(Gid::from_raw(is.st_gid)),
    )?;
    for name in present.iter().filter(|name| !wanted.contains(name)) {
        fremovexattr(to, name.as_slice())?;
    }
    fchmod(to, Mode::from_raw_mode(is.st_mode))?;
    for name in &wanted {
        let mut value = Vec::with_capacity(MOST);
        fgetxattr(
            from,
            name.as_slice(),
            rustix::buffer::spare_capacity(&mut value),
        )?;
        fsetxattr(to, name.as_slice(), &value, XattrFlags::empty())?;
    }
    Ok(())
}

impl Swap {
    /// Says whether there was a folder to replace. An error comes with whether
    /// everything is as it was.
    fn forward(&self) -> Result<bool, (rustix::io::Errno, bool)> {
        use rustix::fs::{RenameFlags, renameat, renameat_with};
        let keep = RenameFlags::NOREPLACE;
        // Unraid's own file system under /mnt/user may not know that flag. The
        // name has the time in it, so it is free anyway.
        let moved = match renameat_with(&self.parent, &self.name, &self.parent, &self.old, keep) {
            Err(rustix::io::Errno::INVAL | rustix::io::Errno::NOSYS) => {
                renameat(&self.parent, &self.name, &self.parent, &self.old)
            }
            other => other,
        };
        let had_one = match moved {
            Ok(()) => true,
            Err(rustix::io::Errno::NOENT) => false,
            // Under /mnt/user it can have worked on some of the disks.
            Err(error) => return Err((error, self.old_back())),
        };
        renameat(&self.work, &self.number, &self.parent, &self.name)
            .map_err(|error| (error, !had_one || self.old_back()))?;
        Ok(had_one)
    }

    /// Give the old folder its name back, if it has another one now.
    fn old_back(&self) -> bool {
        use rustix::{fs::renameat, io::Errno};
        matches!(
            renameat(&self.parent, &self.old, &self.parent, &self.name),
            Ok(()) | Err(Errno::NOENT)
        )
    }

    fn back(&self, had_one: bool) -> bool {
        rustix::fs::renameat(&self.parent, &self.name, &self.work, &self.number).is_ok()
            && (!had_one || self.old_back())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_app_keeps_its_newest_backup_when_the_list_is_cut() {
        let row = |app: &str, id: &str, ours| Row {
            app: app.to_owned(),
            time: time_of(id, ours),
            shown: json!({"backup": id}),
        };
        // The share's name and who made it say nothing about the time.
        let rows = || {
            vec![
                row("plex", "zz/plex-20260101-000000", true),
                row("plex", "backups/plex-20270101-000000", true),
                row("plex", "ab_20260601_000000/plex.tar.zst", false),
                row("sonarr", "backups/sonarr-20250101-000000", true),
            ]
        };
        let ids = |rows: Vec<Row>| -> Vec<String> {
            let id = |row: Row| row.shown["backup"].as_str().unwrap().to_owned();
            rows.into_iter().map(id).collect()
        };
        let (all, left_out) = fit(rows(), 10_000);
        assert_eq!(left_out, 0);
        assert_eq!(
            ids(all),
            [
                "backups/plex-20270101-000000",
                "ab_20260601_000000/plex.tar.zst",
                "zz/plex-20260101-000000",
                "backups/sonarr-20250101-000000",
            ]
        );
        let (cut, left_out) = fit(rows(), 180);
        assert_eq!(left_out, 2);
        assert_eq!(
            ids(cut),
            [
                "backups/plex-20270101-000000",
                "backups/sonarr-20250101-000000"
            ]
        );
    }

    #[test]
    fn a_folder_given_twice_is_backed_up_once() {
        let paths = |given: &[&str]| -> Vec<PathBuf> {
            let mnt = Path::new("/mnt");
            let place = |path: &&str| Place::parse(mnt, Path::new(path)).unwrap();
            let folders = distinct(given.iter().map(place).collect());
            folders.iter().map(|place| place.path(mnt)).collect()
        };
        let plex = [PathBuf::from("/mnt/user/appdata/plex")];
        for given in [
            ["/mnt/cache/appdata/plex", "/mnt/user/appdata/plex"],
            ["/mnt/cache/appdata/plex/db", "/mnt/user/appdata/plex"],
            ["/mnt/user/appdata/plex/db", "/mnt/cache/appdata/plex"],
            ["/mnt/user/appdata/plex/db", "/mnt/user/appdata/plex"],
        ] {
            assert_eq!(paths(&given), plex, "{given:?}");
        }
        let apart = ["/mnt/cache/appdata/a", "/mnt/user/appdata/b"];
        assert_eq!(paths(&apart).len(), 2);
    }

    fn swap(dir: &Path) -> Swap {
        let open = |name: &str| OwnedFd::from(File::open(dir.join(name)).unwrap());
        fs::create_dir_all(dir.join("work/0")).unwrap();
        fs::write(dir.join("work/0/new"), "").unwrap();
        fs::create_dir_all(dir.join("appdata")).unwrap();
        Swap {
            work: open("work"),
            number: "0".into(),
            parent: open("appdata"),
            name: "plex".into(),
            old: "plex.before-restore-1".into(),
        }
    }

    #[test]
    fn a_restore_swaps_folders_and_can_take_it_back() {
        let dir = tempfile::tempdir().unwrap();
        let at = |path: &str| dir.path().join(path).exists();
        let swap = swap(dir.path());
        // The app's folder is gone, which is why it is restored.
        assert!(!swap.forward().unwrap());
        assert!(at("appdata/plex/new") && !at("appdata/plex.before-restore-1"));
        assert!(swap.back(false));
        assert!(at("work/0/new") && !at("appdata/plex"));

        fs::create_dir(dir.path().join("appdata/plex")).unwrap();
        fs::write(dir.path().join("appdata/plex/old"), "").unwrap();
        assert!(swap.forward().unwrap());
        assert!(at("appdata/plex/new") && at("appdata/plex.before-restore-1/old"));
        assert!(swap.back(true));
        assert!(at("appdata/plex/old") && !at("appdata/plex.before-restore-1"));
    }

    #[test]
    fn a_dataset_gets_other_contents_and_can_get_the_old_ones_back() {
        use std::os::unix::fs::{MetadataExt, PermissionsExt};
        let dir = tempfile::tempdir().unwrap();
        let app = dir.path().join("plex");
        let at = |path: &str| app.join(path).exists();
        let mode = |path: &Path| fs::metadata(path).unwrap().mode() & 0o777;
        fs::create_dir_all(app.join(".runraid-work/new/both")).unwrap();
        fs::write(app.join(".runraid-work/new/new"), "").unwrap();
        fs::create_dir_all(app.join("both/old")).unwrap();
        // From an earlier restore, which stays as it is.
        fs::create_dir(app.join(".before-restore-0")).unwrap();
        let set = |path: &str, mode| {
            fs::set_permissions(app.join(path), fs::Permissions::from_mode(mode)).unwrap();
        };
        set(".", 0o750);
        set(".runraid-work/new", 0o711);
        let open = |path: &str| OwnedFd::from(File::open(app.join(path)).unwrap());
        let folder = open(".");
        let refill = |new| Refill {
            folder: &folder,
            new,
            name: "plex",
            old: ".before-restore-1".into(),
        };

        let good = refill(open(".runraid-work/new"));
        good.forward().unwrap();
        assert!(at("new") && at("both") && !at("both/old"));
        assert!(at(".before-restore-1/both/old") && at(".before-restore-0"));
        assert_eq!(
            (mode(&app), mode(&app.join(".before-restore-1"))),
            (0o711, 0o750)
        );
        good.back().unwrap();
        assert!(at("both/old") && !at("new") && !at(".before-restore-1"));
        assert!(at(".runraid-work/new/new") && at(".before-restore-0"));
        assert_eq!(mode(&app), 0o750);

        // What was unpacked can't be read, after the folder was emptied.
        let (_, undone) = refill(open(".runraid-work/new/new")).forward().unwrap_err();
        assert!(undone && at("both/old") && !at(".before-restore-1"));
        assert_eq!(mode(&app), 0o750);
    }

    #[test]
    fn a_database_check_can_be_stopped() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.db");
        let database = Connection::open(&path).unwrap();
        database
            .execute_batch("CREATE TABLE t(a); INSERT INTO t VALUES (1);")
            .unwrap();
        drop(database);
        assert_eq!(test_sqlite(&path, &|| Ok(())), Ok(None));
    }
}
