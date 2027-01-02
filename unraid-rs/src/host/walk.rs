//! Adding up what a folder holds, without ever leaving the disk it is on.
//!
//! Every folder is opened relative to its already open parent with `openat2`,
//! and the kernel refuses a symlink or another file system. A path is never
//! looked up twice, so swapping a folder for a link mid-scan leads nowhere.
//! Nothing is opened except folders, and nothing is written.

use std::{
    collections::{HashMap, HashSet},
    ffi::{CStr, OsStr, OsString},
    os::{
        fd::OwnedFd,
        unix::ffi::{OsStrExt, OsStringExt},
    },
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
    time::Instant,
};

use rustix::{
    fs::{AtFlags, Dir, FileType, Mode, OFlags, ResolveFlags, openat2, statat},
    io::Errno,
};

use super::storage::Mounts;

/// Folder names can be private and there can be millions, so only the top of
/// each share is kept by name: the share, a folder in it, and a folder in that.
pub(super) const LEVELS: usize = 3;
const MAX_NAMED_FOLDERS: usize = 100_000;
/// Files with several names are remembered so they count once.
const MAX_LINKED_FILES: usize = 1_000_000;
/// Each level of nesting holds one folder open.
const MAX_NESTING: usize = 256;

/// Shared with the job, which reports progress and asks the walk to stop.
#[derive(Debug, Default)]
pub(super) struct Progress {
    pub entries: AtomicU64,
    pub cancelled: AtomicBool,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Limits {
    pub deadline: Instant,
    pub max_entries: u64,
}

/// Why a walk ended before it had seen everything.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Stopped {
    Cancelled,
    OutOfTime,
    TooManyFiles,
}

/// A named folder and what is in it on each disk.
#[derive(Debug)]
pub(super) struct Folder {
    pub name: OsString,
    pub parent: Option<usize>,
    /// Totals by disk index, for this folder and everything below it once
    /// [`Totals::roll_up`] has run.
    pub on: Vec<(usize, Sum)>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Sum {
    pub bytes: u64,
    pub files: u64,
}

impl Sum {
    fn add(&mut self, other: Self) {
        self.bytes = self.bytes.saturating_add(other.bytes);
        self.files = self.files.saturating_add(other.files);
    }
}

impl Folder {
    pub fn total(&self) -> Sum {
        self.on.iter().fold(Sum::default(), |mut total, (_, sum)| {
            total.add(*sum);
            total
        })
    }

    fn add(&mut self, disk: usize, sum: Sum) {
        match self.on.iter_mut().find(|(index, _)| *index == disk) {
            Some((_, existing)) => existing.add(sum),
            None => self.on.push((disk, sum)),
        }
    }
}

/// Everything counted so far. Folders with the same path on several disks share
/// one entry, as they do under `/mnt/user`.
#[derive(Debug, Default)]
pub(super) struct Totals {
    pub folders: Vec<Folder>,
    index: HashMap<(Option<usize>, OsString), usize>,
    linked: HashSet<(u64, u64)>,
    /// Folders that couldn't be read.
    pub unreadable: u64,
    /// Other file systems found below a disk, and left alone.
    pub other_mounts: u64,
    /// Folders nested too deeply to follow.
    pub too_deep: u64,
    /// Folders counted in their parent because there were too many to name.
    pub unnamed: u64,
    pub links_forgotten: bool,
}

impl Totals {
    fn folder(&mut self, parent: Option<usize>, name: &OsStr) -> Option<usize> {
        let key = (parent, name.to_owned());
        if let Some(index) = self.index.get(&key) {
            return Some(*index);
        }
        // A share always gets its entry: nothing else could hold its totals.
        if parent.is_some() && self.folders.len() >= MAX_NAMED_FOLDERS {
            return None;
        }
        self.folders.push(Folder {
            name: key.1.clone(),
            parent,
            on: Vec::new(),
        });
        let index = self.folders.len() - 1;
        self.index.insert(key, index);
        Some(index)
    }

    /// Add each folder's totals to its parent. A parent always comes first in
    /// the list, so going backwards adds a folder once it is complete.
    pub fn roll_up(&mut self) {
        for index in (0..self.folders.len()).rev() {
            if let Some(parent) = self.folders[index].parent {
                for (disk, sum) in std::mem::take(&mut self.folders[index].on) {
                    self.folders[parent].add(disk, sum);
                    self.folders[index].on.push((disk, sum));
                }
            }
        }
    }

    fn first_sight(&mut self, device: u64, inode: u64) -> bool {
        if self.linked.len() >= MAX_LINKED_FILES {
            self.links_forgotten = true;
            return true;
        }
        self.linked.insert((device, inode))
    }
}

/// One disk being walked.
pub(super) struct Walk<'a> {
    /// The disk's position in the scan's list, which its totals are filed under.
    pub disk: usize,
    pub root: &'a Path,
    pub mounts: &'a Mounts,
    pub limits: Limits,
    pub progress: &'a Progress,
    pub totals: &'a mut Totals,
}

struct Level {
    dir: Dir,
    /// The nearest folder that is kept by name.
    folder: usize,
    /// How many folders below the share this is, with the share itself as 1.
    depth: usize,
}

const OPEN_DIR: OFlags = OFlags::RDONLY
    .union(OFlags::DIRECTORY)
    .union(OFlags::NOFOLLOW)
    .union(OFlags::CLOEXEC);
const STAY_BELOW: ResolveFlags = ResolveFlags::BENEATH
    .union(ResolveFlags::NO_SYMLINKS)
    .union(ResolveFlags::NO_MAGICLINKS);

/// Open a disk's top folder, `name` being a single folder below `mnt`.
pub(super) fn open_disk(mnt: &Path, name: &str) -> std::io::Result<OwnedFd> {
    let mnt = rustix::fs::open(mnt, OPEN_DIR, Mode::empty())?;
    Ok(openat2(&mnt, name, OPEN_DIR, Mode::empty(), STAY_BELOW)?)
}

impl Walk<'_> {
    /// Add up one share on this disk. A disk without it adds nothing.
    pub fn share(&mut self, root: &OwnedFd, share: &str) -> Result<(), Stopped> {
        let name = OsStr::new(share);
        let mut path = self.root.join(name);
        let dir = match self.open(root, name, &path) {
            Ok(Some(dir)) => dir,
            Ok(None) | Err(Errno::NOENT) => return Ok(()),
            // A file with the share's name, or a link put in its place.
            Err(Errno::NOTDIR | Errno::LOOP) => return Ok(()),
            Err(_) => {
                self.totals.unreadable += 1;
                return Ok(());
            }
        };
        let Some(folder) = self.totals.folder(None, name) else {
            return Ok(());
        };
        let mut levels = vec![Level {
            dir,
            folder,
            depth: 1,
        }];
        while let Some(level) = levels.last_mut() {
            let entry = match level.dir.read() {
                Some(Ok(entry)) => entry,
                Some(Err(_)) => {
                    self.totals.unreadable += 1;
                    levels.pop();
                    path.pop();
                    continue;
                }
                None => {
                    levels.pop();
                    path.pop();
                    continue;
                }
            };
            let name = entry.file_name();
            if is_dot(name) {
                continue;
            }
            self.check_limits()?;
            let Ok(parent) = level.dir.fd() else {
                self.totals.unreadable += 1;
                continue;
            };
            let stat = match statat(
                parent,
                name,
                AtFlags::SYMLINK_NOFOLLOW | AtFlags::NO_AUTOMOUNT,
            ) {
                Ok(stat) => stat,
                // Deleted since the folder was listed.
                Err(Errno::NOENT) => continue,
                Err(_) => {
                    self.totals.unreadable += 1;
                    continue;
                }
            };
            let bytes = u64::try_from(stat.st_blocks).unwrap_or(0) * 512;
            let is_dir = FileType::from_raw_mode(stat.st_mode) == FileType::Directory;
            if !is_dir {
                #[allow(clippy::useless_conversion)]
                let linked = u64::from(stat.st_nlink) > 1;
                if !linked || self.totals.first_sight(stat.st_dev, stat.st_ino) {
                    self.count(level.folder, Sum { bytes, files: 1 });
                }
                continue;
            }

            let name = OsStr::from_bytes(name.to_bytes());
            path.push(name);
            let opened = self.open(parent, name, &path);
            let nested = levels.len();
            let level = levels.last().expect("the level just read");
            match opened {
                Ok(Some(_)) if nested >= MAX_NESTING => {
                    self.totals.too_deep += 1;
                    path.pop();
                }
                Ok(Some(dir)) => {
                    let (mut folder, depth) = (level.folder, level.depth + 1);
                    if depth <= LEVELS {
                        match self.totals.folder(Some(folder), name) {
                            Some(named) => folder = named,
                            None => self.totals.unnamed += 1,
                        }
                    }
                    self.count(folder, Sum { bytes, files: 0 });
                    levels.push(Level { dir, folder, depth });
                }
                Ok(None) => {
                    self.totals.other_mounts += 1;
                    path.pop();
                }
                // Deleted or swapped for something else since it was listed.
                Err(Errno::NOENT | Errno::NOTDIR | Errno::LOOP) => {
                    path.pop();
                }
                Err(_) => {
                    self.totals.unreadable += 1;
                    path.pop();
                }
            }
        }
        Ok(())
    }

    fn count(&mut self, folder: usize, sum: Sum) {
        self.totals.folders[folder].add(self.disk, sum);
    }

    /// Open a folder below `parent`. `None` means another file system is mounted
    /// there that isn't part of this disk.
    fn open(
        &self,
        parent: impl rustix::fd::AsFd,
        name: &OsStr,
        path: &Path,
    ) -> Result<Option<Dir>, Errno> {
        let same_disk = STAY_BELOW | ResolveFlags::NO_XDEV;
        let fd = match openat2(&parent, name, OPEN_DIR, Mode::empty(), same_disk) {
            Err(Errno::XDEV) if self.mounts.is_child_dataset(self.root, path) => {
                openat2(&parent, name, OPEN_DIR, Mode::empty(), STAY_BELOW)?
            }
            Err(Errno::XDEV) => return Ok(None),
            other => other?,
        };
        Dir::new(fd).map(Some)
    }

    fn check_limits(&self) -> Result<(), Stopped> {
        let entries = self.progress.entries.fetch_add(1, Ordering::Relaxed) + 1;
        if self.progress.cancelled.load(Ordering::Relaxed) {
            return Err(Stopped::Cancelled);
        }
        if entries > self.limits.max_entries {
            return Err(Stopped::TooManyFiles);
        }
        if Instant::now() >= self.limits.deadline {
            return Err(Stopped::OutOfTime);
        }
        Ok(())
    }
}

fn is_dot(name: &CStr) -> bool {
    matches!(name.to_bytes(), b"." | b"..")
}

/// The path of a folder from its share down, for people to read.
pub(super) fn display_path(folders: &[Folder], mut index: usize) -> String {
    let mut parts = vec![folders[index].name.clone()];
    while let Some(parent) = folders[index].parent {
        parts.push(folders[parent].name.clone());
        index = parent;
    }
    parts.reverse();
    let joined = parts.iter().map(|part| part.as_bytes()).collect::<Vec<_>>();
    PathBuf::from(OsString::from_vec(joined.join(&b'/')))
        .to_string_lossy()
        .into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, os::unix::fs::symlink, time::Duration};

    fn limits() -> Limits {
        Limits {
            deadline: Instant::now() + Duration::from_secs(60),
            max_entries: u64::MAX,
        }
    }

    fn walk(
        mnt: &Path,
        disks: &[&str],
        share: &str,
        limits: Limits,
        progress: &Progress,
    ) -> (Totals, Result<(), Stopped>) {
        let mounts = Mounts::default();
        let mut totals = Totals::default();
        let mut result = Ok(());
        for (disk, name) in disks.iter().enumerate() {
            let root = open_disk(mnt, name).unwrap();
            result = Walk {
                disk,
                root: &mnt.join(name),
                mounts: &mounts,
                limits,
                progress,
                totals: &mut totals,
            }
            .share(&root, share);
        }
        totals.roll_up();
        (totals, result)
    }

    fn paths(totals: &Totals) -> Vec<(String, u64)> {
        let mut paths: Vec<_> = (0..totals.folders.len())
            .map(|index| {
                (
                    display_path(&totals.folders, index),
                    totals.folders[index].total().files,
                )
            })
            .collect();
        paths.sort();
        paths
    }

    fn write(path: &Path, bytes: usize) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, vec![7_u8; bytes]).unwrap();
    }

    #[test]
    fn adds_up_three_levels_and_merges_disks() {
        let dir = tempfile::tempdir().unwrap();
        let mnt = dir.path();
        write(&mnt.join("disk1/media/films/a/deep/er/one"), 100_000);
        write(&mnt.join("disk1/media/top"), 10);
        write(&mnt.join("disk2/media/films/a/two"), 50_000);
        write(&mnt.join("disk1/secret/three"), 10);

        let (totals, result) = walk(
            mnt,
            &["disk1", "disk2"],
            "media",
            limits(),
            &Progress::default(),
        );
        assert_eq!(result, Ok(()));
        assert_eq!(
            paths(&totals),
            [
                ("media".to_owned(), 3),
                ("media/films".to_owned(), 2),
                ("media/films/a".to_owned(), 2),
            ]
        );
        let share = &totals.folders[0];
        assert_eq!(share.on.len(), 2);
        assert!(share.total().bytes >= 150_000);
    }

    #[test]
    fn a_share_is_counted_after_the_folder_names_ran_out() {
        let dir = tempfile::tempdir().unwrap();
        let mnt = dir.path();
        write(&mnt.join("disk1/media/films/one"), 10);
        let mut totals = Totals::default();
        for index in 0..MAX_NAMED_FOLDERS {
            totals.folder(None, OsStr::new(&format!("other{index}")));
        }
        Walk {
            disk: 0,
            root: &mnt.join("disk1"),
            mounts: &Mounts::default(),
            limits: limits(),
            progress: &Progress::default(),
            totals: &mut totals,
        }
        .share(&open_disk(mnt, "disk1").unwrap(), "media")
        .unwrap();
        let share = totals.folders.last().unwrap();
        assert_eq!(
            (share.name.as_os_str(), share.total().files),
            (OsStr::new("media"), 1)
        );
        assert_eq!(totals.unnamed, 1);
    }

    #[test]
    fn links_are_never_followed() {
        let outside = tempfile::tempdir().unwrap();
        write(&outside.path().join("big"), 500_000);
        let dir = tempfile::tempdir().unwrap();
        let mnt = dir.path();
        write(&mnt.join("disk1/media/one"), 10);
        symlink(outside.path(), mnt.join("disk1/media/folder")).unwrap();
        symlink(outside.path().join("big"), mnt.join("disk1/media/file")).unwrap();
        symlink("..", mnt.join("disk1/media/loop")).unwrap();
        symlink(outside.path(), mnt.join("disk1/linked")).unwrap();
        symlink(outside.path(), mnt.join("disk9")).unwrap();

        let (totals, _) = walk(mnt, &["disk1"], "media", limits(), &Progress::default());
        assert!(totals.folders[0].total().bytes < 100_000);
        assert_eq!(paths(&totals), [("media".to_owned(), 4)]);

        let (totals, _) = walk(mnt, &["disk1"], "linked", limits(), &Progress::default());
        assert!(totals.folders.is_empty());
        assert!(open_disk(mnt, "disk9").is_err());
        assert!(open_disk(&mnt.join("disk1"), "..").is_err());
    }

    #[test]
    fn a_file_with_two_names_counts_once() {
        let dir = tempfile::tempdir().unwrap();
        let mnt = dir.path();
        write(&mnt.join("disk1/media/a/one"), 200_000);
        fs::create_dir(mnt.join("disk1/media/b")).unwrap();
        fs::hard_link(
            mnt.join("disk1/media/a/one"),
            mnt.join("disk1/media/b/again"),
        )
        .unwrap();
        let (totals, _) = walk(mnt, &["disk1"], "media", limits(), &Progress::default());
        let total = totals.folders[0].total();
        assert_eq!(total.files, 1);
        assert!(total.bytes < 300_000, "{total:?}");
    }

    #[test]
    fn stops_when_cancelled_or_over_a_limit() {
        let dir = tempfile::tempdir().unwrap();
        let mnt = dir.path();
        for index in 0..20 {
            write(&mnt.join(format!("disk1/media/{index}")), 1);
        }
        let progress = Progress::default();
        let few = Limits {
            max_entries: 5,
            ..limits()
        };
        let (totals, result) = walk(mnt, &["disk1"], "media", few, &progress);
        assert_eq!(result, Err(Stopped::TooManyFiles));
        assert_eq!(totals.folders[0].total().files, 5);

        let late = Limits {
            deadline: Instant::now(),
            ..limits()
        };
        let (_, result) = walk(mnt, &["disk1"], "media", late, &Progress::default());
        assert_eq!(result, Err(Stopped::OutOfTime));

        let progress = Progress::default();
        progress.cancelled.store(true, Ordering::Relaxed);
        let (_, result) = walk(mnt, &["disk1"], "media", limits(), &progress);
        assert_eq!(result, Err(Stopped::Cancelled));
    }

    #[test]
    fn very_deep_folders_are_reported_not_followed() {
        let dir = tempfile::tempdir().unwrap();
        let mnt = dir.path();
        let mut path = mnt.join("disk1/media");
        for _ in 0..300 {
            path.push("d");
        }
        fs::create_dir_all(&path).unwrap();
        let (totals, result) = walk(mnt, &["disk1"], "media", limits(), &Progress::default());
        assert_eq!(result, Ok(()));
        assert_eq!(totals.too_deep, 1);
    }
}
