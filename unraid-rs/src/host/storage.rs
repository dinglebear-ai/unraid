//! What Unraid says is on this box: its disks, pools and shares.
//!
//! Unraid keeps this in small ini files that only root can write. A request may
//! only name something listed here, so a name can't be turned into a path to
//! somewhere else.

use std::{
    ffi::OsString,
    fs,
    os::unix::ffi::OsStringExt,
    path::{Path, PathBuf},
};

use serde::Serialize;

use super::protocol::{ErrorCode, HostError};

/// Where to read from. Tests point these at a directory of their own.
#[derive(Debug, Clone)]
pub(super) struct Locations {
    pub mnt: PathBuf,
    pub state: PathBuf,
    pub mountinfo: PathBuf,
}

impl Default for Locations {
    fn default() -> Self {
        Self {
            mnt: "/mnt".into(),
            state: "/var/local/emhttp".into(),
            mountinfo: "/proc/self/mountinfo".into(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum DiskKind {
    Array,
    Pool,
}

/// One array disk or one whole pool.
#[derive(Debug, Clone)]
pub(super) struct Disk {
    pub name: String,
    pub kind: DiskKind,
    pub asleep: bool,
    pub mounted: bool,
    pub size_bytes: Option<u64>,
    pub used_bytes: Option<u64>,
}

#[derive(Debug, Clone)]
pub(super) struct Share {
    pub name: String,
    use_cache: String,
    pool: String,
    second_pool: String,
}

#[derive(Debug, Clone)]
pub(super) struct Storage {
    pub disks: Vec<Disk>,
    pub shares: Vec<Share>,
    pub mounts: Mounts,
    pub parity_running: bool,
}

pub(super) fn read_ini(locations: &Locations, file: &str) -> Result<Vec<Section>, HostError> {
    fs::read(locations.state.join(file))
        .map(|bytes| parse_ini(&String::from_utf8_lossy(&bytes)))
        .map_err(|error| {
            HostError::new(
                ErrorCode::Unavailable,
                format!("Couldn't read Unraid's {file}: {error}"),
            )
        })
}

pub(super) fn find<'a>(sections: &'a [Section], key: &str) -> Option<&'a str> {
    sections.iter().find_map(|section| section.get(key))
}

/// Refuse to change anything on a version of Unraid this wasn't written for.
pub(super) fn known_version(locations: &Locations) -> Result<(), HostError> {
    let vars = read_ini(locations, "var.ini")?;
    let version = find(&vars, "version").unwrap_or("unknown");
    if version.starts_with("7.") {
        return Ok(());
    }
    Err(HostError::new(
        ErrorCode::Unavailable,
        format!("The helper only makes changes on Unraid version 7, and this box runs {version}."),
    ))
}

/// Refuse a request that is meant for another Unraid box. The MCP server can
/// manage several, and only this one's disks are here to answer about.
pub(super) fn ensure_this_box(locations: &Locations, boxes: &[String]) -> Result<(), HostError> {
    let vars = read_ini(locations, "var.ini")?;
    let is_this_box = ["flashGUID", "regGUID"]
        .iter()
        .filter_map(|key| find(&vars, key))
        .filter(|guid| !guid.is_empty())
        .any(|guid| boxes.iter().any(|other| other.eq_ignore_ascii_case(guid)));
    if is_this_box {
        return Ok(());
    }
    Err(HostError::new(
        ErrorCode::OtherBox,
        "This is about another Unraid box than the one the host helper runs on. It only works for \
         the box it is on. Another box needs the plugin too, and has to be paired with this server.",
    ))
}

impl Storage {
    pub fn read(locations: &Locations) -> Result<Self, HostError> {
        let read = |file: &str| read_ini(locations, file);
        let vars = read("var.ini")?;
        let var = |key: &str| find(&vars, key);
        if var("fsState") != Some("Started") {
            return Err(HostError::new(
                ErrorCode::Unavailable,
                "The array isn't started, so there are no disks to read.",
            ));
        }
        let mounts = Mounts::parse(&fs::read(&locations.mountinfo).map_err(|error| {
            HostError::new(
                ErrorCode::Internal,
                format!("Couldn't read the list of mounted disks: {error}"),
            )
        })?);
        Ok(Self {
            disks: disks(&read("disks.ini")?, &mounts, &locations.mnt),
            shares: read("shares.ini")?.iter().filter_map(share).collect(),
            parity_running: var("mdResync").is_some_and(|value| !matches!(value, "" | "0")),
            mounts,
        })
    }
}

impl Share {
    /// Why files of this share on `disk` will stay there, or `None` when that is
    /// where they belong or the mover will move them on.
    pub fn stuck_reason(&self, disk: &Disk) -> Option<String> {
        let pool = if self.pool.is_empty() {
            "cache"
        } else {
            &self.pool
        };
        let on_array = disk.kind == DiskKind::Array;
        let belongs = match self.use_cache.as_str() {
            "no" => on_array,
            "only" => !on_array && disk.name == pool,
            "yes" | "prefer" if self.second_pool.is_empty() => on_array || disk.name == pool,
            "yes" | "prefer" => !on_array && (disk.name == pool || disk.name == self.second_pool),
            // A setting this version doesn't know proves nothing.
            _ => return None,
        };
        (!belongs).then(|| match self.use_cache.as_str() {
            "no" => "The share is set to the array only, and the mover skips it.".to_owned(),
            "only" => format!("The share is set to the pool {pool} only, and the mover skips it."),
            _ if self.second_pool.is_empty() => {
                format!("The mover only moves this share between the pool {pool} and the array.")
            }
            _ => format!(
                "The mover only moves this share between the pools {pool} and {}.",
                self.second_pool
            ),
        })
    }
}

/// Names under `/mnt` that show files from other disks a second time, or that
/// aren't local disks at all.
const NEVER_A_DISK: &[&str] = &["user", "user0", "disks", "remotes", "addons", "rootshare"];

fn disks(sections: &[Section], mounts: &Mounts, mnt: &Path) -> Vec<Disk> {
    let of_kind = |section: &Section| match section.get("type") {
        Some("Data") => Some(DiskKind::Array),
        Some("Cache") => Some(DiskKind::Pool),
        _ => None,
    };
    sections
        .iter()
        .filter_map(|section| {
            let kind = of_kind(section)?;
            let name = section.name.as_str();
            // Members of a pool have entries of their own (cache2, cache~log).
            // Only the entry named after the pool stands for its file system.
            if !is_disk_name(name) || (kind == DiskKind::Pool && pool_of(name) != name) {
                return None;
            }
            let asleep = |section: &Section| section.get("spundown") == Some("1");
            let kibibytes = |key: &str| section.get(key)?.parse::<u64>().ok()?.checked_mul(1024);
            let size_bytes = kibibytes("fsSize").filter(|size| *size > 0);
            Some(Disk {
                name: name.to_owned(),
                kind,
                asleep: match kind {
                    DiskKind::Array => asleep(section),
                    DiskKind::Pool => sections.iter().any(|member| {
                        of_kind(member) == Some(DiskKind::Pool)
                            && pool_of(&member.name) == name
                            && asleep(member)
                    }),
                },
                mounted: mounts.at(&mnt.join(name)).is_some(),
                size_bytes,
                used_bytes: size_bytes.and_then(|size| {
                    kibibytes("fsUsed").or_else(|| size.checked_sub(kibibytes("fsFree")?))
                }),
            })
        })
        .collect()
}

fn is_disk_name(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('.')
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"-_.".contains(&byte))
        && !NEVER_A_DISK.contains(&name)
}

/// The pool a member belongs to. Unraid adds a number, or `~` and a role.
fn pool_of(member: &str) -> &str {
    member
        .split('~')
        .next()
        .unwrap_or(member)
        .trim_end_matches(|c: char| c.is_ascii_digit())
}

fn share(section: &Section) -> Option<Share> {
    let get = |key: &str| section.get(key).unwrap_or_default().to_owned();
    let name = section.get("name").unwrap_or(&section.name);
    is_single_folder(name).then(|| Share {
        name: name.to_owned(),
        use_cache: get("useCache"),
        pool: get("cachePool"),
        second_pool: get("cachePool2"),
    })
}

/// A share is one folder at the top of a disk, never a longer path.
fn is_single_folder(name: &str) -> bool {
    !matches!(name, "" | "." | "..") && !name.contains(['/', '\0'])
}

// ── mounted file systems ──────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub(super) struct Mount {
    point: PathBuf,
    pub fs_type: String,
    pub source: String,
}

#[derive(Debug, Clone, Default)]
pub(super) struct Mounts(Vec<Mount>);

impl Mounts {
    pub(super) fn parse(mountinfo: &[u8]) -> Self {
        // 36 35 98:0 / /mnt/disk1 rw,noatime master:1 - xfs /dev/md1p1 rw
        Self(
            mountinfo
                .split(|byte| *byte == b'\n')
                .filter_map(|line| {
                    let fields: Vec<&[u8]> = line.split(|byte| *byte == b' ').collect();
                    let separator = fields.iter().position(|field| *field == b"-")?;
                    Some(Mount {
                        point: OsString::from_vec(unescape(fields.get(4)?)).into(),
                        fs_type: String::from_utf8_lossy(fields.get(separator + 1)?).into_owned(),
                        source: String::from_utf8_lossy(&unescape(fields.get(separator + 2)?))
                            .into_owned(),
                    })
                })
                .collect(),
        )
    }

    /// The file system mounted at exactly `path`. The newest one hides the rest.
    pub fn at(&self, path: &Path) -> Option<&Mount> {
        self.0.iter().rev().find(|mount| mount.point == path)
    }

    /// Whether anything is mounted at `path` or below it.
    pub fn any_below(&self, path: &Path) -> bool {
        self.0.iter().any(|mount| mount.point.starts_with(path))
    }

    /// Whether anything is mounted below `path`, whatever is mounted there itself.
    pub fn any_inside(&self, path: &Path) -> bool {
        self.inside(path).next().is_some()
    }

    /// What is mounted below `path`, as paths from there. Without the snapshots that
    /// ZFS mounts for a few minutes when someone looks at them.
    pub fn inside<'a>(&'a self, path: &'a Path) -> impl Iterator<Item = &'a Path> {
        let below = self
            .0
            .iter()
            .map(move |mount| mount.point.strip_prefix(path));
        below
            .flatten()
            .filter(|rest| !rest.as_os_str().is_empty() && !rest.iter().any(|part| part == ".zfs"))
    }

    /// Whether the mount at `path` is a ZFS dataset inside the pool or disk
    /// mounted at `root`. Unraid gives a share on ZFS its own dataset, and each
    /// one is a mount, so these belong to the disk. Any other mount below it,
    /// such as a container's file system, is a second view of files or something
    /// else entirely.
    pub fn is_child_dataset(&self, root: &Path, path: &Path) -> bool {
        let (Some(root), Some(child)) = (self.at(root), self.at(path)) else {
            return false;
        };
        root.fs_type == "zfs"
            && child.fs_type == "zfs"
            && child
                .source
                .strip_prefix(root.source.as_str())
                .is_some_and(|rest| rest.starts_with('/'))
    }
}

/// mountinfo writes a space, tab, newline and backslash as octal.
fn unescape(field: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(field.len());
    let mut rest = field;
    while let Some((&byte, tail)) = rest.split_first() {
        let octal = (byte == b'\\')
            .then(|| tail.get(..3))
            .flatten()
            .and_then(|digits| std::str::from_utf8(digits).ok())
            .and_then(|digits| u8::from_str_radix(digits, 8).ok());
        out.push(octal.unwrap_or(byte));
        rest = if octal.is_some() { &tail[3..] } else { tail };
    }
    out
}

// ── ini files ─────────────────────────────────────────────────────────────────

#[derive(Debug, Default)]
pub(super) struct Section {
    pub name: String,
    values: Vec<(String, String)>,
}

impl Section {
    pub fn get(&self, key: &str) -> Option<&str> {
        self.values
            .iter()
            .rev()
            .find(|(candidate, _)| candidate == key)
            .map(|(_, value)| value.as_str())
    }
}

/// Parse `["section"]` headers and `key="value"` lines. A quoted value may run
/// over several lines, and text inside it is never read as a header.
pub(super) fn parse_ini(text: &str) -> Vec<Section> {
    let mut sections = vec![Section::default()];
    let mut lines = text.lines();
    while let Some(line) = lines.next() {
        let line = line.trim();
        if let Some(header) = line
            .strip_prefix('[')
            .and_then(|rest| rest.strip_suffix(']'))
        {
            sections.push(Section {
                name: header.trim_matches('"').to_owned(),
                ..Section::default()
            });
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = match value.strip_prefix('"') {
            None => value.to_owned(),
            Some(first) => {
                let mut value = first.to_owned();
                while !ends_quote(&value) {
                    let Some(next) = lines.next() else { break };
                    value.push('\n');
                    value.push_str(next.trim_end());
                }
                value.strip_suffix('"').unwrap_or(&value).to_owned()
            }
        };
        if let Some(section) = sections.last_mut() {
            section.values.push((key.trim().to_owned(), value));
        }
    }
    sections
}

/// Whether a value ends in a quote that closes it, not in an escaped one.
fn ends_quote(value: &str) -> bool {
    value.strip_suffix('"').is_some_and(|rest| {
        let backslashes = rest.len() - rest.trim_end_matches('\\').len();
        backslashes.is_multiple_of(2)
    })
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    pub(crate) const DISKS_INI: &str = r#"
["parity"]
name="parity"
type="Parity"
spundown="0"
["disk1"]
name="disk1"
type="Data"
spundown="0"
fsSize="1000"
fsFree="400"
fsUsed="600"
["disk2"]
name="disk2"
type="Data"
spundown="1"
fsSize="1000"
fsFree="900"
["cache"]
name="cache"
type="Cache"
spundown="0"
fsSize="500"
fsFree="100"
["cache2"]
name="cache2"
type="Cache"
spundown="0"
fsSize="0"
["fast"]
name="fast"
type="Cache"
spundown="0"
["fast~special"]
name="fast~special"
type="Cache"
spundown="1"
["flash"]
name="flash"
type="Flash"
"#;

    pub(crate) const SHARES_INI: &str = r#"
["appdata"]
name="appdata"
comment="application data"
useCache="prefer"
cachePool="cache"
cachePool2=""
["media"]
name="media"
comment="said \"hi\"
["fake"]
end"
useCache="no"
cachePool=""
["system"]
name="system"
useCache="only"
cachePool="cache"
"#;

    pub(crate) fn mountinfo(mnt: &Path) -> String {
        let mnt = mnt.display();
        format!(
            "1 0 0:1 / / rw - rootfs rootfs rw\n\
             2 1 9:1 / {mnt}/disk1 rw shared:1 - xfs /dev/md1p1 rw\n\
             3 1 9:2 / {mnt}/disk2 rw shared:2 - xfs /dev/md2p1 rw\n\
             4 1 0:40 / {mnt}/cache rw shared:3 - btrfs /dev/sdb1 rw\n\
             5 1 0:41 / {mnt}/user rw - fuse.shfs shfs rw\n"
        )
    }

    fn storage() -> Storage {
        let mounts = Mounts::parse(mountinfo(Path::new("/mnt")).as_bytes());
        Storage {
            disks: disks(&parse_ini(DISKS_INI), &mounts, Path::new("/mnt")),
            shares: parse_ini(SHARES_INI).iter().filter_map(share).collect(),
            mounts,
            parity_running: false,
        }
    }

    #[test]
    fn lists_each_array_disk_and_pool_once() {
        let storage = storage();
        let names: Vec<_> = storage
            .disks
            .iter()
            .map(|disk| (disk.name.as_str(), disk.asleep, disk.mounted))
            .collect();
        assert_eq!(
            names,
            [
                ("disk1", false, true),
                ("disk2", true, true),
                ("cache", false, true),
                // Asleep because one of its members is.
                ("fast", true, false),
            ]
        );
        assert_eq!(storage.disks[0].used_bytes, Some(600 * 1024));
        assert_eq!(storage.disks[1].used_bytes, Some(100 * 1024));
        assert_eq!(storage.disks[3].size_bytes, None);
    }

    #[test]
    fn a_share_comment_cannot_add_a_share() {
        let names: Vec<_> = storage()
            .shares
            .into_iter()
            .map(|share| share.name)
            .collect();
        assert_eq!(names, ["appdata", "media", "system"]);
    }

    #[test]
    fn names_that_are_paths_are_never_listed() {
        for name in ["", ".", "..", "a/b", "/etc", "../../etc", "a\0b"] {
            assert!(!is_single_folder(name), "{name:?}");
        }
        assert!(is_single_folder("My Media & más"));
        for name in ["user", "user0", "remotes", "..", "a/b", "cache pool", ""] {
            assert!(!is_disk_name(name), "{name:?}");
        }
    }

    #[test]
    fn stuck_files_follow_the_share_setting() {
        let disk = |name: &str, kind| Disk {
            name: name.into(),
            kind,
            asleep: false,
            mounted: true,
            size_bytes: None,
            used_bytes: None,
        };
        let array = disk("disk1", DiskKind::Array);
        let cache = disk("cache", DiskKind::Pool);
        let other = disk("fast", DiskKind::Pool);
        let share = |use_cache: &str, second: &str| Share {
            name: "s".into(),
            use_cache: use_cache.into(),
            pool: "cache".into(),
            second_pool: second.into(),
        };
        for (setting, second, stuck) in [
            ("no", "", [false, true, true]),
            ("only", "", [true, false, true]),
            ("yes", "", [false, false, true]),
            ("prefer", "", [false, false, true]),
            ("yes", "fast", [true, false, false]),
            ("something-new", "", [false, false, false]),
        ] {
            let share = share(setting, second);
            let got = [&array, &cache, &other].map(|disk| share.stuck_reason(disk).is_some());
            assert_eq!(got, stuck, "{setting} {second}");
        }
    }

    #[test]
    fn only_zfs_datasets_of_the_same_disk_count_as_part_of_it() {
        let mounts = Mounts::parse(
            b"1 0 0:1 / /mnt/tank rw - zfs tank rw\n\
              2 1 0:2 / /mnt/tank/app\\040data rw - zfs tank/app\\040data rw\n\
              3 1 0:3 / /mnt/tank/other rw - zfs tank2/other rw\n\
              4 1 0:4 / /mnt/tank/docker/merged rw - overlay overlay rw\n\
              5 1 0:5 / /mnt/disk1 rw - xfs /dev/md1p1 rw\n\
              6 1 0:6 / /mnt/disk1/z rw - zfs tank/z rw\n",
        );
        let tank = Path::new("/mnt/tank");
        assert!(mounts.is_child_dataset(tank, Path::new("/mnt/tank/app data")));
        for not in [
            "/mnt/tank/other",
            "/mnt/tank/docker/merged",
            "/mnt/tank",
            "/mnt/tank/x",
        ] {
            assert!(!mounts.is_child_dataset(tank, Path::new(not)), "{not}");
        }
        assert!(!mounts.is_child_dataset(Path::new("/mnt/disk1"), Path::new("/mnt/disk1/z")));
        assert!(mounts.any_inside(tank) && mounts.any_inside(Path::new("/mnt/tank/docker")));
        assert!(!mounts.any_inside(Path::new("/mnt/tank/app data")));
    }
}
