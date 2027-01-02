//! Snapshots of one share on one ZFS or Btrfs disk or pool.
//!
//! It takes them, lists them, and deletes only the ones it took. There is no way
//! back to a snapshot from here, because that throws away everything newer.

use std::{fs, os::unix::fs::MetadataExt, path::PathBuf, time::Duration};

use serde::Serialize;
use serde_json::{Value, json};

use super::{
    program,
    protocol::{ErrorCode, HostError},
    storage::{Disk, Locations, Storage, known_version},
};

/// Marks the snapshots this helper took.
const OURS: &str = "runraid-";
const STAMP: &str = "%Y%m%d-%H%M%S";
const STAMP_LENGTH: usize = 15;
/// Where Btrfs snapshots go: on the same pool, and hidden, so it isn't a share.
const FOLDER: &str = ".runraid-snapshots";
const LIMIT: Duration = Duration::from_secs(15);
const MAX_PER_SHARE: usize = 50;
const MAX_LISTED: usize = 120;
/// Snapshots hold on to deleted files, so a pool this full gets no more of them.
const MAX_PERCENT_USED: u64 = 90;
/// The number Btrfs gives the top folder of every subvolume.
const SUBVOLUME: u64 = 256;

enum Place {
    Zfs(String),
    Btrfs(PathBuf),
}

struct Target {
    disk: Disk,
    share: String,
    place: Place,
}

#[derive(Debug, Serialize)]
struct Snapshot {
    disk: String,
    share: String,
    snapshot: String,
    /// Absent for Btrfs, which doesn't tell without a slow count.
    #[serde(skip_serializing_if = "Option::is_none")]
    bytes_only_here: Option<u64>,
    taken_by_this_server: bool,
}

/// Every share on a disk or pool that can take snapshots. Looking wakes a disk, so
/// one that is asleep is left out unless it is the one in question.
fn targets(locations: &Locations, storage: &Storage, wanted: Option<&str>) -> Vec<Target> {
    let mut out = Vec::new();
    for disk in &storage.disks {
        if !disk.mounted || (disk.asleep && wanted != Some(disk.name.as_str())) {
            continue;
        }
        let root = locations.mnt.join(&disk.name);
        let Some(mount) = storage.mounts.at(&root) else {
            continue;
        };
        for share in &storage.shares {
            let folder = root.join(&share.name);
            let place = match mount.fs_type.as_str() {
                "zfs" if storage.mounts.is_child_dataset(&root, &folder) => {
                    match storage.mounts.at(&folder) {
                        Some(dataset) => Place::Zfs(dataset.source.clone()),
                        None => continue,
                    }
                }
                "btrfs"
                    if fs::symlink_metadata(&folder)
                        .is_ok_and(|found| found.is_dir() && found.ino() == SUBVOLUME) =>
                {
                    Place::Btrfs(folder)
                }
                _ => continue,
            };
            out.push(Target {
                disk: disk.clone(),
                share: share.name.clone(),
                place,
            });
        }
    }
    out
}

/// This server's own names, and no others that merely start the same.
fn is_ours(snapshot: &str) -> bool {
    snapshot.strip_prefix(OURS).is_some_and(|time| {
        time.len() == STAMP_LENGTH && chrono::NaiveDateTime::parse_from_str(time, STAMP).is_ok()
    })
}

fn target(locations: &Locations, disk: &str, share: &str) -> Result<Target, HostError> {
    let targets = targets(locations, &Storage::read(locations)?, Some(disk));
    let known: Vec<String> = targets
        .iter()
        .map(|target| format!("{} on {}", target.share, target.disk.name))
        .collect();
    targets
        .into_iter()
        .find(|target| target.disk.name == disk && target.share == share)
        .ok_or_else(|| {
            HostError::new(
                ErrorCode::NotFound,
                format!(
                    "The share {share:?} on {disk:?} can't have snapshots. That needs a share with \
                     its own ZFS dataset or Btrfs subvolume. Here: {}.",
                    if known.is_empty() {
                        "none".to_owned()
                    } else {
                        known.join(", ")
                    }
                ),
            )
        })
}

impl Target {
    fn folder(&self, locations: &Locations) -> PathBuf {
        locations
            .mnt
            .join(&self.disk.name)
            .join(FOLDER)
            .join(&self.share)
    }

    /// `None` when that can't be told.
    fn has(&self, locations: &Locations, snapshot: &str) -> Option<bool> {
        let all = self.snapshots(locations).ok()?;
        Some(all.iter().any(|found| found.snapshot == snapshot))
    }

    fn snapshots(&self, locations: &Locations) -> Result<Vec<Snapshot>, HostError> {
        let found: Vec<(String, Option<u64>)> = match &self.place {
            Place::Zfs(dataset) => {
                let listed = program::run(
                    "zfs",
                    &[
                        "list",
                        "-H",
                        "-p",
                        "-t",
                        "snapshot",
                        "-d",
                        "1",
                        "-s",
                        "creation",
                        "-o",
                        "name,used",
                        dataset,
                    ],
                    LIMIT,
                )?;
                ensure(listed.success, "ZFS didn't list the snapshots.")?;
                listed
                    .text
                    .lines()
                    .filter_map(|line| {
                        let (name, used) = line.split_once('\t')?;
                        let (_, name) = name.split_once('@')?;
                        Some((name.to_owned(), used.trim().parse().ok()))
                    })
                    .collect()
            }
            Place::Btrfs(_) => {
                let mut names: Vec<String> = fs::read_dir(self.folder(locations))
                    .into_iter()
                    .flatten()
                    .flatten()
                    .filter(|entry| entry.metadata().is_ok_and(|found| found.ino() == SUBVOLUME))
                    .filter_map(|entry| entry.file_name().into_string().ok())
                    .collect();
                names.sort();
                names.into_iter().map(|name| (name, None)).collect()
            }
        };
        Ok(found
            .into_iter()
            .map(|(snapshot, bytes_only_here)| Snapshot {
                disk: self.disk.name.clone(),
                share: self.share.clone(),
                taken_by_this_server: is_ours(&snapshot),
                snapshot,
                bytes_only_here,
            })
            .collect())
    }
}

/// A program that was stopped for taking long can still finish its work.
fn unsure(snapshot: &str) -> HostError {
    HostError::new(
        ErrorCode::Unavailable,
        format!(
            "It took too long to tell whether that worked for {snapshot}. Look at snapshot_list \
             before you try again."
        ),
    )
}

fn ensure(ok: bool, otherwise: &str) -> Result<(), HostError> {
    if ok {
        Ok(())
    } else {
        Err(HostError::new(ErrorCode::Unavailable, otherwise))
    }
}

pub(super) fn list(locations: &Locations) -> Result<Value, HostError> {
    let storage = Storage::read(locations)?;
    let targets = targets(locations, &storage, None);
    let mut all = Vec::new();
    for target in &targets {
        all.extend(target.snapshots(locations)?);
    }
    let left_out = all.len().saturating_sub(MAX_LISTED);
    // Only this server's own can be deleted from here, so those are kept.
    all.sort_by_key(|snapshot: &Snapshot| snapshot.taken_by_this_server);
    all.drain(..left_out);
    let asleep = storage.disks.iter().filter(|disk| disk.asleep);
    let asleep: Vec<&str> = asleep.map(|disk| disk.name.as_str()).collect();
    let can_have: Vec<Value> = targets
        .iter()
        .map(|target| json!({"disk": target.disk.name, "share": target.share}))
        .collect();
    Ok(json!({
        "snapshots": all,
        "snapshots_left_out": left_out,
        "shares_that_can_have_them": can_have,
        "not_looked_at_because_asleep": asleep,
        "note": "On Btrfs only snapshots taken by this server are listed. A snapshot is on the same \
                 disk as its share, so it isn't a backup. Which ones this server took goes by their \
                 name, so one copied here from another box that has this helper counts too.",
    }))
}

pub(super) fn take(locations: &Locations, disk: &str, share: &str) -> Result<Value, HostError> {
    known_version(locations)?;
    let target = target(locations, disk, share)?;
    let (Some(size), Some(used)) = (target.disk.size_bytes, target.disk.used_bytes) else {
        return Err(HostError::new(
            ErrorCode::Unavailable,
            format!("Unraid doesn't say how full {disk} is."),
        ));
    };
    ensure(
        used.saturating_mul(100) < size.saturating_mul(MAX_PERCENT_USED),
        &format!(
            "{disk} is more than {MAX_PERCENT_USED}% full, and a snapshot keeps deleted files on it."
        ),
    )?;
    let before = target.snapshots(locations)?;
    let ours = before
        .iter()
        .filter(|snapshot| snapshot.taken_by_this_server)
        .count();
    ensure(
        ours < MAX_PER_SHARE,
        &format!(
            "This server already has {ours} snapshots of {share} on {disk}. Delete some first."
        ),
    )?;
    let name = format!("{OURS}{}", chrono::Utc::now().format(STAMP));
    let done = match &target.place {
        Place::Zfs(dataset) => {
            program::run("zfs", &["snapshot", &format!("{dataset}@{name}")], LIMIT)
        }
        Place::Btrfs(source) => {
            let folder = target.folder(locations);
            make_private(folder.parent().unwrap_or(&folder))?;
            make_private(&folder)?;
            let (source, path) = (source.to_string_lossy(), folder.join(&name));
            program::run(
                "btrfs",
                &[
                    "subvolume",
                    "snapshot",
                    "-r",
                    &source,
                    &path.to_string_lossy(),
                ],
                LIMIT,
            )
        }
    };
    // A busy pool can take longer than the limit, and do it all the same.
    let there = target.has(locations, &name).ok_or_else(|| unsure(&name))?;
    if done.is_err() && !there {
        return Err(unsure(&name));
    }
    ensure(there, "The snapshot wasn't taken.")?;
    Ok(json!({
        "disk": disk, "share": share, "snapshot": name,
        "note": "It covers this share on this disk only, and datasets inside it aren't part of it. \
                 Files that apps were writing may be half done in it.",
    }))
}

/// A folder that only root can look into, and that isn't a link to elsewhere.
fn make_private(folder: &std::path::Path) -> Result<(), HostError> {
    use std::os::unix::fs::DirBuilderExt;
    match fs::DirBuilder::new().mode(0o700).create(folder) {
        Err(error) if error.kind() != std::io::ErrorKind::AlreadyExists => {
            return ensure(
                false,
                &format!("Couldn't make the snapshot folder: {error}"),
            );
        }
        _ => {}
    }
    let safe = fs::symlink_metadata(folder).is_ok_and(|found| {
        found.is_dir()
            && found.uid() == rustix::process::geteuid().as_raw()
            && found.mode() & 0o077 == 0
    });
    ensure(safe, "The snapshot folder belongs to someone else.")
}

pub(super) fn delete(
    locations: &Locations,
    disk: &str,
    share: &str,
    snapshot: &str,
) -> Result<Value, HostError> {
    known_version(locations)?;
    let target = target(locations, disk, share)?;
    let known = target.snapshots(locations)?;
    let Some(found) = known.iter().find(|known| known.snapshot == snapshot) else {
        return Err(HostError::new(
            ErrorCode::NotFound,
            format!("There is no snapshot {snapshot:?} of {share} on {disk}."),
        ));
    };
    ensure(
        found.taken_by_this_server,
        "This server didn't take that snapshot, so it doesn't delete it.",
    )?;
    let done = match &target.place {
        // Without -r and -R it deletes this one or nothing.
        Place::Zfs(dataset) => {
            program::run("zfs", &["destroy", &format!("{dataset}@{snapshot}")], LIMIT)
        }
        Place::Btrfs(_) => {
            let folder = target.folder(locations);
            make_private(&folder)?;
            let path = folder.join(snapshot);
            program::run(
                "btrfs",
                &["subvolume", "delete", &path.to_string_lossy()],
                LIMIT,
            )
        }
    };
    match (target.has(locations, snapshot), done) {
        (Some(false), _) => {}
        (Some(true), Ok(_)) => {
            ensure(
                false,
                "The snapshot is still there. Something may be using it.",
            )?;
        }
        _ => return Err(unsure(snapshot)),
    }
    Ok(json!({"deleted": snapshot, "disk": disk, "share": share}))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_its_own_names_count_as_taken_by_this_server() {
        assert!(is_ours("runraid-20270101-120000"));
        for other in [
            "runraid-before-upgrade",
            "runraid-20270101-120000-copy",
            "runraid-20271301-120000",
            "autosnap-20270101-120000",
        ] {
            assert!(!is_ours(other), "{other}");
        }
    }
}
