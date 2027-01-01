//! The owner's switches, set on the plugin's settings page.
//!
//! They live in a root-only file on the flash drive, apart from the MCP server's
//! own settings, because the server must not be able to change them. The helper
//! reads the file for every request, so a switch applies to the next one. The
//! settings page also restarts the helper, which ends a scan that is running.

use std::{fs, os::unix::fs::MetadataExt, path::Path};

use super::protocol::Features;

pub(super) const SWITCHES_FILE: &str = "/boot/config/plugins/unraid-mcp/host-helper.cfg";

/// Read the switches. A missing, unsafe or unreadable file means everything is
/// off, and so does a value other than exactly `enabled`.
pub(super) fn load(path: &Path) -> Features {
    match read_trusted(path) {
        Ok(text) => parse(&text),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Features::default(),
        Err(error) => {
            tracing::warn!(path = %path.display(), %error, "switches unreadable, so every feature is off");
            Features::default()
        }
    }
}

fn read_trusted(path: &Path) -> std::io::Result<String> {
    let metadata = fs::symlink_metadata(path)?;
    let trusted = metadata.is_file()
        && metadata.uid() == rustix::process::geteuid().as_raw()
        && metadata.mode() & 0o022 == 0;
    if !trusted {
        return Err(std::io::Error::other(
            "it must be a regular file that only root can write",
        ));
    }
    fs::read_to_string(path)
}

fn parse(text: &str) -> Features {
    let is_on = |wanted: &str| {
        // The last assignment wins, as it does for the scripts that source it.
        text.lines()
            .filter_map(|line| line.trim().split_once('='))
            .rfind(|(key, _)| *key == wanted)
            .is_some_and(|(_, value)| value.trim_matches('"') == "enabled")
    };
    let helper = is_on("HELPER");
    Features {
        disk_usage: helper && is_on("DISK_USAGE"),
        security_check: helper && is_on("SECURITY_CHECK"),
        upgrade_check: helper && is_on("UPGRADE_CHECK"),
        change_log: helper && is_on("CHANGE_LOG"),
        mover: helper && is_on("MOVER"),
        smart: helper && is_on("SMART"),
        snapshots: helper && is_on("SNAPSHOTS"),
        create_shares: helper && is_on("CREATE_SHARES"),
        user_scripts: helper && is_on("USER_SCRIPTS"),
        cleanup: helper && is_on("CLEANUP"),
        backups: helper && is_on("BACKUPS"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::{PermissionsExt, symlink};

    #[test]
    fn everything_is_off_unless_both_switches_say_enabled() {
        assert!(parse("HELPER=\"enabled\"\nDISK_USAGE=\"enabled\"\r\n").disk_usage);
        for off in [
            "",
            "HELPER=\"enabled\"",
            "DISK_USAGE=\"enabled\"",
            "HELPER=\"disabled\"\nDISK_USAGE=\"enabled\"",
            "HELPER=\"enabled\"\nDISK_USAGE=\"true\"",
            "HELPER=\"enabled\"\n#DISK_USAGE=\"enabled\"",
            "HELPER=\"enabled\"\nDISK_USAGE=\"enabled\"\nDISK_USAGE=\"disabled\"",
        ] {
            assert_eq!(parse(off), Features::default(), "{off:?}");
        }
    }

    #[test]
    fn a_missing_or_unsafe_file_switches_everything_off() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("host-helper.cfg");
        assert_eq!(load(&file), Features::default());

        fs::write(&file, "HELPER=\"enabled\"\nDISK_USAGE=\"enabled\"\n").unwrap();
        fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).unwrap();
        assert!(load(&file).disk_usage);

        let link = dir.path().join("link.cfg");
        symlink(&file, &link).unwrap();
        assert_eq!(load(&link), Features::default());

        fs::set_permissions(&file, fs::Permissions::from_mode(0o666)).unwrap();
        assert_eq!(load(&file), Features::default());
    }
}
