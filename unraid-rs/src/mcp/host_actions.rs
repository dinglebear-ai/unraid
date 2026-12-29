//! Actions that the host helper runs, not the Unraid API.
//!
//! They appear in the tool list only for a caller who can use them right now:
//! signed in with the `unraid:host` scope, on a box whose owner has switched
//! them on. Everyone else finds out from `status` why they are missing.

use lab_auth::AuthContext;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::host::{
    client::HostClient,
    protocol::{ErrorCode, Features, HostRequest},
};

use super::{AppState, tool_filter::enabled_action_names, tools::ToolError};

pub(super) const HOST_SCOPE: &str = "unraid:host";

struct HostAction {
    name: &'static str,
    /// The helper operation it becomes. The action's arguments are that
    /// operation's fields, so the two can't drift.
    operation: &'static str,
    is_on: fn(&Features) -> bool,
}

const HOST_ACTIONS: &[HostAction] = &[
    HostAction {
        name: "disk_usage",
        operation: "disk_usage_start",
        is_on: |features| features.disk_usage,
    },
    HostAction {
        name: "disk_usage_result",
        operation: "disk_usage_result",
        is_on: |features| features.disk_usage,
    },
    HostAction {
        name: "disk_usage_cancel",
        operation: "disk_usage_cancel",
        is_on: |features| features.disk_usage,
    },
];

/// Host actions that change something, if only what a scan is doing.
pub(super) const HOST_ACTIONS_THAT_CHANGE: &[&str] = &["disk_usage_cancel"];

pub(super) fn is_host_action(action: &str) -> bool {
    HOST_ACTIONS.iter().any(|host| host.name == action)
}

/// The state for one request, with the host client bound to the caller if they
/// hold the scope. `unraid:admin` alone doesn't count.
pub(super) fn state_for(state: &AppState, auth: Option<&AuthContext>) -> AppState {
    let mut state = state.clone();
    if let Some(auth) = auth
        && auth.scopes.iter().any(|scope| scope == HOST_SCOPE)
    {
        let bound = state.service.host().for_caller(&auth.sub);
        state.service = state.service.with_host(bound);
    }
    state
}

/// The enabled actions this caller can use at the moment.
pub(super) async fn usable_action_names(state: &AppState) -> Vec<&'static str> {
    let mut names = enabled_action_names(&state.config.tools);
    if names.iter().any(|name| is_host_action(name)) {
        let off = switched_off(state.service.host()).await;
        names.retain(|name| !off.contains(name));
    }
    names
}

async fn switched_off(host: &HostClient) -> Vec<&'static str> {
    let features = if host.has_caller() {
        host.availability().await.features()
    } else {
        Features::default()
    };
    off_with(&features)
}

fn off_with(features: &Features) -> Vec<&'static str> {
    HOST_ACTIONS
        .iter()
        .filter(|host| !(host.is_on)(features))
        .map(|host| host.name)
        .collect()
}

/// What `status` says about the helper, to anyone who can read.
pub(super) async fn status(host: &HostClient) -> Value {
    let availability = host.availability().await;
    availability.status(&off_with(&availability.features()))
}

/// Turn the action's arguments into a request and send it. Unknown and mistyped
/// arguments are refused, so a filter with a typo can't widen a scan.
pub(super) async fn run(
    host: &HostClient,
    action: &str,
    arguments: &Value,
) -> Result<Value, ToolError> {
    let operation = HOST_ACTIONS
        .iter()
        .find(|host| host.name == action)
        .map(|host| host.operation)
        .ok_or_else(|| ToolError::InvalidParams(format!("{action} isn't a host action")))?;
    let mut fields = arguments.as_object().cloned().unwrap_or_default();
    fields.remove("action");
    if fields.contains_key("op") {
        return Err(ToolError::InvalidParams("unknown field `op`".to_owned()));
    }
    // Many clients send null for an argument they leave out.
    fields.retain(|_, value| !value.is_null());
    fields.insert("op".to_owned(), json!(operation));
    let request = HostRequest::deserialize(Value::Object(fields))
        .map_err(|error| ToolError::InvalidParams(format!("{action}: {error}")))?;
    host.request(request)
        .await
        .map_err(|error| match error.code {
            ErrorCode::InvalidRequest | ErrorCode::NotFound => {
                ToolError::InvalidParams(error.message)
            }
            _ => ToolError::Host(format!(
                "ERROR: {action} didn't run\nReason: {}",
                error.message
            )),
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mcp::{
        action_params::ACTION_PARAMETERS,
        schemas::{ACTIONS, Scope},
    };

    #[test]
    fn the_catalog_and_the_host_actions_agree() {
        for spec in ACTIONS {
            assert_eq!(
                spec.scope == Scope::Host,
                is_host_action(spec.name),
                "{}",
                spec.name
            );
        }
        for name in HOST_ACTIONS_THAT_CHANGE {
            assert!(is_host_action(name));
        }
    }

    #[tokio::test]
    async fn every_advertised_parameter_is_one_the_helper_takes() {
        let sample = |parameter: &str| match parameter {
            "shares" | "disks" => json!(["x"]),
            "wake_disks" | "dry_run" => json!(true),
            "max_minutes" | "depth" | "limit" => json!(1),
            _ => json!("x"),
        };
        for HostAction { name: action, .. } in HOST_ACTIONS {
            let parameters = ACTION_PARAMETERS
                .iter()
                .find(|(name, _)| name == action)
                .map_or(&[][..], |(_, parameters)| *parameters);
            let mut arguments = json!({ "action": action });
            for parameter in parameters {
                arguments[*parameter] = sample(parameter);
            }
            // The arguments are fine, and there is no helper to send them to.
            let error = run(&HostClient::default(), action, &arguments).await;
            assert!(matches!(error, Err(ToolError::Host(_))), "{error:?}");
            for (field, value) in [
                ("path", json!("/etc")),
                ("op", json!("hello")),
                ("shares", json!("x")),
            ] {
                let mut arguments = arguments.clone();
                arguments[field] = value;
                let error = run(&HostClient::default(), action, &arguments).await;
                assert!(matches!(error, Err(ToolError::InvalidParams(_))), "{field}");
            }
        }
    }
}
