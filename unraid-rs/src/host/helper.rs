//! The helper process: `runraid host-helper`, started as root by the plugin.
//!
//! It listens on one local socket and answers one user, the MCP server's. The
//! folder keeps everyone else out, and the kernel's word on who connected is
//! checked as well, before a byte of the request is read.

use std::{
    fs,
    io::ErrorKind,
    os::unix::fs::{FileTypeExt, MetadataExt, PermissionsExt},
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};

use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::{
    io::{AsyncRead, AsyncWrite},
    net::{UnixListener, UnixStream},
    signal::unix::{SignalKind, signal},
    sync::Semaphore,
    time::timeout,
};

use super::{
    app_backup, cleanup, config_files,
    disk_usage::{Scans, Start, View},
    maintenance, new_share,
    protocol::{
        ErrorCode, Hello, HostError, HostRequest, MAX_REQUEST_BYTES, PROTOCOL_VERSION, Reply,
        RequestEnvelope, read_message, write_message,
    },
    security_check, snapshots,
    storage::{Locations, ensure_this_box},
    switches,
    tasks::Tasks,
    upgrade_facts, user_scripts,
};

pub const SOCKET: &str = "/var/run/unraid-mcp/host-helper.sock";

const MAX_CONNECTIONS: usize = 8;
const READ_TIMEOUT: Duration = Duration::from_secs(5);
const WRITE_TIMEOUT: Duration = Duration::from_secs(10);
const MAX_LOGGED_CALLER: usize = 120;
const MAX_LOGGED_REQUEST: usize = 500;

/// Answers requests, whichever way they arrived.
#[derive(Debug)]
pub struct Helper {
    switches: PathBuf,
    locations: Locations,
    security: security_check::Sources,
    upgrade: upgrade_facts::Sources,
    maintenance: maintenance::Sources,
    backups: app_backup::Sources,
    cleanup: cleanup::Sources,
    user_scripts: user_scripts::Sources,
    tasks: Tasks,
    scans: Scans,
}

impl Default for Helper {
    fn default() -> Self {
        Self {
            switches: switches::SWITCHES_FILE.into(),
            locations: Locations::default(),
            security: security_check::Sources::default(),
            upgrade: upgrade_facts::Sources::default(),
            maintenance: maintenance::Sources::default(),
            backups: app_backup::Sources::default(),
            cleanup: cleanup::Sources::default(),
            user_scripts: user_scripts::Sources::default(),
            tasks: Tasks::default(),
            scans: Scans::default(),
        }
    }
}

/// The protocol version alone, so a request from a newer server gets an answer
/// that says so, and not a complaint about a field this helper doesn't know.
#[derive(Deserialize)]
struct VersionOnly {
    version: u32,
}

#[derive(Serialize)]
struct Shown<'a> {
    #[serde(flatten)]
    request: &'a HostRequest,
}

impl Helper {
    /// Answer one request from a peer that has already been let in.
    pub fn answer(&self, message: Value) -> Reply {
        match self.handle(message) {
            Ok(value) => Reply::Ok(value),
            Err(error) => Reply::Error(error),
        }
    }

    fn handle(&self, message: Value) -> Result<Value, HostError> {
        let version = VersionOnly::deserialize(&message)
            .map_err(|_| HostError::invalid("The request has no protocol version."))?
            .version;
        if version != PROTOCOL_VERSION {
            return Err(HostError::new(
                ErrorCode::Version,
                format!(
                    "The MCP server speaks version {version} and this helper speaks version \
                     {PROTOCOL_VERSION}. Update the Unraid MCP plugin, which brings both."
                ),
            ));
        }
        let envelope = RequestEnvelope::deserialize(message)
            .map_err(|error| HostError::invalid(format!("Malformed request: {error}")))?;

        let features = switches::load(&self.switches);
        let request = envelope.request;
        if let HostRequest::Hello {} = request {
            return serde_json::to_value(Hello {
                helper_version: env!("CARGO_PKG_VERSION").to_owned(),
                features,
            })
            .map_err(|error| HostError::new(ErrorCode::Internal, error.to_string()));
        }
        let allowed = match request {
            HostRequest::Hello {} => true,
            HostRequest::DiskUsageStart { .. }
            | HostRequest::DiskUsageResult { .. }
            | HostRequest::DiskUsageCancel { .. } => features.disk_usage,
            HostRequest::SecurityCheck {} => features.security_check,
            HostRequest::UpgradeFacts {} => features.upgrade_check,
            HostRequest::ConfigFiles {} => features.change_log,
            HostRequest::MoverStatus {}
            | HostRequest::MoverStart {}
            | HostRequest::MoverStop {} => features.mover,
            HostRequest::SmartReport { .. }
            | HostRequest::SmartTest { .. }
            | HostRequest::SmartTestStop { .. } => features.smart,
            HostRequest::AppBackups { .. }
            | HostRequest::AppBackup { .. }
            | HostRequest::AppBackupCheck { .. }
            | HostRequest::AppRestore { .. } => features.backups,
            HostRequest::TaskStatus {} | HostRequest::TaskCancel { .. } => {
                features.backups || features.cleanup
            }
            HostRequest::CleanupFind { .. }
            | HostRequest::CleanupSetAside { .. }
            | HostRequest::CleanupPutBack { .. }
            | HostRequest::CleanupDelete { .. } => features.cleanup,
            HostRequest::ScriptList { .. }
            | HostRequest::ScriptRun { .. }
            | HostRequest::ScriptLog { .. } => features.user_scripts,
            HostRequest::ShareCreate { .. } => features.create_shares,
            HostRequest::SnapshotList {}
            | HostRequest::SnapshotTake { .. }
            | HostRequest::SnapshotDelete { .. } => features.snapshots,
        };
        let caller: String = envelope.caller.chars().take(MAX_LOGGED_CALLER).collect();
        let shown = serde_json::to_string(&Shown { request: &request }).unwrap_or_default();
        let shown: String = shown.chars().take(MAX_LOGGED_REQUEST).collect();
        if !allowed {
            // The settings page restarts the helper, which ends a scan anyway.
            // This covers switches that were edited by hand.
            if !features.disk_usage {
                self.scans.stop_all();
            }
            tracing::warn!(?caller, request = %shown, "refused: switched off");
            return Err(HostError::new(
                ErrorCode::Disabled,
                "This is switched off on the Unraid box. Its owner can turn it on in \
                 Settings > Unraid MCP, under Host helper.",
            ));
        }
        if let Err(error) = ensure_this_box(&self.locations, &envelope.boxes) {
            tracing::warn!(?caller, request = %shown, "refused: {}", error.message);
            return Err(error);
        }
        tracing::info!(?caller, request = %shown, "request");
        self.run(request)
    }

    fn run(&self, request: HostRequest) -> Result<Value, HostError> {
        let (at, tools) = (&self.locations, &self.maintenance);
        match request {
            HostRequest::Hello {} => Ok(Value::Null),
            HostRequest::DiskUsageStart {
                shares,
                disks,
                wake_disks,
                max_minutes,
                dry_run,
            } => self.scans.start(
                &Start {
                    shares,
                    disks,
                    wake_disks,
                    max_minutes,
                    dry_run,
                },
                &self.locations,
            ),
            HostRequest::DiskUsageResult {
                id,
                share,
                depth,
                limit,
            } => self.scans.result(&View {
                id,
                share,
                depth,
                limit,
            }),
            HostRequest::DiskUsageCancel { id } => self.scans.cancel(id.as_deref()),
            HostRequest::SecurityCheck {} => security_check::run(&self.locations, &self.security),
            HostRequest::ConfigFiles {} => serde_json::to_value(config_files::read())
                .map_err(|error| HostError::new(ErrorCode::Internal, error.to_string())),
            HostRequest::MoverStatus {} => maintenance::mover_status(at, tools),
            HostRequest::MoverStart {} => maintenance::mover_start(at, tools),
            HostRequest::MoverStop {} => maintenance::mover_stop(at, tools),
            HostRequest::SmartReport { disk, wake_disk } => {
                maintenance::smart_report(at, tools, &disk, wake_disk)
            }
            HostRequest::SmartTest {
                disk,
                long,
                wake_disk,
            } => maintenance::smart_test(at, tools, &disk, long, wake_disk),
            HostRequest::SmartTestStop { disk } => maintenance::smart_test_stop(at, tools, &disk),
            HostRequest::SnapshotList {} => snapshots::list(at),
            HostRequest::SnapshotTake { disk, share } => snapshots::take(at, &disk, &share),
            HostRequest::SnapshotDelete {
                disk,
                share,
                snapshot,
            } => snapshots::delete(at, &disk, &share, &snapshot),
            HostRequest::AppBackups {} => app_backup::list(at, &self.backups),
            HostRequest::AppBackup {
                app,
                share,
                dry_run,
            } => app_backup::backup(at, &self.backups, &self.tasks, &app, &share, dry_run),
            HostRequest::AppBackupCheck { backup } => {
                app_backup::check(at, &self.backups, &self.tasks, &backup)
            }
            HostRequest::AppRestore { backup } => {
                app_backup::restore(at, &self.backups, &self.tasks, &backup)
            }
            HostRequest::TaskStatus {} => Ok(self.tasks.status()),
            HostRequest::TaskCancel { id } => self.tasks.cancel(id.as_deref()),
            HostRequest::CleanupFind {} => cleanup::start(at, &self.cleanup, &self.tasks),
            HostRequest::CleanupSetAside { folder } => cleanup::aside(at, &self.cleanup, &folder),
            HostRequest::CleanupPutBack { set_aside } => {
                cleanup::put_back(at, &self.cleanup, &set_aside)
            }
            HostRequest::CleanupDelete { set_aside } => {
                cleanup::delete(at, &self.cleanup, &self.tasks, &set_aside)
            }
            HostRequest::ScriptList {} => user_scripts::list(&self.user_scripts),
            HostRequest::ScriptRun { script_name } => {
                user_scripts::run(at, &self.user_scripts, &script_name)
            }
            HostRequest::ScriptLog { script_name } => {
                user_scripts::log(&self.user_scripts, &script_name)
            }
            HostRequest::ShareCreate { new_share } => new_share::create(at, &new_share),
            HostRequest::UpgradeFacts {} => {
                serde_json::to_value(upgrade_facts::read(&self.upgrade)?)
                    .map_err(|error| HostError::new(ErrorCode::Internal, error.to_string()))
            }
        }
    }
}

/// Carry one request and its reply over any byte stream.
///
/// The stream must already be trusted. For the local socket that is
/// [`is_server`]. Requests over SSH come in by that socket too, through the relay.
pub async fn serve_one(
    helper: Arc<Helper>,
    stream: &mut (impl AsyncRead + AsyncWrite + Unpin),
) -> std::io::Result<()> {
    let reply = match timeout(READ_TIMEOUT, read_message(stream, MAX_REQUEST_BYTES)).await {
        Err(_) => return Err(ErrorKind::TimedOut.into()),
        Ok(Ok(message)) => tokio::task::spawn_blocking(move || helper.answer(message))
            .await
            .unwrap_or_else(|_| {
                Reply::Error(HostError::new(
                    ErrorCode::Internal,
                    "The helper failed on that request. Its log says why.",
                ))
            }),
        Ok(Err(error)) => Reply::Error(HostError::invalid(format!("Unreadable request: {error}"))),
    };
    timeout(WRITE_TIMEOUT, write_message(stream, &reply))
        .await
        .map_err(|_| std::io::Error::from(ErrorKind::TimedOut))?
}

/// Whether the kernel says the MCP server's user is at the other end.
fn is_server(stream: &UnixStream, server_uid: u32) -> bool {
    match stream.peer_cred() {
        Ok(peer) if peer.uid() == server_uid => true,
        Ok(peer) => {
            tracing::warn!(uid = peer.uid(), pid = ?peer.pid(), "refused a connection from another user");
            false
        }
        Err(error) => {
            tracing::warn!(%error, "refused a connection from an unknown user");
            false
        }
    }
}

async fn accept_loop(listener: UnixListener, helper: Arc<Helper>, server_uid: u32) {
    let slots = Arc::new(Semaphore::new(MAX_CONNECTIONS));
    loop {
        let Ok(slot) = Arc::clone(&slots).acquire_owned().await else {
            return;
        };
        let mut stream = match listener.accept().await {
            Ok((stream, _)) => stream,
            Err(error) => {
                tracing::error!(%error, "couldn't accept a connection");
                tokio::time::sleep(Duration::from_millis(200)).await;
                continue;
            }
        };
        if !is_server(&stream, server_uid) {
            continue;
        }
        let helper = Arc::clone(&helper);
        tokio::spawn(async move {
            let _slot = slot;
            if let Err(error) = serve_one(helper, &mut stream).await {
                tracing::debug!(%error, "connection ended early");
            }
        });
    }
}

/// Create the socket in a folder that only root can change.
///
/// The folder belongs to the server's group and has the setgid bit, so the
/// socket gets that group without the helper needing the right to give files
/// away.
fn listen(socket: &Path) -> Result<UnixListener> {
    let folder = socket.parent().context("the socket has no folder")?;
    let metadata =
        fs::symlink_metadata(folder).with_context(|| format!("{} is missing", folder.display()))?;
    ensure!(
        metadata.is_dir()
            && metadata.uid() == rustix::process::geteuid().as_raw()
            && metadata.mode() & 0o027 == 0,
        "{} must be a folder that only root can write to and others can't open",
        folder.display()
    );
    match fs::symlink_metadata(socket) {
        Ok(old) if old.file_type().is_socket() => fs::remove_file(socket)?,
        Ok(_) => bail!("{} exists and isn't a socket", socket.display()),
        Err(error) if error.kind() == ErrorKind::NotFound => {}
        Err(error) => return Err(error.into()),
    }
    let listener =
        UnixListener::bind(socket).with_context(|| format!("can't bind {}", socket.display()))?;
    fs::set_permissions(socket, fs::Permissions::from_mode(0o660))?;
    Ok(listener)
}

/// Run until the plugin stops the service. `args` follow `host-helper`.
pub async fn run(args: &[String]) -> Result<()> {
    let server_uid = match args {
        [flag, uid] if flag == "--server-uid" => uid.parse::<u32>().ok(),
        _ => None,
    }
    .context("usage: runraid host-helper --server-uid UID")?;
    ensure!(
        rustix::process::geteuid().is_root(),
        "the host helper has to run as root; the Unraid plugin starts it"
    );
    ensure!(
        server_uid != 0,
        "the MCP server must run as a user of its own, not as root"
    );

    let mut terminate = signal(SignalKind::terminate())?;
    let mut interrupt = signal(SignalKind::interrupt())?;
    let socket = Path::new(SOCKET);
    let listener = listen(socket)?;
    let helper = Arc::new(Helper::default());
    tracing::info!(
        version = env!("CARGO_PKG_VERSION"),
        server_uid,
        features = ?switches::load(&helper.switches),
        "host helper listening on {SOCKET}"
    );
    app_backup::recover(&helper.backups, &helper.tasks);
    tokio::select! {
        () = accept_loop(listener, Arc::clone(&helper), server_uid) => {}
        _ = terminate.recv() => {}
        _ = interrupt.recv() => {}
    }
    helper.scans.stop_all();
    helper.tasks.stop_all();
    // The next start removes a socket that is left behind.
    let _ = fs::remove_file(socket);
    tracing::info!("host helper stopped");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn helper(dir: &Path, switches: &str) -> Arc<Helper> {
        let file = dir.join("host-helper.cfg");
        fs::write(&file, switches).unwrap();
        fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).unwrap();
        fs::create_dir(dir.join("state")).unwrap();
        set_guids(dir, "4242-AAAA", "4242-AAAA");
        Arc::new(Helper {
            switches: file,
            locations: Locations {
                mnt: dir.join("mnt"),
                state: dir.join("state"),
                mountinfo: dir.join("mountinfo"),
            },
            security: security_check::Sources::default(),
            upgrade: upgrade_facts::Sources::default(),
            maintenance: maintenance::Sources::default(),
            backups: app_backup::Sources::default(),
            cleanup: cleanup::Sources::default(),
            user_scripts: user_scripts::Sources::default(),
            tasks: Tasks::default(),
            scans: Scans::default(),
        })
    }

    fn set_guids(dir: &Path, flash: &str, registered: &str) {
        let vars = format!("flashGUID=\"{flash}\"\nregGUID=\"{registered}\"\n");
        fs::write(dir.join("state/var.ini"), vars).unwrap();
    }

    fn code(reply: Reply) -> ErrorCode {
        match reply {
            Reply::Error(error) => error.code,
            Reply::Ok(value) => panic!("accepted: {value}"),
        }
    }

    fn request(request: Value) -> Value {
        json!({
            "version": PROTOCOL_VERSION,
            "caller": "test",
            "boxes": ["4242-AAAA"],
            "request": request,
        })
    }

    #[test]
    fn a_switch_applies_to_the_next_request() {
        let dir = tempfile::tempdir().unwrap();
        let helper = helper(dir.path(), "HELPER=\"enabled\"\nDISK_USAGE=\"disabled\"\n");
        for op in ["disk_usage_start", "disk_usage_result", "disk_usage_cancel"] {
            let reply = helper.answer(request(json!({"op": op})));
            assert_eq!(code(reply), ErrorCode::Disabled, "{op}");
        }
        fs::write(
            &helper.switches,
            "HELPER=\"enabled\"\nDISK_USAGE=\"enabled\"\n",
        )
        .unwrap();
        // Let in now, and stopped by there being no scan to show.
        let reply = helper.answer(request(json!({"op": "disk_usage_result"})));
        assert_eq!(code(reply), ErrorCode::NotFound);
        fs::remove_file(&helper.switches).unwrap();
        let reply = helper.answer(request(json!({"op": "disk_usage_result"})));
        assert_eq!(code(reply), ErrorCode::Disabled);
    }

    #[test]
    fn a_request_for_another_box_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let helper = helper(dir.path(), "HELPER=\"enabled\"\nDISK_USAGE=\"enabled\"\n");
        let ask = |op: &str, boxes: Value| {
            let mut request = request(json!({ "op": op }));
            request["boxes"] = boxes;
            code(helper.answer(request))
        };
        for op in ["disk_usage_start", "disk_usage_result", "disk_usage_cancel"] {
            for boxes in [json!([]), json!([""]), json!(["4242-BBBB", "4242-AAA"])] {
                assert_eq!(ask(op, boxes.clone()), ErrorCode::OtherBox, "{op} {boxes}");
            }
        }
        // Let in, and stopped by there being no scan to show.
        let result = "disk_usage_result";
        assert_eq!(ask(result, json!(["x", "4242-aaaa"])), ErrorCode::NotFound);
        set_guids(dir.path(), "", "4242-CCCC");
        assert_eq!(ask(result, json!(["4242-CCCC"])), ErrorCode::NotFound);
        // A box that doesn't know its own GUID matches nothing, not everything.
        set_guids(dir.path(), "", "");
        assert_eq!(ask(result, json!([""])), ErrorCode::OtherBox);
        fs::remove_file(dir.path().join("state/var.ini")).unwrap();
        assert_eq!(ask(result, json!(["4242-AAAA"])), ErrorCode::Unavailable);
    }

    #[test]
    fn malformed_and_other_version_requests_are_refused() {
        let dir = tempfile::tempdir().unwrap();
        let helper = helper(dir.path(), "HELPER=\"enabled\"\nDISK_USAGE=\"enabled\"\n");
        for bad in [
            json!(null),
            json!([]),
            json!({"caller": "x", "boxes": [], "request": {"op": "hello"}}),
            json!({"version": 1, "boxes": [], "request": {"op": "hello"}}),
            json!({"version": 1, "caller": "x", "request": {"op": "hello"}}),
            json!({"version": 1, "caller": "x", "boxes": [], "request": {"op": "exec"}}),
            json!({"version": 1, "caller": "x", "boxes": [], "request": {"op": "hello"}, "sudo": true}),
        ] {
            assert_eq!(
                code(helper.answer(bad.clone())),
                ErrorCode::InvalidRequest,
                "{bad}"
            );
        }
        let newer =
            json!({"version": 2, "caller": "x", "boxes": [], "request": {"op": "new"}, "field": 1});
        assert_eq!(code(helper.answer(newer)), ErrorCode::Version);
    }

    #[tokio::test]
    async fn only_the_server_user_gets_an_answer() {
        let dir = tempfile::tempdir().unwrap();
        fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o700)).unwrap();
        let helper = helper(dir.path(), "HELPER=\"enabled\"\n");
        let me = rustix::process::geteuid().as_raw();
        for (server_uid, answered) in [(me, true), (me + 1, false)] {
            let socket = dir.path().join(format!("{server_uid}.sock"));
            let listener = listen(&socket).unwrap();
            let task = tokio::spawn(accept_loop(listener, Arc::clone(&helper), server_uid));
            let mut stream = UnixStream::connect(&socket).await.unwrap();
            let _ = write_message(&mut stream, &request(json!({"op": "hello"}))).await;
            let reply = read_message::<Reply>(&mut stream, 4096).await;
            assert_eq!(reply.is_ok(), answered, "{reply:?}");
            task.abort();
        }
    }

    #[tokio::test]
    async fn the_socket_needs_a_private_folder_and_replaces_only_a_socket() {
        let dir = tempfile::tempdir().unwrap();
        let socket = dir.path().join("host-helper.sock");
        for open in [0o777, 0o755, 0o770] {
            fs::set_permissions(dir.path(), fs::Permissions::from_mode(open)).unwrap();
            assert!(listen(&socket).is_err(), "{open:o}");
        }
        fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o750)).unwrap();
        drop(listen(&socket).unwrap());
        assert_eq!(fs::metadata(&socket).unwrap().mode() & 0o777, 0o660);
        drop(listen(&socket).unwrap());
        fs::remove_file(&socket).unwrap();
        fs::write(&socket, "mine").unwrap();
        assert!(listen(&socket).is_err());
        assert_eq!(fs::read(&socket).unwrap(), b"mine");
    }
}
