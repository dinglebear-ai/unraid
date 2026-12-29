//! The MCP server's side of the host helper.
//!
//! A [`HostClient`] can't do anything until [`HostClient::for_caller`] binds it
//! to someone who signed in with the `unraid:host` scope. Code that never got
//! that far, such as a server running without sign-in, holds a client that
//! refuses.

use std::{path::PathBuf, sync::Arc, time::Duration};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio::time::timeout;

use super::protocol::{
    ErrorCode, Features, Hello, HostError, HostRequest, MAX_REPLY_BYTES, PROTOCOL_VERSION, Reply,
    RequestEnvelope, read_message, write_message,
};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(2);
const REPLY_TIMEOUT: Duration = Duration::from_secs(20);

const WHERE: &str = "Settings > Unraid MCP, under Host helper";

/// Where one Unraid box's helper is. Off unless the plugin sets it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct HelperConfig {
    /// The helper's local socket (`UNRAID_HELPER_SOCKET`).
    pub socket: Option<PathBuf>,
}

/// A way to reach the helper. SSH to another box would be a second variant.
#[derive(Debug, Clone)]
enum Transport {
    Socket(PathBuf),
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
        Self {
            transport: config.socket.clone().map(Transport::Socket),
            allowed,
            caller: None,
            helper_uid: 0,
        }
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
            Ok(value) => serde_json::from_value(value).map_err(|error| error.to_string()),
            Err(error) => Err(error.message),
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
        self.exchange(self.caller()?, boxes, request).await
    }

    async fn exchange(
        &self,
        caller: &str,
        boxes: Vec<String>,
        request: HostRequest,
    ) -> Result<Value, HostError> {
        let Some(Transport::Socket(socket)) = &self.transport else {
            return Err(Availability::NotInstalled.refusal());
        };
        let envelope = RequestEnvelope {
            version: PROTOCOL_VERSION,
            caller: caller.to_owned(),
            boxes,
            request,
        };
        let reply = async {
            let mut stream = connect(socket, self.helper_uid).await?;
            write_message(&mut stream, &envelope).await?;
            timeout(REPLY_TIMEOUT, read_message(&mut stream, MAX_REPLY_BYTES))
                .await
                .map_err(|_| std::io::Error::from(std::io::ErrorKind::TimedOut))?
        }
        .await;
        match reply {
            Ok(Reply::Ok(value)) => Ok(value),
            Ok(Reply::Error(error)) => Err(error),
            Err(error) => Err(Availability::Unreachable(error.to_string()).refusal()),
        }
    }
}

#[cfg(unix)]
async fn connect(
    socket: &std::path::Path,
    helper_uid: u32,
) -> std::io::Result<tokio::net::UnixStream> {
    let stream = timeout(CONNECT_TIMEOUT, tokio::net::UnixStream::connect(socket))
        .await
        .map_err(|_| std::io::Error::from(std::io::ErrorKind::TimedOut))??;
    // Anyone but root here is a stand-in for the helper.
    if stream.peer_cred()?.uid() != helper_uid {
        return Err(std::io::Error::other("the socket isn't the host helper's"));
    }
    Ok(stream)
}

#[cfg(not(unix))]
async fn connect(_: &std::path::Path, _: u32) -> std::io::Result<tokio::io::DuplexStream> {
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
                "This server has no host helper. The helper comes with the Unraid MCP plugin and \
                 works only for the server that plugin runs."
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
            Self::Ready(hello) if !hello.features.disk_usage => format!(
                "The host helper is running with disk usage switched off. The owner of the \
                 Unraid box can turn it on in {WHERE}."
            ),
            Self::Ready(_) => {
                "The host helper is running. Its actions need a token with the unraid:host scope, and \
                 work only for the Unraid box this server is installed on."
                    .to_owned()
            }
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
    async fn nothing_is_sent_without_a_caller_or_the_owners_leave() {
        let config = HelperConfig {
            socket: Some("/nonexistent/host-helper.sock".into()),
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
