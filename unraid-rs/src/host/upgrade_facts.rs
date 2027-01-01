//! What the upgrade check needs from the box: each plugin's own version limits,
//! and the changes on the boot drive that an upgrade can trip over. Contents of
//! files never leave here, because start-up files can hold passwords.

use std::{
    fs,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

use super::{program, protocol::HostError};
use crate::upgrade::{BoxFacts, PluginFacts};

const PLUGIN: &str = "/usr/local/sbin/plugin";
/// The server waits 20 seconds for a reply, and this is the slow part of it.
const ALL_PLUGINS: Duration = Duration::from_secs(14);
const ONE_CALL: Duration = Duration::from_secs(4);
const AT_ONCE: usize = 4;
const MAX_PLUGINS: usize = 200;

#[derive(Debug, Clone)]
pub(super) struct Sources {
    pub boot: PathBuf,
    /// Unraid's plugin command. Only tests use another one.
    pub plugin: &'static str,
}

impl Default for Sources {
    fn default() -> Self {
        Self {
            boot: "/boot".into(),
            plugin: PLUGIN,
        }
    }
}

pub(super) fn read(sources: &Sources) -> Result<BoxFacts, HostError> {
    let config = sources.boot.join("config");
    let files = names_in(&config.join("plugins"), ".plg");
    let until = Instant::now() + ALL_PLUGINS;
    let share = files.len().div_ceil(AT_ONCE).max(1);
    let mut facts = BoxFacts {
        flash_free_bytes: rustix::fs::statvfs(&sources.boot)
            .ok()
            .map(|stat| stat.f_bavail.saturating_mul(stat.f_frsize)),
        startup_commands_added: fs::read_to_string(config.join("go"))
            .ok()
            .map(|go| commands_added(&go)),
        driver_files: names_in(&config.join("modprobe.d"), ".conf"),
        ..BoxFacts::default()
    };
    let answers: Vec<_> = std::thread::scope(|scope| {
        let workers: Vec<_> = files
            .chunks(share)
            .map(|files| {
                let config = &config;
                scope.spawn(move || {
                    files
                        .iter()
                        .map(|file| {
                            let path = config.join("plugins").join(file);
                            (file, describe(sources.plugin, &path, until))
                        })
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        workers
            .into_iter()
            .flat_map(|worker| worker.join().unwrap_or_default())
            .collect()
    });
    for (file, answer) in answers {
        let name = file.trim_end_matches(".plg").to_owned();
        match answer {
            Some((version, max)) => facts.plugins.push(PluginFacts {
                name,
                version: Some(version),
                max,
            }),
            None => facts.plugins_unread.push(name),
        }
    }
    Ok(facts)
}

/// Regular files in `folder` that end in `suffix`, by name.
fn names_in(folder: &Path, suffix: &str) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_file()))
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| name.ends_with(suffix) && !name.starts_with('.'))
        .collect();
    names.sort();
    names.truncate(MAX_PLUGINS);
    names
}

/// A plugin's version, and the newest Unraid it allows. Every plugin has a
/// version, so none means that its file couldn't be read.
fn describe(plugin: &'static str, file: &Path, until: Instant) -> Option<(String, Option<String>)> {
    let file = file.to_str()?;
    let ask = |attribute: &str| {
        let left = until.checked_duration_since(Instant::now())?;
        let output = program::run(plugin, &[attribute, file], left.min(ONE_CALL)).ok()?;
        Some(output.success.then(|| output.text.trim().to_owned()))
    };
    let version = ask("version")??;
    // Unraid's plugin manager reads the limit from either.
    let max = match ask("max")? {
        Some(max) if !max.is_empty() => Some(max),
        _ => ask("Unraid")?.filter(|max| !max.is_empty()),
    };
    Some((version, max))
}

fn commands_added(go: &str) -> usize {
    go.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .filter(|line| !line.starts_with("/usr/local/sbin/emhttp"))
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_limits_and_says_which_plugins_it_could_not_read() {
        let dir = tempfile::tempdir().unwrap();
        let config = dir.path().join("config");
        fs::create_dir_all(config.join("plugins/nut.plg.d")).unwrap();
        fs::create_dir(config.join("modprobe.d")).unwrap();
        for file in [
            "plugins/nut.plg",
            "plugins/gpu stat.plg",
            "plugins/notes.txt",
        ] {
            fs::write(config.join(file), "").unwrap();
        }
        fs::write(config.join("modprobe.d/i915.conf"), "options secret").unwrap();
        fs::write(
            config.join("go"),
            "#!/bin/bash\n# Start\n/usr/local/sbin/emhttp &\n\necho password=hunter2\n",
        )
        .unwrap();
        let read_with = |plugin| {
            read(&Sources {
                boot: dir.path().to_owned(),
                plugin,
            })
            .unwrap()
        };
        // echo answers every attribute with what it was asked.
        let facts = read_with("/bin/echo");
        assert_eq!(facts.plugins.len(), 2, "{facts:?}");
        let nut = facts.plugins.iter().find(|p| p.name == "nut").unwrap();
        assert!(nut.version.as_ref().unwrap().starts_with("version /"));
        assert!(nut.max.as_ref().unwrap().starts_with("max /"));
        assert_eq!(facts.startup_commands_added, Some(1));
        assert_eq!(facts.driver_files, ["i915.conf"]);
        assert!(facts.flash_free_bytes.is_some());
        assert!(!format!("{facts:?}").contains("hunter2"));

        let facts = read_with("/bin/false");
        assert!(facts.plugins.is_empty());
        assert_eq!(facts.plugins_unread, ["gpu stat", "nut"]);
    }
}
