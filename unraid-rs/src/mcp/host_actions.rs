//! Actions that the host helper runs, not the Unraid API.
//!
//! They appear in the tool list only for a caller who can use them right now:
//! signed in with the `unraid:host` scope, on a box whose owner has switched
//! them on. Everyone else finds out from `status` why they are missing. A box
//! paired over SSH isn't asked first, so there the call itself may be refused.

use lab_auth::AuthContext;
use serde::Deserialize;
use serde_json::{Map, Value, json};
use tokio::task::JoinSet;

use crate::host::{
    client::HostClient,
    protocol::{ErrorCode, Features, HostError, HostRequest},
};
use crate::servers::UnraidServers;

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
    HostAction {
        name: "security_check",
        operation: "security_check",
        is_on: |features| features.security_check,
    },
    HostAction {
        name: "mover_status",
        operation: "mover_status",
        is_on: |features| features.mover,
    },
    HostAction {
        name: "mover_start",
        operation: "mover_start",
        is_on: |features| features.mover,
    },
    HostAction {
        name: "mover_stop",
        operation: "mover_stop",
        is_on: |features| features.mover,
    },
    HostAction {
        name: "smart_report",
        operation: "smart_report",
        is_on: |features| features.smart,
    },
    HostAction {
        name: "smart_test",
        operation: "smart_test",
        is_on: |features| features.smart,
    },
    HostAction {
        name: "smart_test_stop",
        operation: "smart_test_stop",
        is_on: |features| features.smart,
    },
    HostAction {
        name: "snapshot_list",
        operation: "snapshot_list",
        is_on: |features| features.snapshots,
    },
    HostAction {
        name: "snapshot_take",
        operation: "snapshot_take",
        is_on: |features| features.snapshots,
    },
    HostAction {
        name: "snapshot_delete",
        operation: "snapshot_delete",
        is_on: |features| features.snapshots,
    },
    HostAction {
        name: "app_backups",
        operation: "app_backups",
        is_on: |features| features.backups,
    },
    HostAction {
        name: "app_backup",
        operation: "app_backup",
        is_on: |features| features.backups,
    },
    HostAction {
        name: "app_backup_check",
        operation: "app_backup_check",
        is_on: |features| features.backups,
    },
    HostAction {
        name: "app_restore",
        operation: "app_restore",
        is_on: |features| features.backups,
    },
    HostAction {
        name: "task_status",
        operation: "task_status",
        is_on: |features| features.backups || features.cleanup,
    },
    HostAction {
        name: "task_cancel",
        operation: "task_cancel",
        is_on: |features| features.backups || features.cleanup,
    },
    HostAction {
        name: "cleanup_find",
        operation: "cleanup_find",
        is_on: |features| features.cleanup,
    },
    HostAction {
        name: "cleanup_set_aside",
        operation: "cleanup_set_aside",
        is_on: |features| features.cleanup,
    },
    HostAction {
        name: "cleanup_put_back",
        operation: "cleanup_put_back",
        is_on: |features| features.cleanup,
    },
    HostAction {
        name: "cleanup_delete",
        operation: "cleanup_delete",
        is_on: |features| features.cleanup,
    },
    HostAction {
        name: "script_list",
        operation: "script_list",
        is_on: |features| features.user_scripts,
    },
    HostAction {
        name: "script_run",
        operation: "script_run",
        is_on: |features| features.user_scripts,
    },
    HostAction {
        name: "script_log",
        operation: "script_log",
        is_on: |features| features.user_scripts,
    },
    HostAction {
        name: "share_create",
        operation: "share_create",
        is_on: |features| features.create_shares,
    },
];

/// Host actions that change something, if only what a scan is doing.
pub(super) const HOST_ACTIONS_THAT_CHANGE: &[&str] = &[
    "disk_usage_cancel",
    "mover_start",
    "mover_stop",
    "smart_test",
    "smart_test_stop",
    "snapshot_take",
    "snapshot_delete",
    "app_backup",
    "app_backup_check",
    "app_restore",
    "task_cancel",
    "cleanup_set_aside",
    "cleanup_put_back",
    "cleanup_delete",
    "script_run",
    "share_create",
];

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
        state.servers = state
            .servers
            .map_hosts(|server| server.service.host().for_caller(&auth.sub));
    }
    state
}

/// The enabled actions this caller can use at the moment.
pub(super) async fn usable_action_names(state: &AppState) -> Vec<&'static str> {
    let mut names = enabled_action_names(&state.config.tools);
    if names.iter().any(|name| is_host_action(name)) {
        let off = switched_off(&state.servers).await;
        names.retain(|name| !off.contains(name));
    }
    names
}

/// A paired box counts as having everything on. Asking it would put an SSH login
/// in front of every tool list, and a call for something it has off says so.
async fn switched_off(servers: &UnraidServers) -> Vec<&'static str> {
    let mut hosts = servers.iter().map(|server| server.service.host());
    if hosts
        .clone()
        .any(|host| host.is_remote() && host.caller().is_ok())
    {
        return Vec::new();
    }
    // The rest all share the helper on this box.
    match hosts.next().filter(|host| host.has_caller()) {
        Some(host) => off_with(&host.availability().await.features()),
        None => off_with(&Features::default()),
    }
}

fn off_with(features: &Features) -> Vec<&'static str> {
    HOST_ACTIONS
        .iter()
        .filter(|host| !(host.is_on)(features))
        .map(|host| host.name)
        .collect()
}

/// What `status` says about the helper, to anyone who can read: one entry, or one
/// for each server when they don't all share the helper on this box.
pub(super) async fn status(servers: &UnraidServers) -> Value {
    let mut hosts = servers.iter().map(|server| server.service.host());
    let remote = hosts.clone().any(HostClient::is_remote);
    if let Some(host) = hosts
        .next()
        .filter(|_| servers.iter().len() == 1 || !remote)
    {
        return status_of(host).await;
    }
    let mut checks = JoinSet::new();
    for server in servers.iter() {
        let name = server.identity.name().unwrap_or_default().to_owned();
        let host = server.service.host().clone();
        checks.spawn(async move { (name, status_of(&host).await) });
    }
    let entries: Map<String, Value> = checks.join_all().await.into_iter().collect();
    json!({ "servers": entries })
}

async fn status_of(host: &HostClient) -> Value {
    let availability = host.availability().await;
    availability.status(&off_with(&availability.features()))
}

/// Turn the action's arguments into a request. Unknown and mistyped arguments are
/// refused, so a filter with a typo can't widen a scan.
pub(super) fn parse(action: &str, arguments: &Value) -> Result<HostRequest, ToolError> {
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
    HostRequest::deserialize(Value::Object(fields))
        .map_err(|error| ToolError::InvalidParams(format!("{action}: {error}")))
}

pub(super) fn failed(action: &str, error: HostError) -> ToolError {
    match error.code {
        ErrorCode::InvalidRequest | ErrorCode::NotFound => ToolError::InvalidParams(error.message),
        _ => ToolError::Host(format!(
            "ERROR: {action} didn't run\nReason: {}",
            error.message
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mcp::{
        action_params::{ACTION_PARAMETERS, required_parameter_names},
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

    #[test]
    fn every_advertised_parameter_is_one_the_helper_takes() {
        let sample = |parameter: &str| match parameter {
            "shares" | "disks" => json!(["x"]),
            "wake_disks" | "dry_run" | "wake_disk" | "long" => json!(true),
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
            assert!(parse(action, &arguments).is_ok(), "{action}");
            for parameter in parameters {
                let mut fewer = arguments.clone();
                fewer.as_object_mut().unwrap().remove(*parameter);
                assert_eq!(
                    parse(action, &fewer).is_err(),
                    required_parameter_names(action).contains(parameter),
                    "{action} without {parameter}"
                );
            }
            for (field, value) in [
                ("path", json!("/etc")),
                ("op", json!("hello")),
                ("shares", json!("x")),
            ] {
                let mut arguments = arguments.clone();
                arguments[field] = value;
                let error = parse(action, &arguments);
                assert!(matches!(error, Err(ToolError::InvalidParams(_))), "{field}");
            }
        }
    }
}
