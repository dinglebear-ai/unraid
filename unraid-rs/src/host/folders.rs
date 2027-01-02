//! Folders on this box's shares, opened so that a link can't lead elsewhere.
//!
//! Anyone who may write to a share can put a link in it, so a path is opened
//! once, without following any, and everything after that goes through the open
//! folder.

use std::{
    fs,
    os::{
        fd::{AsRawFd, OwnedFd},
        unix::fs::MetadataExt,
    },
    path::{Component, Path, PathBuf},
};

use rustix::fs::{Mode, OFlags, ResolveFlags, mkdirat, openat2};

use super::{
    protocol::{ErrorCode, HostError},
    storage::{Locations, Storage, find, parse_ini},
};

const OPEN_DIR: OFlags = OFlags::RDONLY
    .union(OFlags::DIRECTORY)
    .union(OFlags::NOFOLLOW)
    .union(OFlags::CLOEXEC);
const STAY_BELOW: ResolveFlags = ResolveFlags::BENEATH
    .union(ResolveFlags::NO_SYMLINKS)
    .union(ResolveFlags::NO_MAGICLINKS);

fn unavailable(message: String) -> HostError {
    HostError::new(ErrorCode::Unavailable, message)
}

/// A folder in a share: `/mnt/<root>/<share>/<rest>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Place {
    /// `user`, or the name of a disk or pool.
    pub root: String,
    pub share: String,
    pub rest: PathBuf,
}

impl Place {
    pub fn parse(mnt: &Path, path: &Path) -> Option<Self> {
        let mut parts = path.strip_prefix(mnt).ok()?.components();
        let mut next = || match parts.next()? {
            Component::Normal(part) => part.to_str().map(str::to_owned),
            _ => None,
        };
        let (root, share) = (next()?, next()?);
        let rest = parts.as_path().to_owned();
        rest.components()
            .all(|part| matches!(part, Component::Normal(_)))
            .then_some(Self { root, share, rest })
    }

    pub fn path(&self, mnt: &Path) -> PathBuf {
        mnt.join(&self.root).join(&self.share).join(&self.rest)
    }

    /// Whether both can be the same folder, seen through different roots.
    pub fn overlaps(&self, other: &Self) -> bool {
        self.share == other.share
            && (self.rest.starts_with(&other.rest) || other.rest.starts_with(&self.rest))
    }

    pub fn parent(&self) -> Option<(Self, String)> {
        let name = self.rest.file_name()?.to_str()?.to_owned();
        let rest = self.rest.parent()?.to_owned();
        Some((
            Self {
                rest,
                ..self.clone()
            },
            name,
        ))
    }

    pub fn open(&self, locations: &Locations, storage: &Storage) -> Result<OwnedFd, HostError> {
        let shown = self.path(&locations.mnt);
        let failed = |error: std::io::Error| {
            unavailable(format!("Couldn't open {}: {error}", shown.display()))
        };
        let is_disk = |name: &str| {
            storage
                .disks
                .iter()
                .any(|disk| disk.mounted && disk.name == name)
        };
        if self.root != "user" && !is_disk(&self.root) {
            return Err(unavailable(format!(
                "{} isn't on a mounted disk or pool of this box.",
                shown.display()
            )));
        }
        let mut share = locations.mnt.join(&self.root).join(&self.share);
        // Unraid makes the folder of a share that is on one pool only a link to
        // that pool. Any other link is refused.
        if self.root == "user"
            && let Ok(target) = fs::read_link(&share)
        {
            let on_disk = Self::parse(&locations.mnt, &target).filter(|target| {
                is_disk(&target.root)
                    && target.share == self.share
                    && target.rest.as_os_str().is_empty()
            });
            share = on_disk
                .ok_or_else(|| unavailable(format!("{} is a link.", shown.display())))?
                .path(&locations.mnt);
        }
        let share = rustix::fs::open(&share, OPEN_DIR, Mode::empty())
            .map_err(|error| failed(error.into()))?;
        if self.rest.as_os_str().is_empty() {
            return Ok(share);
        }
        openat2(&share, &self.rest, OPEN_DIR, Mode::empty(), STAY_BELOW)
            .map_err(|error| failed(error.into()))
    }
}

/// Whether an app that was given `source` can get to `place`. That can also be
/// through a link, or from above, as with all of `/mnt`.
pub(super) fn reaches(mnt: &Path, source: &Path, place: &Place) -> bool {
    let leads_there = |source: &Path| match Place::parse(mnt, source) {
        Some(given) => given.overlaps(place),
        None => source.is_absolute() && (mnt.starts_with(source) || source.parent() == Some(mnt)),
    };
    leads_there(source) || fs::canonicalize(source).is_ok_and(|real| leads_there(&real))
}

/// A path to an open folder, good for as long as it stays open.
pub(super) fn path_of(folder: &OwnedFd) -> PathBuf {
    format!("/proc/self/fd/{}", folder.as_raw_fd()).into()
}

/// A folder in `parent` that only root can look into, made if it is missing.
pub(super) fn private(parent: &OwnedFd, name: &str) -> Result<OwnedFd, HostError> {
    match mkdirat(parent, name, Mode::RWXU) {
        Ok(()) | Err(rustix::io::Errno::EXIST) => {}
        Err(error) => return Err(unavailable(format!("Couldn't make {name}: {error}"))),
    }
    existing_private(parent, name)?
        .ok_or_else(|| unavailable(format!("{name} went away right after it was made.")))
}

/// The same, or nothing if there is none.
pub(super) fn existing_private(parent: &OwnedFd, name: &str) -> Result<Option<OwnedFd>, HostError> {
    let folder = match openat2(parent, name, OPEN_DIR, Mode::empty(), STAY_BELOW) {
        Ok(folder) => folder,
        Err(rustix::io::Errno::NOENT) => return Ok(None),
        Err(error) => return Err(unavailable(format!("Couldn't open {name}: {error}"))),
    };
    let found = fs::metadata(path_of(&folder))
        .map_err(|error| unavailable(format!("Couldn't look at {name}: {error}")))?;
    if found.uid() != rustix::process::geteuid().as_raw() || found.mode() & 0o077 != 0 {
        return Err(unavailable(format!(
            "There is a folder {name} that others can open, so it isn't used."
        )));
    }
    Ok(Some(folder))
}

/// Where Docker apps keep their data, from Unraid's Docker settings.
pub(super) fn appdata(mnt: &Path, docker_config: &Path) -> Result<Place, HostError> {
    let text = fs::read_to_string(docker_config)
        .map_err(|error| unavailable(format!("Couldn't read Unraid's Docker settings: {error}")))?;
    let sections = parse_ini(&text);
    let path = find(&sections, "DOCKER_APP_CONFIG_PATH")
        .filter(|path| !path.is_empty())
        .unwrap_or("/mnt/user/appdata/");
    Place::parse(mnt, Path::new(path))
        .ok_or_else(|| unavailable(format!("The appdata folder {path:?} isn't in a share.")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::storage::Mounts;
    use std::os::unix::fs::{PermissionsExt, symlink};

    fn place(path: &str) -> Option<Place> {
        Place::parse(Path::new("/mnt"), Path::new(path))
    }

    #[test]
    fn only_a_folder_in_a_share_is_a_place() {
        for bad in [
            "/mnt",
            "/mnt/user",
            "/etc/x/y",
            "/mnt/user/../etc",
            "/mnt/user/a/../b",
            "mnt/a/b",
        ] {
            assert_eq!(place(bad), None, "{bad}");
        }
        let plex = place("/mnt/user/appdata/plex/").unwrap();
        assert!(plex.overlaps(&place("/mnt/cache/appdata/plex/config").unwrap()));
        assert!(plex.overlaps(&place("/mnt/cache/appdata").unwrap()));
        assert!(!plex.overlaps(&place("/mnt/cache/appdata/plex2").unwrap()));
        assert_eq!(plex.parent().unwrap().1, "plex");
        assert!(place("/mnt/user/appdata").unwrap().parent().is_none());
    }

    #[test]
    fn an_app_reaches_a_folder_from_above_and_through_a_link() {
        let dir = tempfile::tempdir().unwrap();
        let mnt = fs::canonicalize(dir.path()).unwrap();
        fs::create_dir_all(mnt.join("cache/appdata/plex")).unwrap();
        fs::create_dir_all(mnt.join("other")).unwrap();
        symlink(mnt.join("cache/appdata"), mnt.join("other/way")).unwrap();
        let plex = Place::parse(&mnt, &mnt.join("user/appdata/plex")).unwrap();
        for source in [
            "",
            "cache",
            "user/appdata",
            "cache/appdata/plex/db",
            "other/way",
        ] {
            assert!(reaches(&mnt, &mnt.join(source), &plex), "{source}");
        }
        assert!(reaches(&mnt, Path::new("/"), &plex));
        for source in ["cache/appdata/sonarr", "user/media", "other/none"] {
            assert!(!reaches(&mnt, &mnt.join(source), &plex), "{source}");
        }
        assert!(!reaches(&mnt, Path::new("/etc/localtime"), &plex));
    }

    #[test]
    fn links_lead_nowhere_except_from_a_share_to_its_own_pool() {
        let dir = tempfile::tempdir().unwrap();
        let mnt = dir.path();
        fs::create_dir_all(mnt.join("cache/appdata/plex")).unwrap();
        fs::create_dir_all(mnt.join("user")).unwrap();
        symlink(mnt.join("cache/appdata"), mnt.join("user/appdata")).unwrap();
        symlink("/etc", mnt.join("user/other")).unwrap();
        symlink("/etc", mnt.join("cache/appdata/link")).unwrap();
        let locations = Locations {
            mnt: mnt.into(),
            ..Locations::default()
        };
        let storage = Storage {
            disks: vec![crate::host::storage::Disk {
                name: "cache".into(),
                kind: crate::host::storage::DiskKind::Pool,
                asleep: false,
                mounted: true,
                size_bytes: None,
                used_bytes: None,
            }],
            shares: Vec::new(),
            mounts: Mounts::default(),
            parity_running: false,
        };
        let open = |path: &str| {
            Place::parse(mnt, &mnt.join(path))
                .unwrap()
                .open(&locations, &storage)
        };
        assert!(open("user/appdata/plex").is_ok());
        assert!(open("cache/appdata/plex").is_ok());
        for bad in [
            "user/other",
            "user/appdata/link",
            "cache/appdata/link",
            "disk9/appdata",
        ] {
            assert!(open(bad).is_err(), "{bad}");
        }

        let parent = open("cache/appdata").unwrap();
        assert!(existing_private(&parent, "mine").unwrap().is_none());
        assert!(private(&parent, "mine").is_ok());
        assert!(private(&parent, "link").is_err());
        fs::set_permissions(
            mnt.join("cache/appdata/plex"),
            fs::Permissions::from_mode(0o755),
        )
        .unwrap();
        assert!(private(&parent, "plex").is_err());
    }
}
