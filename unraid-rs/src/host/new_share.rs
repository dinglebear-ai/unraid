//! Makes a user share with Unraid's default settings, which is a new folder.

use std::{
    fs,
    os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt, fchown},
    path::Path,
};

use serde_json::{Value, json};

use super::{
    protocol::{ErrorCode, HostError},
    storage::{Locations, Storage, find, known_version, read_ini},
};

/// `nobody:users`, which owns every share on Unraid.
const OWNER: (u32, u32) = (99, 100);
const OLD_SETTINGS: &str = "/boot/config/shares";

/// The rules of Unraid's own page for adding a share.
fn check_name(name: &str) -> Result<(), HostError> {
    let fine = name.len() <= 40
        && name.starts_with(|c: char| c.is_ascii_alphabetic())
        && !name.ends_with('.')
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"._-".contains(&byte));
    if fine {
        return Ok(());
    }
    Err(HostError::invalid(
        "A share's name starts with a letter, has at most 40 letters, digits, dots, hyphens and \
         underscores, and doesn't end with a dot.",
    ))
}

/// Whether a folder has an entry of that name, in upper or lower case.
fn has(folder: &Path, name: &str) -> Result<bool, HostError> {
    match fs::read_dir(folder) {
        Ok(entries) => Ok(entries.flatten().any(|entry| {
            entry
                .file_name()
                .to_string_lossy()
                .eq_ignore_ascii_case(name)
        })),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(HostError::new(
            ErrorCode::Unavailable,
            format!("Couldn't look in {}: {error}", folder.display()),
        )),
    }
}

pub(super) fn create(locations: &Locations, name: &str) -> Result<Value, HostError> {
    create_as(locations, name, Path::new(OLD_SETTINGS), OWNER)
}

fn create_as(
    locations: &Locations,
    name: &str,
    old_settings: &Path,
    owner: (u32, u32),
) -> Result<Value, HostError> {
    known_version(locations)?;
    check_name(name)?;
    let taken = |by: &str| {
        HostError::new(
            ErrorCode::Unavailable,
            format!("{name:?} is already taken: {by}. Nothing was changed."),
        )
    };
    let storage = Storage::read(locations)?;
    let vars = read_ini(locations, "var.ini")?;
    let reserved = find(&vars, "reservedNames").unwrap_or_default();
    if reserved
        .split(',')
        .any(|word| word.trim().eq_ignore_ascii_case(name))
    {
        return Err(taken("Unraid keeps that name for itself"));
    }
    if storage
        .shares
        .iter()
        .any(|share| share.name.eq_ignore_ascii_case(name))
    {
        return Err(taken("there is a share with that name"));
    }
    if storage
        .disks
        .iter()
        .any(|disk| disk.name.eq_ignore_ascii_case(name))
    {
        return Err(taken("there is a disk or pool with that name"));
    }
    let shares = locations.mnt.join("user");
    // Without user shares, this would be a folder in memory.
    if storage.mounts.at(&shares).is_none() {
        return Err(HostError::new(
            ErrorCode::Unavailable,
            "User shares are off on this box.",
        ));
    }
    let mounted = storage.disks.iter().filter(|disk| disk.mounted);
    for folder in mounted
        .map(|disk| locations.mnt.join(&disk.name))
        .chain([shares.clone()])
    {
        if has(&folder, name)? {
            return Err(taken("there is a folder with that name on a disk"));
        }
    }
    if has(old_settings, &format!("{name}.cfg"))? {
        return Err(taken(
            "the boot drive still has settings of an old share with that name, which would apply again",
        ));
    }
    let folder = shares.join(name);
    let failed = |error: std::io::Error| {
        HostError::new(
            ErrorCode::Unavailable,
            format!("Couldn't make the share: {error}"),
        )
    };
    fs::create_dir(&folder).map_err(failed)?;
    // Through the open folder, so that nothing put in its place gets these rights.
    let finish = || {
        let opened = fs::OpenOptions::new()
            .read(true)
            .custom_flags(
                (rustix::fs::OFlags::DIRECTORY | rustix::fs::OFlags::NOFOLLOW)
                    .bits()
                    .cast_signed(),
            )
            .open(&folder)?;
        opened.set_permissions(fs::Permissions::from_mode(0o777))?;
        fchown(&opened, Some(owner.0), Some(owner.1))?;
        opened.metadata()
    };
    let finished = finish();
    match finished {
        Ok(found) if found.is_dir() && found.uid() == owner.0 => Ok(json!({
            "created": name,
            "on": storage
                .disks
                .iter()
                .filter(|disk| disk.mounted && locations.mnt.join(&disk.name).join(name).is_dir())
                .map(|disk| &disk.name)
                .collect::<Vec<_>>(),
            "note": "It has Unraid's default settings. Unraid chose the disk or pool in \"on\". Its page under Shares sets where its files go \
                     and who can open it over the network. Unraid may list it only after that page is \
                     opened.",
        })),
        other => {
            // It is empty, so this takes back only what was just made.
            let _ = fs::remove_dir(&folder);
            Err(failed(other.err().unwrap_or_else(|| {
                std::io::Error::other("its owner is wrong")
            })))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_share_is_made_only_under_a_free_and_proper_name() {
        let dir = tempfile::tempdir().unwrap();
        let at = dir.path();
        for folder in ["user", "disk1/Left", "old"] {
            fs::create_dir_all(at.join(folder)).unwrap();
        }
        fs::write(at.join("old/gone.cfg"), "").unwrap();
        fs::write(
            at.join("var.ini"),
            "version=\"7.4.1\"\nfsState=\"Started\"\nreservedNames=\"parity,user\"\n",
        )
        .unwrap();
        fs::write(
            at.join("disks.ini"),
            "[\"disk1\"]\ntype=\"Data\"\n[\"cache\"]\ntype=\"Cache\"\n",
        )
        .unwrap();
        fs::write(at.join("shares.ini"), "[\"media\"]\nname=\"media\"\n").unwrap();
        let mount =
            |name: &str| format!("1 1 0:1 / {} rw - xfs /dev/x rw\n", at.join(name).display());
        fs::write(at.join("mounts"), mount("disk1")).unwrap();
        let locations = Locations {
            mnt: at.into(),
            state: at.into(),
            mountinfo: at.join("mounts"),
        };
        let me = (
            rustix::process::geteuid().as_raw(),
            rustix::process::getegid().as_raw(),
        );
        let create = |name: &str| create_as(&locations, name, &at.join("old"), me);
        assert!(create("new").unwrap_err().message.contains("are off"));
        fs::write(at.join("mounts"), mount("disk1") + &mount("user")).unwrap();
        for bad in ["", "9a", "a/b", "..", "a b", "a.", &"a".repeat(41)] {
            assert!(
                create(bad)
                    .unwrap_err()
                    .message
                    .contains("starts with a letter"),
                "{bad}"
            );
        }
        for taken in ["MEDIA", "cache", "Parity", "left", "gone"] {
            assert!(
                create(taken).unwrap_err().message.contains("already taken"),
                "{taken}"
            );
        }
        create("new").unwrap();
        assert_eq!(
            fs::metadata(at.join("user/new")).unwrap().mode() & 0o777,
            0o777
        );
        assert!(create("new").is_err());
    }
}
