//! The messages between the MCP server and the host helper.
//!
//! One request and one reply per connection, each a single line of JSON. Both
//! sides refuse fields they don't know, so a typo or a smuggled argument is an
//! error and never silently ignored.

use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

/// Raised when an existing request or reply changes meaning. The packaged helper
/// and a self-updated server can be different releases, so each side checks it.
pub const PROTOCOL_VERSION: u32 = 1;

/// A request is a handful of names. Anything larger is a mistake or an attack.
pub const MAX_REQUEST_BYTES: usize = 16 * 1024;
/// Replies are bounded by the helper well below this.
pub const MAX_REPLY_BYTES: usize = 256 * 1024;

/// A request plus the facts the helper logs about it.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RequestEnvelope {
    pub version: u32,
    /// Who asked, as the MCP server authenticated them. For the log only: the
    /// helper can't check it and grants nothing because of it.
    pub caller: String,
    /// The box this is for, by the GUIDs its Unraid API reports. The helper does
    /// nothing for another box. A greeting leaves it empty.
    pub boxes: Vec<String>,
    pub request: HostRequest,
}

/// Everything the helper can be asked to do.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub enum HostRequest {
    /// Which features are switched on.
    Hello {},
    /// Start a disk usage scan, or only describe it when `dry_run` is set.
    DiskUsageStart {
        /// Share names. Empty means every share.
        #[serde(default)]
        shares: Vec<String>,
        /// Array disk and pool names. Empty means every one.
        #[serde(default)]
        disks: Vec<String>,
        /// Also read disks that are asleep, which wakes them.
        #[serde(default)]
        wake_disks: bool,
        #[serde(default)]
        max_minutes: Option<u32>,
        #[serde(default)]
        dry_run: bool,
    },
    /// Progress of a scan, or its totals once it has stopped.
    DiskUsageResult {
        /// A scan's id. The newest scan when omitted.
        #[serde(default)]
        id: Option<String>,
        #[serde(default)]
        share: Option<String>,
        #[serde(default)]
        depth: Option<u32>,
        #[serde(default)]
        limit: Option<u32>,
    },
    /// Stop the running scan and keep what it has counted.
    DiskUsageCancel {
        #[serde(default)]
        id: Option<String>,
    },
    /// How this box and its apps are set up, and what that leaves open.
    SecurityCheck {},
    /// What an upgrade of Unraid could trip over on this box.
    AppBackups {},
    /// Back up one app's data folders to a share, with the app stopped meanwhile.
    AppBackup {
        app: String,
        share: String,
        #[serde(default)]
        dry_run: bool,
    },
    /// Unpack a backup from [`HostRequest::AppBackups`] and test what is in it.
    AppBackupCheck {
        backup: String,
    },
    /// Put a backup in place of the app's folders, which are kept.
    AppRestore {
        backup: String,
    },
    /// How the last long piece of work is doing.
    TaskStatus {},
    TaskCancel {
        /// Absent means whatever runs. Left out then, because an older helper on
        /// another box doesn't know it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        id: Option<String>,
    },
    /// Look for folders, images and volumes that removed apps left behind.
    CleanupFind {},
    /// Move an unused folder out of appdata, by its name there.
    CleanupSetAside {
        folder: String,
    },
    CleanupPutBack {
        set_aside: String,
    },
    CleanupDelete {
        set_aside: String,
    },
    /// The User Scripts plugin's scripts, and which of them may be run.
    ScriptList {},
    /// Run one that the owner allowed, by its name.
    ScriptRun {
        script_name: String,
    },
    ScriptLog {
        script_name: String,
    },
    /// Make a share with Unraid's default settings.
    ShareCreate {
        new_share: String,
    },
    UpgradeFacts {},
    /// Settings on the boot drive, for the change log.
    ConfigFiles {},
    MoverStatus {},
    MoverStart {},
    MoverStop {},
    /// A disk's SMART health, error log and self-tests.
    SmartReport {
        disk: String,
        #[serde(default)]
        wake_disk: bool,
    },
    /// Have a disk test itself: about two minutes, or hours with `long`.
    SmartTest {
        disk: String,
        #[serde(default)]
        long: bool,
        #[serde(default)]
        wake_disk: bool,
    },
    SmartTestStop {
        disk: String,
    },
    SnapshotList {},
    /// Take a snapshot of one share on one disk or pool.
    SnapshotTake {
        disk: String,
        share: String,
    },
    /// Delete a snapshot that [`HostRequest::SnapshotTake`] made.
    SnapshotDelete {
        disk: String,
        share: String,
        snapshot: String,
    },
}

/// The reply to [`HostRequest::Hello`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hello {
    pub helper_version: String,
    pub features: Features,
}

/// The owner's switches, one per group of actions. Unknown ones are ignored so a
/// newer helper can still greet an older server.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Features {
    #[serde(default)]
    pub disk_usage: bool,
    #[serde(default)]
    pub security_check: bool,
    #[serde(default)]
    pub upgrade_check: bool,
    #[serde(default)]
    pub change_log: bool,
    #[serde(default)]
    pub mover: bool,
    #[serde(default)]
    pub smart: bool,
    #[serde(default)]
    pub snapshots: bool,
    #[serde(default)]
    pub create_shares: bool,
    #[serde(default)]
    pub user_scripts: bool,
    #[serde(default)]
    pub cleanup: bool,
    #[serde(default)]
    pub backups: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Reply {
    Ok(Value),
    Error(HostError),
}

/// Why the helper refused or failed. The message is written for the person
/// reading the MCP client.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, thiserror::Error)]
#[error("{message}")]
pub struct HostError {
    pub code: ErrorCode,
    pub message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    /// The owner hasn't switched this on.
    Disabled,
    /// The request is malformed or names something that isn't on this box.
    InvalidRequest,
    NotFound,
    /// Unraid isn't in a state where this can run, such as a stopped array.
    Unavailable,
    /// The request is meant for another Unraid box.
    OtherBox,
    /// The two sides speak different versions.
    Version,
    Internal,
    #[serde(other)]
    Unknown,
}

impl HostError {
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }

    #[cfg(target_os = "linux")]
    pub(crate) fn invalid(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::InvalidRequest, message)
    }
}

/// Read one newline-terminated JSON value of at most `max` bytes.
pub async fn read_message<T: DeserializeOwned>(
    stream: &mut (impl AsyncRead + Unpin),
    max: usize,
) -> std::io::Result<T> {
    let invalid = |message: String| std::io::Error::new(std::io::ErrorKind::InvalidData, message);
    let mut line = Vec::new();
    let mut chunk = [0_u8; 4096];
    loop {
        let read = stream.read(&mut chunk).await?;
        if read == 0 {
            return Err(invalid("connection closed before a full message".into()));
        }
        line.extend_from_slice(&chunk[..read]);
        if let Some(end) = line.iter().position(|byte| *byte == b'\n') {
            if end > max {
                return Err(invalid(format!("message is larger than {max} bytes")));
            }
            if end + 1 != line.len() {
                return Err(invalid("more than one message on a connection".into()));
            }
            return serde_json::from_slice(&line[..end])
                .map_err(|error| invalid(error.to_string()));
        }
        if line.len() > max {
            return Err(invalid(format!("message is larger than {max} bytes")));
        }
    }
}

pub async fn write_message(
    stream: &mut (impl AsyncWrite + Unpin),
    message: &impl Serialize,
) -> std::io::Result<()> {
    let mut line = serde_json::to_vec(message)?;
    line.push(b'\n');
    stream.write_all(&line).await?;
    stream.flush().await
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn parse(value: Value) -> Result<HostRequest, serde_json::Error> {
        serde_json::from_value(value)
    }

    #[test]
    fn requests_refuse_unknown_operations_and_fields() {
        assert!(parse(json!({"op": "hello"})).is_ok());
        assert!(parse(json!({"op": "disk_usage_start"})).is_ok());
        for refused in [
            json!({}),
            json!({"op": "run", "command": "id"}),
            json!({"op": "hello", "path": "/etc"}),
            json!({"op": "disk_usage_start", "path": "/etc"}),
            json!({"op": "disk_usage_start", "shares": "appdata"}),
            json!({"op": "disk_usage_result", "file": "x"}),
            json!({"op": "disk_usage_cancel", "pid": 1}),
        ] {
            assert!(parse(refused.clone()).is_err(), "accepted {refused}");
        }
    }

    #[test]
    fn no_request_has_a_field_for_a_path_or_a_command() {
        // A tripwire for whoever adds the next request: names only.
        let source = include_str!("protocol.rs");
        let requests = source
            .split("pub enum HostRequest {")
            .nth(1)
            .and_then(|rest| rest.split("\n}\n").next())
            .expect("HostRequest is in this file");
        for forbidden in ["path:", "command:", "args:", "script:", "file:"] {
            assert!(!requests.contains(forbidden), "HostRequest has {forbidden}");
        }
    }

    #[tokio::test]
    async fn messages_are_bounded_and_one_per_connection() {
        let small = b"{\"op\":\"hello\"}\n".as_slice();
        assert_eq!(
            read_message::<HostRequest>(&mut { small }, 64)
                .await
                .unwrap(),
            HostRequest::Hello {}
        );
        for bad in [
            b"{\"op\":\"hello\"}".to_vec(),
            b"{\"op\":\"hello\"}\n{\"op\":\"hello\"}\n".to_vec(),
            [vec![b' '; 100], small.to_vec()].concat(),
            vec![b'x'; 1000],
            b"\xff\xfe\n".to_vec(),
        ] {
            assert!(
                read_message::<HostRequest>(&mut bad.as_slice(), 64)
                    .await
                    .is_err()
            );
        }
    }
}
