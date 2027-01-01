//! Settings that only exist as files on the boot drive, for the change log.
//!
//! Shares, pools and a few of Unraid's own files are read setting by setting, with
//! anything that could be a secret left out. Of other files, which can hold
//! anything, only the size and the time of the last edit are given.

use std::{fs, os::unix::fs::MetadataExt, path::Path};

use crate::{health::clean, history::changes::Settings};

const BOOT: &str = "/boot/config";
const MAX_FILE: u64 = 64 * 1024;
const MAX_FILES: usize = 500;
/// Folder under the boot drive's `config`, ending of the name, and whether its
/// settings are read.
const FILES: &[(&str, &str, bool)] = &[
    ("", "ident.cfg", true),
    ("", "disk.cfg", true),
    ("", "share.cfg", true),
    ("", "docker.cfg", true),
    ("", "domain.cfg", true),
    ("", "network.cfg", true),
    ("shares", ".cfg", true),
    ("pools", ".cfg", true),
    ("", "go", false),
    ("", "smb-extra.conf", false),
    ("", "passwd", false),
    ("", "shadow", false),
    ("modprobe.d", ".conf", false),
    ("plugins/dockerMan/templates-user", ".xml", false),
];
const SECRET: &[&str] = &["pass", "key", "secret", "token", "hash", "luks", "user"];

pub(super) fn read() -> Settings {
    read_from(Path::new(BOOT))
}

fn read_from(boot: &Path) -> Settings {
    let mut out = Settings::new();
    for (folder, ending, settings) in FILES {
        let mut names: Vec<String> = if folder.is_empty() {
            vec![(*ending).to_owned()]
        } else {
            fs::read_dir(boot.join(folder))
                .into_iter()
                .flatten()
                .flatten()
                .filter_map(|entry| entry.file_name().into_string().ok())
                .filter(|name| name.ends_with(ending) && !name.starts_with('.'))
                .collect()
        };
        names.sort();
        for name in names.into_iter().take(MAX_FILES) {
            let path = boot.join(folder).join(&name);
            let Ok(metadata) = fs::symlink_metadata(&path) else {
                continue;
            };
            if !metadata.is_file() {
                continue;
            }
            let item = clean(&Path::new(folder).join(&name).to_string_lossy());
            let text = (*settings && metadata.len() <= MAX_FILE)
                .then(|| fs::read_to_string(&path).ok())
                .flatten();
            let found = match text {
                Some(text) => text.lines().filter_map(setting).collect(),
                None => [
                    ("bytes".to_owned(), metadata.len().to_string()),
                    ("edited".to_owned(), edited(metadata.mtime())),
                ]
                .into(),
            };
            out.insert(item, found);
        }
    }
    out
}

fn edited(at: i64) -> String {
    chrono::DateTime::from_timestamp(at, 0)
        .unwrap_or_default()
        .to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}

/// `NAME="value"`, unless the name hints at a secret.
fn setting(line: &str) -> Option<(String, String)> {
    let (name, value) = line.trim().split_once('=')?;
    let lower = name.to_lowercase();
    let plain = !name.starts_with('#') && !SECRET.iter().any(|word| lower.contains(word));
    plain.then(|| (clean(name), clean(value.trim().trim_matches('"'))))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secrets_and_free_text_stay_on_the_box() {
        let dir = tempfile::tempdir().unwrap();
        let templates = dir.path().join("plugins/dockerMan/templates-user");
        fs::create_dir_all(&templates).unwrap();
        fs::create_dir(dir.path().join("shares")).unwrap();
        for (file, text) in [
            (
                "domain.cfg",
                "SERVICE=\"enable\"\r\nVNC_PASSWORD=\"hunter2\"\n# A=\"b\"\n",
            ),
            ("go", "export X=hunter2"),
            ("shadow", "root:hunter2"),
            (
                "shares/media.cfg",
                "shareExport=\"e\"\nshareReadList=\"bob\"\n",
            ),
            (
                "plugins/dockerMan/templates-user/my-plex.xml",
                "<Config>hunter2</Config>",
            ),
            ("super.dat", "hunter2"),
        ] {
            fs::write(dir.path().join(file), text).unwrap();
        }
        std::os::unix::fs::symlink(dir.path().join("super.dat"), dir.path().join("docker.cfg"))
            .unwrap();
        let found = read_from(dir.path());
        assert!(!format!("{found:?}").contains("hunter2"), "{found:?}");
        assert_eq!(
            found["domain.cfg"],
            [("SERVICE".into(), "enable".into())].into()
        );
        assert_eq!(found["shares/media.cfg"]["shareExport"], "e");
        assert!(found["plugins/dockerMan/templates-user/my-plex.xml"].contains_key("edited"));
        assert!(!found.contains_key("docker.cfg") && !found.contains_key("super.dat"));
    }
}
