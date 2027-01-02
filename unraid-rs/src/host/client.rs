//! The MCP server's side of the host helper.
//!
//! A [`HostClient`] can't do anything until [`HostClient::for_caller`] binds it
//! to someone who signed in with the `unraid:host` scope. Code that never got
//! that far, such as a server running without sign-in, holds a client that
//! refuses.

use std::{path::PathBuf, sync::Arc, time::Duration};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio::{
    io::{AsyncRead, AsyncWrite},
    time::timeout,
};

use super::{
    protocol::{
        ErrorCode, Features, Hello, HostError, HostRequest, MAX_REPLY_BYTES, PROTOCOL_VERSION,
        Reply, RequestEnvelope, read_message, write_message,
    },
    ssh::{self, SshTarget},
};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(2);
const HELLO_TIMEOUT: Duration = Duration::from_secs(20);
/// Disks that have to spin up one after another take their time.
const REPLY_TIMEOUT: Duration = Duration::from_secs(60);

const WHERE: &str = "Settings > Unraid MCP, under Host helper";

/// Where one Unraid box's helper is. SSH wins when both are set, because the
/// plugin always sets the socket.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct HelperConfig {
    /// The helper's local socket (`UNRAID_HELPER_SOCKET`).
    pub socket: Option<PathBuf>,
    /// How to reach a helper on another box (`UNRAID_HELPER_SSH`, or
    /// `UNRAID_SERVER_<NAME>_HELPER_SSH`).
    pub ssh: Option<SshTarget>,
}

/// A way to reach the helper.
#[derive(Debug, Clone)]
enum Transport {
    Socket(PathBuf),
    Ssh(Arc<(SshTarget, PathBuf)>),
}

/// What stands between a request and the helper.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Availability {
    /// This install didn't come with a helper.
    NotInstalled,
    /// The owner hasn't let this server hand out `unraid:host`.
    NotAllowed,
    /// The helper isn't answering, most often because it is switched off.
    Unreachable(String),
    Ready(Hello),
}

#[derive(Debug, Clone, Default)]
pub struct HostClient {
    transport: Option<Transport>,
    allowed: bool,
    caller: Option<Arc<str>>,
    /// The user the helper runs as, which is root everywhere but in tests.
    helper_uid: u32,
}

impl HostClient {
    pub fn new(config: &HelperConfig, allowed: bool) -> Self {
        if let Some(target) = &config.ssh {
            return Self::over_ssh(target.clone(), ssh::key_file(), allowed);
        }
        Self {
            transport: config.socket.clone().map(Transport::Socket),
            allowed,
            caller: None,
            helper_uid: 0,
        }
    }

    /// A client for the helper on another box, signing in with the key in `key_file`.
    pub fn over_ssh(target: SshTarget, key_file: PathBuf, allowed: bool) -> Self {
        Self {
            transport: Some(Transport::Ssh(Arc::new((target, key_file)))),
            allowed,
            ..Self::default()
        }
    }

    /// Whether the helper is on a box of its own, reached over SSH.
    pub fn is_remote(&self) -> bool {
        matches!(self.transport, Some(Transport::Ssh(_)))
    }

    /// Accept a helper that runs as another user, for tests without root.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn trusting_uid(self, helper_uid: u32) -> Self {
        Self { helper_uid, ..self }
    }

    /// A client that acts for a signed-in caller. Only call this once the
    /// caller's scope has been checked.
    #[must_use]
    pub fn for_caller(&self, subject: &str) -> Self {
        Self {
            caller: Some(subject.into()),
            ..self.clone()
        }
    }

    /// Whether this client acts for someone who may use host actions.
    pub fn has_caller(&self) -> bool {
        self.caller.is_some()
    }

    pub async fn availability(&self) -> Availability {
        if self.transport.is_none() {
            return Availability::NotInstalled;
        }
        if !self.allowed {
            return Availability::NotAllowed;
        }
        let hello = match self
            .exchange("status", Vec::new(), HostRequest::Hello {})
            .await
        {
            Ok(Reply::Ok(value)) => {
                serde_json::from_value(value).map_err(|error| error.to_string())
            }
            Ok(Reply::Error(error)) => Err(error.message),
            Err(error) => Err(error.to_string()),
        };
        hello.map_or_else(Availability::Unreachable, Availability::Ready)
    }

    /// Who this client acts for, or why it can't send anything.
    pub fn caller(&self) -> Result<&str, HostError> {
        let Some(caller) = &self.caller else {
            return Err(HostError::new(
                ErrorCode::Disabled,
                "Host actions need a signed-in caller. They don't run over stdio, or while \
                 sign-in to this server is turned off or bypassed by a loopback bind.",
            ));
        };
        if !self.allowed {
            return Err(Availability::NotAllowed.refusal());
        }
        Ok(caller)
    }

    /// Send a request for the signed-in caller. `boxes` says which Unraid box it
    /// is for, and the helper refuses it on any other.
    pub async fn request(
        &self,
        request: HostRequest,
        boxes: Vec<String>,
    ) -> Result<Value, HostError> {
        let caller = self.caller()?;
        if self.transport.is_none() {
            return Err(Availability::NotInstalled.refusal());
        }
        match self.exchange(caller, boxes, request).await {
            Ok(Reply::Ok(value)) => Ok(value),
            Ok(Reply::Error(error)) => Err(error),
            // It got the request, so a restart would only end that work.
            Err(error) if is_unknown(&error) => {
                Err(HostError::new(ErrorCode::Unavailable, error.to_string()))
            }
            Err(error) => Err(Availability::Unreachable(error.to_string()).refusal()),
        }
    }

    async fn exchange(
        &self,
        caller: &str,
        boxes: Vec<String>,
        request: HostRequest,
    ) -> std::io::Result<Reply> {
        let envelope = RequestEnvelope {
            version: PROTOCOL_VERSION,
            caller: caller.to_owned(),
            boxes,
            request,
        };
        match &self.transport {
            None => Err(std::io::ErrorKind::NotConnected.into()),
            Some(Transport::Socket(socket)) => {
                ask(connect_socket(socket, self.helper_uid).await?, &envelope).await
            }
            Some(Transport::Ssh(way)) => {
                let mut link = ssh::connect(&way.0, &way.1).await?;
                // The relay's own words go to stderr, which doesn't get here.
                ask(&mut link.stream, &envelope).await.map_err(|error| {
                    if error.kind() == std::io::ErrorKind::TimedOut {
                        return error;
                    }
                    let text = format!(
                        "SSH worked, but the helper there gave no answer: {error}. It may be \
                         switched off, or the plugin there may be older than this server"
                    );
                    std::io::Error::new(error.kind(), text)
                })
            }
        }
    }
}

/// Whether the helper may have done what it was asked, although no answer came.
fn is_unknown(error: &std::io::Error) -> bool {
    use std::io::ErrorKind::{ConnectionAborted, TimedOut};
    matches!(error.kind(), TimedOut | ConnectionAborted)
}

const LOOK_FIRST: &str =
    "If this was a change, it may still go through, so look before you try again";

async fn ask(
    mut stream: impl AsyncRead + AsyncWrite + Unpin,
    envelope: &RequestEnvelope,
) -> std::io::Result<Reply> {
    write_message(&mut stream, envelope).await?;
    let limit = match envelope.request {
        HostRequest::Hello {} => HELLO_TIMEOUT,
        _ => REPLY_TIMEOUT,
    };
    let answer = timeout(limit, read_message(&mut stream, MAX_REPLY_BYTES))
        .await
        .map_err(|_| {
            std::io::Error::new(
                std::io::ErrorKind::TimedOut,
                format!("The host helper took too long to answer. {LOOK_FIRST}"),
            )
        })?;
    if matches!(envelope.request, HostRequest::Hello {}) {
        return answer;
    }
    answer.map_err(|error| {
        std::io::Error::new(
            std::io::ErrorKind::ConnectionAborted,
            format!(
                "The host helper was sent this and gave no usable answer ({error}). {LOOK_FIRST}"
            ),
        )
    })
}

#[cfg(unix)]
pub(super) async fn connect_socket(
    socket: &std::path::Path,
    helper_uid: u32,
) -> std::io::Result<tokio::net::UnixStream> {
    let stream = timeout(CONNECT_TIMEOUT, tokio::net::UnixStream::connect(socket))
        .await
        .map_err(|_| std::io::Error::other("its socket didn't accept a connection"))??;
    // Anyone but root here is a stand-in for the helper.
    if stream.peer_cred()?.uid() != helper_uid {
        return Err(std::io::Error::other("the socket isn't the host helper's"));
    }
    Ok(stream)
}

#[cfg(not(unix))]
async fn connect_socket(_: &std::path::Path, _: u32) -> std::io::Result<tokio::io::DuplexStream> {
    Err(std::io::ErrorKind::Unsupported.into())
}

impl Availability {
    pub fn features(&self) -> Features {
        match self {
            Self::Ready(hello) => hello.features,
            _ => Features::default(),
        }
    }

    /// Why host actions are missing and who can change that.
    pub fn explain(&self) -> String {
        match self {
            Self::NotInstalled => {
                "There is no host helper for this. It comes with the Unraid MCP plugin and works \
                 for the box the plugin is on. A server on another machine reaches it over SSH \
                 once the owner has paired them, which starts with `runraid host add`."
                    .to_owned()
            }
            Self::NotAllowed => format!(
                "Host actions are off for this server. The owner of the Unraid box can turn them \
                 on in {WHERE}."
            ),
            Self::Unreachable(reason) => format!(
                "The host helper isn't answering ({reason}). The owner of the Unraid box can \
                 switch it on or restart it in {WHERE}."
            ),
            Self::Ready(_) => format!(
                "The host helper is running. Its features have a switch each, and the owner of the \
                 Unraid box can turn on those that are off in {WHERE}. Its actions need a token \
                 with the unraid:host scope, and work only for the Unraid box the helper runs on."
            ),
        }
    }

    pub fn refusal(&self) -> HostError {
        let code = match self {
            Self::Unreachable(_) => ErrorCode::Unavailable,
            _ => ErrorCode::Disabled,
        };
        HostError::new(code, self.explain())
    }

    /// The `status` action's entry for the helper.
    pub fn status(&self, unavailable_actions: &[&str]) -> Value {
        json!({
            "state": match self {
                Self::NotInstalled => "not_installed",
                Self::NotAllowed => "not_allowed",
                Self::Unreachable(_) => "not_answering",
                Self::Ready(_) => "running",
            },
            "helper_version": match self {
                Self::Ready(hello) => Some(&hello.helper_version),
                _ => None,
            },
            "unavailable_actions": unavailable_actions,
            "explanation": self.explain(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn no_answer_to_a_request_that_was_sent_isnt_called_a_helper_that_is_off() {
        use tokio::io::AsyncReadExt;
        let dir = tempfile::tempdir().unwrap();
        let socket = dir.path().join("s");
        let helper = tokio::net::UnixListener::bind(&socket).unwrap();
        tokio::spawn(async move {
            let (mut stream, _) = helper.accept().await.unwrap();
            let _ = stream.read(&mut [0_u8; 4096]).await;
        });
        let config = HelperConfig {
            socket: Some(socket),
            ssh: None,
        };
        let uid = std::os::unix::fs::MetadataExt::uid(&std::fs::metadata(dir.path()).unwrap());
        let client = HostClient::new(&config, true).trusting_uid(uid);
        let client = client.for_caller("a");
        let asked = client.request(HostRequest::TaskStatus {}, Vec::new());
        let error = asked.await.unwrap_err();
        assert!(
            error.message.contains("look before you try again"),
            "{error}"
        );
        assert!(!error.message.contains("restart"), "{error}");
    }

    #[tokio::test]
    async fn nothing_is_sent_without_a_caller_or_the_owners_leave() {
        let config = HelperConfig {
            socket: Some("/nonexistent/host-helper.sock".into()),
            ssh: None,
        };
        let hello = || HostRequest::Hello {};
        for (client, code) in [
            (HostClient::default().for_caller("a"), ErrorCode::Disabled),
            (HostClient::new(&config, true), ErrorCode::Disabled),
            (
                HostClient::new(&config, false).for_caller("a"),
                ErrorCode::Disabled,
            ),
            (
                HostClient::new(&config, true).for_caller("a"),
                ErrorCode::Unavailable,
            ),
        ] {
            assert_eq!(
                client.request(hello(), Vec::new()).await.unwrap_err().code,
                code
            );
        }
    }
}
