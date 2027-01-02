//! The Unraid servers one install manages, and how a caller picks one.
//!
//! `[unraid]` (`UNRAID_API_*`) is the first server. It needs no name while it is
//! the only one. `[servers.<name>]` (`UNRAID_SERVER_<NAME>_API_*`) adds more.
//! Each server has its own client, so its key only ever goes to its own address.
//!
//! With more than one server, a read may use the default server, but a change has
//! to name its server. Nothing here ever guesses which server a change is for.

use std::{collections::HashSet, sync::Arc};

use anyhow::{Result, bail};
use serde_json::{Value, json};
use thiserror::Error;
use tokio::task::JoinSet;

use crate::{
    app::UnraidService,
    config::{Config, UnraidConfig},
    graphql::UnraidClient,
    host::client::{HelperConfig, HostClient},
    observability::{UpstreamHealth, probe_upstream},
};

const MAX_NAME_LEN: usize = 32;

/// Which server something belongs to: its name, if it has one, and the prefix of
/// the environment variables that configure it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServerIdentity {
    name: Option<String>,
    variables: String,
}

impl ServerIdentity {
    /// The server in `[unraid]`, configured by `UNRAID_API_*`.
    pub fn first(name: Option<&str>) -> Self {
        Self {
            name: name.filter(|name| !name.is_empty()).map(str::to_owned),
            variables: "UNRAID_API_".to_owned(),
        }
    }

    /// A server in `[servers.<name>]`, configured by `UNRAID_SERVER_<NAME>_API_*`.
    pub fn additional(name: &str) -> Self {
        Self {
            name: Some(name.to_owned()),
            variables: format!(
                "UNRAID_SERVER_{}_API_",
                name.to_ascii_uppercase().replace('-', "_")
            ),
        }
    }

    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// The environment variable for one of this server's settings, such as `URL`.
    pub fn variable(&self, setting: &str) -> String {
        format!("{}{setting}", self.variables)
    }

    /// The variable that says how to reach the host helper on this server's box.
    pub fn helper_variable(&self) -> String {
        let own = self.variables.strip_suffix("API_");
        format!("{}HELPER_SSH", own.unwrap_or(&self.variables))
    }
}

/// One configured server, before anything connects to it.
#[derive(Clone, Copy, Debug)]
pub struct ConfiguredServer<'a> {
    pub api: &'a UnraidConfig,
    first: bool,
    table_name: &'a str,
}

impl ConfiguredServer<'_> {
    pub fn identity(&self) -> ServerIdentity {
        if self.first {
            ServerIdentity::first(self.api.name.as_deref())
        } else {
            ServerIdentity::additional(self.table_name)
        }
    }
}

/// List the configured servers, the one in `[unraid]` first.
///
/// `[unraid]` counts when it holds an address, a key or a name, or when it is all
/// there is, so that an empty install keeps its "UNRAID_API_URL is not set" error.
pub fn configured_servers(config: &Config) -> Vec<ConfiguredServer<'_>> {
    let first = &config.unraid;
    let used = !first.api_url.is_empty()
        || !first.api_key.is_empty()
        || first.name.as_deref().is_some_and(|name| !name.is_empty());
    let mut servers = Vec::new();
    if used || config.servers.is_empty() {
        servers.push(ConfiguredServer {
            api: first,
            first: true,
            table_name: "",
        });
    }
    servers.extend(config.servers.iter().map(|(name, api)| ConfiguredServer {
        api,
        first: false,
        table_name: name,
    }));
    servers
}

/// Reject server lists that could send a call to the wrong server.
pub(crate) fn validate_servers(config: &Config) -> Result<()> {
    for (name, api) in &config.servers {
        validate_name(name)?;
        if api.name.is_some() {
            bail!(
                "[servers.{name}] must not set `name`: the table's own name is the server's name"
            );
        }
        if api.helper.socket.is_some() {
            bail!(
                "[servers.{name}] must not set `helper.socket`: that is the host helper on the box \
                 this program runs on, and its place is in [unraid]. Another box needs `helper.ssh`."
            );
        }
    }
    let servers = configured_servers(config);
    let mut names = HashSet::new();
    let mut addresses: Vec<(String, String)> = Vec::new();
    for server in &servers {
        let identity = server.identity();
        let Some(name) = identity.name() else {
            if servers.len() > 1 {
                bail!(
                    "The server in [unraid] / UNRAID_API_URL needs a name now that more servers are \
                     configured. Set UNRAID_API_NAME, or `name` in [unraid]."
                );
            }
            continue;
        };
        validate_name(name)?;
        if !names.insert(name.to_owned()) {
            bail!(
                "The server name {name:?} is used twice. Every Unraid server needs its own name."
            );
        }
        if let Some(address) = url::Url::parse(server.api.api_url.trim())
            .ok()
            .and_then(|url| comparable_address(&url))
        {
            if let Some((other, _)) = addresses.iter().find(|(_, seen)| *seen == address) {
                bail!(
                    "The servers {other:?} and {name:?} have the same address, so a change meant for \
                     one would reach the other. Check {}.",
                    identity.variable("URL")
                );
            }
            addresses.push((name.to_owned(), address));
        }
    }
    if let Some(default) = &config.default_server
        && !names.contains(default)
    {
        bail!(
            "UNRAID_DEFAULT_SERVER / `default_server` is {default:?}, which is not a configured \
             server name."
        );
    }
    Ok(())
}

fn validate_name(name: &str) -> Result<()> {
    let allowed = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
    if name.is_empty()
        || name.len() > MAX_NAME_LEN
        || !name.chars().all(allowed)
        || name.starts_with('-')
        || name.ends_with('-')
    {
        bail!(
            "Invalid Unraid server name {name:?}. Use up to {MAX_NAME_LEN} lowercase letters, digits \
             and hyphens, starting and ending with a letter or digit."
        );
    }
    Ok(())
}

/// Host, port and path. The scheme is left out because one server often answers on
/// both `http` and `https`.
pub(crate) fn comparable_address(url: &url::Url) -> Option<String> {
    let host = url.host_str()?.trim_end_matches('.').to_ascii_lowercase();
    let port = url.port().map(|port| port.to_string()).unwrap_or_default();
    let path: Vec<&str> = url
        .path()
        .split('/')
        .filter(|part| !part.is_empty())
        .collect();
    Some(format!("{host}:{port}/{}", path.join("/")))
}

/// Whether a call only looks, or changes something on the server.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    Read,
    Change,
}

/// Why a call has no server to go to. The message is for the caller.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum SelectError {
    #[error(
        "name a server: this changes something, and more than one Unraid server is configured. \
         Configured servers: {0}. Ask the user which one they mean if they didn't say. IDs belong \
         to one server, so look them up on the server you name."
    )]
    ChangeNeedsName(String),
    #[error(
        "name a server: more than one Unraid server is configured and none is the default. \
         Configured servers: {0}."
    )]
    NoDefault(String),
    #[error("no Unraid server is named {0}. Configured servers: {1}. Nothing was sent.")]
    Unknown(String, String),
    #[error(
        "no Unraid server is named {0}. This install manages one server, which has no name, so \
         leave the server out. Nothing was sent."
    )]
    NotNamed(String),
}

/// One server, ready to use.
#[derive(Clone)]
pub struct UnraidServer {
    pub identity: ServerIdentity,
    pub service: UnraidService,
}

/// Every server this install manages. Never empty.
#[derive(Clone)]
pub struct UnraidServers {
    servers: Arc<[UnraidServer]>,
    default: Option<usize>,
}

impl UnraidServers {
    /// Build a client for each configured server. Nothing is sent yet, so a server
    /// that is switched off doesn't keep the others from working.
    pub fn new(config: &Config) -> Result<Self> {
        validate_servers(config)?;
        let configured = configured_servers(config);
        let mut servers = Vec::with_capacity(configured.len());
        // The helper on this box. Only one server can be this box, and the helper
        // works out which: it refuses a request for any other.
        let here = HelperConfig {
            ssh: None,
            ..config.unraid.helper.clone()
        };
        let here = HostClient::new(&here, config.mcp.allow_host_actions);
        for server in &configured {
            let identity = server.identity();
            let client = UnraidClient::for_server(server.api, identity.clone())?;
            let host = match &server.api.helper.ssh {
                Some(_) => HostClient::new(&server.api.helper, config.mcp.allow_host_actions),
                None => here.clone(),
            };
            servers.push(UnraidServer {
                identity,
                service: UnraidService::new(client).with_host(host),
            });
        }
        let default = match &config.default_server {
            Some(name) => servers
                .iter()
                .position(|server| server.identity.name() == Some(name)),
            None => (servers.len() == 1 || configured[0].first).then_some(0),
        };
        Ok(Self {
            servers: servers.into(),
            default,
        })
    }

    /// Change how each server reaches its host helper.
    #[must_use]
    pub fn map_hosts(&self, change: impl Fn(&UnraidServer) -> HostClient) -> Self {
        let servers = self.iter().map(|server| UnraidServer {
            identity: server.identity.clone(),
            service: server.service.clone().with_host(change(server)),
        });
        Self {
            servers: servers.collect(),
            default: self.default,
        }
    }

    /// The single unnamed server, for callers that already have a service.
    pub fn single(service: UnraidService) -> Self {
        Self {
            servers: Arc::new([UnraidServer {
                identity: ServerIdentity::first(None),
                service,
            }]),
            default: Some(0),
        }
    }

    pub fn iter(&self) -> impl ExactSizeIterator<Item = &UnraidServer> + Clone {
        self.servers.iter()
    }

    /// The configured names. Empty for a single unnamed server.
    pub fn names(&self) -> Vec<&str> {
        self.iter()
            .filter_map(|server| server.identity.name())
            .collect()
    }

    pub fn default_name(&self) -> Option<&str> {
        self.servers[self.default?].identity.name()
    }

    /// Whether a call may leave the server out.
    pub fn may_omit(&self, access: Access) -> bool {
        self.servers.len() == 1 || (access == Access::Read && self.default.is_some())
    }

    /// Pick the server for one call.
    pub fn select(
        &self,
        requested: Option<&str>,
        access: Access,
    ) -> std::result::Result<&UnraidServer, SelectError> {
        let names = || self.names().join(", ");
        if let Some(requested) = requested {
            return self
                .iter()
                .find(|server| server.identity.name() == Some(requested))
                .ok_or_else(|| {
                    let shown = shorten(requested);
                    if self.names().is_empty() {
                        SelectError::NotNamed(shown)
                    } else {
                        SelectError::Unknown(shown, names())
                    }
                });
        }
        if self.may_omit(access) {
            // With one server that is the server, whatever the default says.
            return Ok(&self.servers[self.default.unwrap_or(0)]);
        }
        Err(match access {
            Access::Change => SelectError::ChangeNeedsName(names()),
            Access::Read => SelectError::NoDefault(names()),
        })
    }

    /// Probe every server at once. A slow or dead one only affects its own entry.
    pub async fn probe(&self) -> Vec<UpstreamHealth> {
        let mut probes = JoinSet::new();
        for (index, server) in self.iter().enumerate() {
            let service = server.service.clone();
            probes.spawn(async move {
                let (client, url, key) = service.raw_client_parts();
                (index, probe_upstream(client, url, key).await)
            });
        }
        let mut results: Vec<_> = self
            .iter()
            .map(|_| UpstreamHealth::down("the check failed"))
            .collect();
        while let Some(finished) = probes.join_next().await {
            if let Ok((index, health)) = finished {
                results[index] = health;
            }
        }
        results
    }

    /// Names, the default, and which servers answer. No addresses and no keys.
    pub async fn overview(&self) -> Value {
        let default = self.default;
        let servers: Vec<Value> = self
            .probe()
            .await
            .into_iter()
            .zip(self.iter())
            .enumerate()
            .map(|(index, (health, server))| {
                json!({
                    "name": server.identity.name(),
                    "default": default == Some(index),
                    "reachable": health.reachable,
                    "latency_ms": health.latency_ms,
                    "error": health.error,
                })
            })
            .collect();
        json!({ "servers": servers })
    }
}

fn shorten(name: &str) -> String {
    let short: String = name.chars().take(MAX_NAME_LEN).collect();
    let cut = if short.len() < name.len() { "…" } else { "" };
    format!("{short:?}{cut}")
}
