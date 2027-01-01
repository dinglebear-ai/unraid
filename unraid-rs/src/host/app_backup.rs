//! Backups of one app: its data folders and its template.
//!
//! The app is stopped meanwhile and started again whatever happens. Backups
//! hold passwords, so only root can open them. Nothing here deletes a backup.

use std::{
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
    folders::{self, Place, existing_private, path_of, private},
    program::run_long,
    protocol::{ErrorCode, HostError},
    storage::{Locations, Storage, known_version},
    tasks::{Space, Task, Tasks},
};

/// In the share that the backups go to.
pub(super) const FOLDER: &str = "runraid-backups";
/// In the appdata folder, for unpacking. It is emptied before and after use.
const WORK: &str = ".runraid-work";
/// Starts the name of a backup that isn't complete.
const PART: &str = ".part-";
const MANIFEST: &str = "backup.json";
const TEMPLATE: &str = "template.xml";
const MAX_LISTED: usize = 200;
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
}

impl Default for Sources {
    fn default() -> Self {
        Self {
            docker: "/var/run/docker.sock".into(),
            docker_config: "/boot/config/docker.cfg".into(),
            templates: "/boot/config/plugins/dockerMan/templates-user".into(),
            plugin_config: "/boot/config/plugins/appdata.backup/config.json".into(),
            stopped: "/var/run/unraid-mcp/stopped-app".into(),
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
    shared_with: Vec<String>,
    /// Every app, for who else can open the backups.
    others: Vec<App>,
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
        let (mut folders, mut left_out) = (Vec::<Place>::new(), Vec::new());
        for mount in &app.mounts {
            let place = Place::parse(&locations.mnt, Path::new(&mount.source)).filter(|place| {
                mount.r#type == "bind"
                    && mount.writable
                    && place.share == appdata.share
                    && place.rest != appdata.rest
                    && place.rest.starts_with(&appdata.rest)
            });
            match place {
                Some(place) => folders.push(place),
                None if mount.r#type == "volume" => {
                    left_out.push(format!("volume {} ({})", mount.name, mount.destination));
                }
                None => left_out.push(format!("{} ({})", mount.source, mount.destination)),
            }
        }
        // A folder inside another one is in its archive already.
        let all = folders.clone();
        folders.retain(|one| {
            !all.iter().any(|other| {
                other.root == one.root
                    && other.rest != one.rest
                    && one.rest.starts_with(&other.rest)
            })
        });
        folders.sort_by(|a, b| (&a.root, &a.rest).cmp(&(&b.root, &b.rest)));
        folders.dedup();
        let shared_with = apps
            .iter()
            .filter(|other| other.running)
            .filter(|other| {
                other
                    .mounts
                    .iter()
                    .filter_map(|mount| Place::parse(&locations.mnt, Path::new(&mount.source)))
                    .any(|place| folders.iter().any(|folder| folder.overlaps(&place)))
            })
            .map(|other| other.name.clone())
            .collect();
        let template = sources.templates.join(format!("my-{}.xml", app.name));
        Ok(Self {
            template: (is_plain(&app.name) && template.is_file()).then_some(template),
            app,
            folders,
            left_out,
            shared_with,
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
        let reaches = |app: &&App| {
            app.mounts.iter().any(|mount| {
                let source = Path::new(&mount.source);
                match Place::parse(mnt, source) {
                    Some(place) => place.overlaps(&folder),
                    None => {
                        source.is_absolute()
                            && (mnt.starts_with(source) || source.parent() == Some(mnt))
                    }
                }
            })
        };
        let all = std::iter::once(&self.app).chain(&self.others);
        all.filter(reaches).map(|app| app.name.as_str()).collect()
    }

    fn ensure_alone(&self) -> Result<(), HostError> {
        if self.shared_with.is_empty() {
            return Ok(());
        }
        Err(fail(format!(
            "These running apps use the same folders, so stop them first: {}.",
            self.shared_with.join(", ")
        )))
    }

    fn describe(&self, mnt: &Path) -> Value {
        json!({
            "app": self.app.name,
            "stops_the_app": self.app.running,
            "folders": self.folders.iter().map(|place| place.path(mnt)).collect::<Vec<_>>(),
            "template": self.template.is_some(),
            "not_part_of_it": self.left_out,
            "running_apps_that_use_the_same_folders": self.shared_with,
        })
    }
}

/// Keep the app stopped during `work`, and start it again whatever comes of it.
/// Says whether it was running.
fn while_stopped(
    locations: &Locations,
    sources: &Sources,
    plan: &Plan,
    task: &Task,
    alone: bool,
    work: impl FnOnce() -> Result<(), HostError>,
) -> Result<bool, HostError> {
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
    if !app.running {
        return work().map(|()| false);
    }
    let docker = Docker::new(&sources.docker)?;
    // If this process dies, the next one starts the app from this note.
    write_private(&sources.stopped, app.id.as_bytes())
        .map_err(io("Couldn't note which app gets stopped"))?;
    task.step(format!("stopping {}", app.name));
    let result = docker.set_running(&app.id, false).and_then(|()| {
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(work))
            .unwrap_or_else(|_| Err(fail("It crashed. The helper's log says why.")))
    });
    task.step(format!("starting {}", app.name));
    let started = docker
        .set_running(&app.id, true)
        .or_else(|_| docker.set_running(&app.id, true));
    if started.is_ok() {
        let _ = fs::remove_file(&sources.stopped);
    }
    match (result, started) {
        (result, Ok(())) => result.map(|()| true),
        (Ok(_), Err(error)) => Err(fail(format!(
            "The work is done, but {} IS STILL STOPPED. {}",
            app.name, error.message
        ))),
        (Err(first), Err(second)) => Err(fail(format!(
            "{} Also, {} IS STILL STOPPED. {}",
            first.message, app.name, second.message
        ))),
    }
}

/// Start an app that an earlier helper stopped and never started again.
pub(super) fn recover(sources: &Sources, tasks: &Tasks) {
    let Ok(id) = fs::read_to_string(&sources.stopped) else {
        return;
    };
    let sources = sources.clone();
    let what = "start an app that was left stopped".to_owned();
    let begun = tasks.start(what, move |task| {
        let start = || {
            let docker = Docker::new(&sources.docker)?;
            // It may still be stopping, and a start means nothing until it has.
            docker.set_running(&id, false)?;
            docker.set_running(&id, true)
        };
        let mut started = start();
        for _ in 1..TRIES {
            if started.is_ok() {
                break;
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
    let mut described = plan.describe(&locations.mnt);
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
    let space = Space::for_writing(locations, storage, &root)?;
    let go_on = || task.check(&space);
    sweep(&root, PART)?;
    let now = chrono::Utc::now();
    let name = format!("{}-{}", plan.app.name, now.format("%Y%m%d-%H%M%S"));
    let part = format!("{PART}{name}");
    let folder = private(&root, &part)?;
    let result = (|| {
        // Opened before the app stops, so a folder that is missing costs no time.
        let opened = plan
            .folders
            .iter()
            .map(|place| place.open(locations, storage))
            .collect::<Result<Vec<_>, _>>()?;
        while_stopped(locations, sources, plan, task, false, || {
            for (number, source) in opened.iter().enumerate() {
                task.step(format!("packing folder {} of {}", number + 1, opened.len()));
                let file = new_file(&path_of(&folder).join(format!("{number}.tar.zst")))
                    .map_err(io("Couldn't make the archive"))?;
                let args = ["-c", "--zstd", "--numeric-owner", "-f", "-", "."];
                run_long("tar", &args, source, None, Some(file), &go_on)?;
            }
            Ok(())
        })?;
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
            .map_err(|error| fail(format!("Couldn't name the backup: {error}")))
    })();
    if result.is_err() {
        let _ = sweep(&root, PART);
    }
    result?;
    Ok(json!({
        "backup": format!("{}/{name}", target.share),
        "bytes": size_of(&folder),
        "not_part_of_it": plan.left_out,
        "note": "Not tested yet: app_backup_check does that. Other users can't open it, but an app that \
                 runs as root and was given this share can. Backups are kept until the owner deletes them.",
    }))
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

fn ours(locations: &Locations, storage: &Storage, notes: &mut Vec<String>) -> Vec<Found> {
    let mut all = Vec::new();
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
                Some((folder, manifest)) => all.push(Found {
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
    all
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
) -> Vec<Found> {
    #[derive(Deserialize)]
    struct Settings {
        #[serde(default)]
        destination: String,
    }
    let text = match fs::read(&sources.plugin_config) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => return Vec::new(),
        Err(error) => {
            notes.push(format!("The Appdata Backup plugin's settings: {error}"));
            return Vec::new();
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
            return Vec::new();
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
    let mut all = Vec::new();
    for set in names(&root).into_iter().filter(is_set) {
        let open = || below(&root, &set);
        let Ok(folder) = open() else { continue };
        for file in names(&folder) {
            let Some((app, _)) = packing(&file) else {
                continue;
            };
            let (Ok(folder), Ok(found)) =
                (open(), fs::symlink_metadata(path_of(&folder).join(&file)))
            else {
                continue;
            };
            if found.is_file() {
                all.push(Found {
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
    all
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
) -> Result<Vec<Found>, HostError> {
    let storage = Storage::read(locations)?;
    let mut all = ours(locations, &storage, notes);
    all.extend(plugins(locations, sources, &storage, notes));
    Ok(all)
}

pub(super) fn list(locations: &Locations, sources: &Sources) -> Result<Value, HostError> {
    let mut notes = Vec::new();
    let mut found = all(locations, sources, &mut notes)?;
    // Both kinds end in their time, so this puts the newest of each app first.
    found.sort_by(|a, b| a.app.cmp(&b.app).then_with(|| b.id.cmp(&a.id)));
    let left_out = found.len().saturating_sub(MAX_LISTED);
    let shown: Vec<Value> = found
        .iter()
        .take(MAX_LISTED)
        .map(|found| {
            json!({
                "backup": found.id,
                "app": found.app,
                "bytes": found.bytes,
                "created": found.manifest.as_ref().map(|manifest| &manifest.created),
                "made_by": if found.manifest.is_some() { "this server" } else { "Appdata Backup plugin" },
                "can_be_restored_here": found.manifest.is_some(),
            })
        })
        .collect();
    Ok(json!({
        "backups": shown,
        "backups_left_out": left_out,
        "couldnt_read": notes,
        "note": "Being listed doesn't mean a backup is good. app_backup_check tests one. Times in the \
                 Appdata Backup plugin's names are this box's local time.",
    }))
}

fn pick(locations: &Locations, sources: &Sources, id: &str) -> Result<Found, HostError> {
    all(locations, sources, &mut Vec::new())?
        .into_iter()
        .find(|found| found.id == id)
        .ok_or_else(|| {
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
    let locations = locations.clone();
    tasks.start(format!("check backup {id}"), move |task| {
        let work = private(&appdata.open(&locations, &storage)?, WORK)?;
        let space = Space::for_writing(&locations, &storage, &work)?;
        sweep(&work, "")?;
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
            match test_sqlite(&path) {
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
fn test_sqlite(path: &Path) -> Result<Option<String>, String> {
    let flags = OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    let test = || -> rusqlite::Result<String> {
        let database = Connection::open_with_flags(path, flags)?;
        // The file comes from an app, so nothing written in it gets to run.
        database.pragma_update(None, "trusted_schema", false)?;
        database.query_row("PRAGMA integrity_check(1)", [], |row| row.get(0))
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
    let appdata = folders::appdata(&locations.mnt, &sources.docker_config)?;
    let stamp = chrono::Utc::now().format("%Y%m%d-%H%M%S");
    let mut swaps = Vec::new();
    let result = (|| {
        let mut works = Vec::new();
        for place in &plan.folders {
            // Next to the app's folder, because only a rename there is instant.
            let top = Place {
                root: place.root.clone(),
                ..appdata.clone()
            };
            works.push(private(&top.open(locations, storage)?, WORK)?);
        }
        // All before the first is filled: a pool and the user share can lead to the
        // same one.
        for work in &works {
            sweep(work, "")?;
        }
        let folders = plan.folders.iter().zip(&manifest.folders).zip(works);
        for (number, ((place, archive), work)) in folders.enumerate() {
            let (parent, name) = place
                .parent()
                .ok_or_else(|| fail("It has no folder above it."))?;
            let swap = Swap {
                work,
                number: number.to_string(),
                parent: parent.open(locations, storage)?,
                old: format!("{name}.before-restore-{stamp}"),
                name,
            };
            task.step(format!(
                "unpacking {} of {}",
                number + 1,
                manifest.folders.len()
            ));
            let space = Space::for_writing(locations, storage, &swap.work)?;
            let go_on = || task.check(&space);
            if sha256(&found.folder, &archive.file, &go_on)? != archive.sha256 {
                return Err(fail(format!(
                    "{} has changed since it was written, so nothing was replaced.",
                    archive.file
                )));
            }
            let into = private(&swap.work, &swap.number)?;
            swaps.push(swap);
            unpack(
                &found.folder,
                &archive.file,
                &into,
                &["--same-owner", "--same-permissions"],
                &go_on,
            )?;
        }
        while_stopped(locations, sources, plan, task, true, || {
            task.step("swapping the folders");
            let mut done = Vec::new();
            for swap in &swaps {
                if let Err(error) = swap.forward() {
                    let undone = done.iter().rev().all(|swap: &&Swap| swap.back().is_ok());
                    return Err(fail(format!(
                        "Couldn't swap {}: {error}. {}",
                        swap.name,
                        if undone {
                            "The app has its old data."
                        } else {
                            "Some folders are still the restored ones, and the old ones are beside them."
                        }
                    )));
                }
                done.push(swap);
            }
            Ok(())
        })
    })();
    for swap in &swaps {
        let _ = sweep(&swap.work, "");
    }
    let was_running = result?;
    Ok(json!({
        "restored": found.id,
        "app": manifest.app,
        "app_running": was_running,
        "old_folders_kept": swaps.iter().map(|swap| &swap.old).collect::<Vec<_>>(),
        "note": "The app's data is from the backup. Its settings in Unraid weren't changed. The old \
                 folders take up space until the owner deletes them.",
    }))
}

impl Swap {
    fn forward(&self) -> rustix::io::Result<()> {
        use rustix::fs::{RenameFlags, renameat, renameat_with};
        let keep = RenameFlags::NOREPLACE;
        // Unraid's own file system under /mnt/user may not know that flag. The
        // name has the time in it, so it is free anyway.
        match renameat_with(&self.parent, &self.name, &self.parent, &self.old, keep) {
            Err(rustix::io::Errno::INVAL | rustix::io::Errno::NOSYS) => {
                renameat(&self.parent, &self.name, &self.parent, &self.old)?;
            }
            other => other?,
        }
        renameat(&self.work, &self.number, &self.parent, &self.name).inspect_err(|_| {
            let _ = renameat(&self.parent, &self.old, &self.parent, &self.name);
        })
    }

    fn back(&self) -> rustix::io::Result<()> {
        use rustix::fs::renameat;
        renameat(&self.parent, &self.name, &self.work, &self.number)?;
        renameat(&self.parent, &self.old, &self.parent, &self.name)
    }
}
