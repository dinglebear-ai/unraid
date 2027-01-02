//! Picks the Unraid server for a tool call, before confirmation and dispatch.
//!
//! The `server` argument is handled here and nowhere else. It is taken out of the
//! arguments, so an action never sees it, and what an action gets instead is a
//! [`ServerContext`] that can only reach the chosen server.

use std::sync::Arc;

use rmcp::ErrorData;
use serde_json::{Value, json};

use crate::{
    app::UnraidService,
    apps::AppCatalog,
    config::McpConfig,
    history::History,
    observability::Counters,
    servers::{Access, ServerIdentity, UnraidServer, UnraidServers},
};

use super::{
    AppState,
    host_actions::HOST_ACTIONS_THAT_CHANGE,
    schemas::{ACTIONS, ActionSpec, Scope, atomic_action_from_tool_name},
};

/// The argument that names the server.
pub(super) const SERVER_ARGUMENT: &str = "server";
/// Key in a result that says which server it came from. It sorts before every key
/// Unraid returns, so shortening a long result never cuts it off.
pub(super) const SERVER_RESULT_KEY: &str = "_server";

/// Actions that ask nothing of Unraid, or of every server at once.
pub(super) const LOCAL_ACTIONS: &[&str] = &["app_search", "servers_configured", "status", "help"];

/// What a call can see and reach: this install's settings and one Unraid server.
#[derive(Clone, Copy)]
pub(crate) struct ServerContext<'a> {
    pub config: &'a McpConfig,
    pub counters: &'a Counters,
    /// What the internet knows about apps and releases.
    pub apps: &'a AppCatalog,
    pub history: Option<&'a Arc<History>>,
    pub service: &'a UnraidService,
    pub identity: &'a ServerIdentity,
}

impl<'a> ServerContext<'a> {
    fn new(state: &'a AppState, server: &'a UnraidServer) -> Self {
        Self {
            config: &state.config,
            counters: &state.counters,
            apps: &state.apps,
            history: state.history.as_ref(),
            service: &server.service,
            identity: &server.identity,
        }
    }
}

/// Where a call goes.
#[derive(Clone, Copy)]
pub(crate) enum Target<'a> {
    /// Answered by this program. Also used for a missing or unknown action, which
    /// the dispatcher rejects.
    Local,
    Server(ServerContext<'a>),
}

impl<'a> Target<'a> {
    pub(super) fn server(self) -> Option<ServerContext<'a>> {
        match self {
            Self::Local => None,
            Self::Server(context) => Some(context),
        }
    }
}

/// Take the `server` argument out of a call and pick the server it names.
pub(super) fn take_target<'a>(
    state: &'a AppState,
    action: &str,
    arguments: &mut Value,
) -> Result<Target<'a>, String> {
    let Some(spec) = ACTIONS.iter().find(|spec| spec.name == action) else {
        return Ok(Target::Local);
    };
    let requested = arguments
        .as_object_mut()
        .and_then(|arguments| arguments.remove(SERVER_ARGUMENT))
        .filter(|server| !server.is_null());
    if LOCAL_ACTIONS.contains(&action) {
        return match requested {
            None => Ok(Target::Local),
            Some(_) => Err(format!(
                "\"{SERVER_ARGUMENT}\" is not a parameter of action={action}, which doesn't ask one \
                 Unraid server."
            )),
        };
    }
    let requested = match &requested {
        None => None,
        Some(Value::String(name)) => Some(name.as_str()),
        Some(_) => {
            return Err(format!(
                "\"{SERVER_ARGUMENT}\" must be one server's name, as text."
            ));
        }
    };
    let server = state
        .servers
        .select(requested, access(spec))
        .map_err(|error| format!("action={action}: {error}"))?;
    Ok(Target::Server(ServerContext::new(state, server)))
}

fn access(spec: &ActionSpec) -> Access {
    match spec.scope {
        Scope::Write => Access::Change,
        Scope::Host if HOST_ACTIONS_THAT_CHANGE.contains(&spec.name) => Access::Change,
        Scope::Read | Scope::Host | Scope::None => Access::Read,
    }
}

/// Say in a result which server it came from. A single unnamed server is left out.
pub(super) fn mark_result(result: &mut Value, server: &ServerIdentity) {
    if let (Some(name), Some(fields)) = (server.name(), result.as_object_mut()) {
        fields.insert(SERVER_RESULT_KEY.to_owned(), Value::from(name));
    }
}

/// Add the `server` argument to the tool schemas. Installs with a single unnamed
/// server keep the schemas they always had.
pub(super) fn add_server_argument(
    tools: &mut [Value],
    enabled_actions: &[&str],
    servers: &UnraidServers,
) -> Result<(), ErrorData> {
    let names = servers.names();
    if names.is_empty() {
        return Ok(());
    }
    let property = json!({
        "type": "string",
        "enum": names,
        "description": describe_argument(servers),
    });
    for tool in tools {
        let action = tool["name"].as_str().and_then(atomic_action_from_tool_name);
        let reaches_a_server = match action {
            Some(action) => !LOCAL_ACTIONS.contains(&action),
            None => enabled_actions
                .iter()
                .any(|action| !LOCAL_ACTIONS.contains(action)),
        };
        if !reaches_a_server {
            continue;
        }
        let malformed = || ErrorData::internal_error("tool definition has no properties", None);
        tool.pointer_mut("/inputSchema/properties")
            .and_then(Value::as_object_mut)
            .ok_or_else(malformed)?
            .insert(SERVER_ARGUMENT.to_owned(), property.clone());
        // The combined tool serves reads and changes, so only its description can
        // say when a name is needed.
        let must_name = action
            .and_then(|action| ACTIONS.iter().find(|spec| spec.name == action))
            .is_some_and(|spec| !servers.may_omit(access(spec)));
        if must_name {
            tool.pointer_mut("/inputSchema/required")
                .and_then(Value::as_array_mut)
                .ok_or_else(malformed)?
                .push(Value::from(SERVER_ARGUMENT));
        }
    }
    Ok(())
}

fn describe_argument(servers: &UnraidServers) -> String {
    if servers.iter().len() == 1 {
        return "The Unraid server to use. Only one is configured, so it may be left out.".into();
    }
    let reads = match servers.default_name() {
        Some(name) => format!("Reads without it use {name}."),
        None => "Reads need it too.".into(),
    };
    format!("The Unraid server to use. Every action that changes something needs it. {reads}")
}
