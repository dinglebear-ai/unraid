use serde_json::Value;

use super::{ToolError, classify_service_error};
use crate::{
    health::NotChecked,
    host::protocol::{ErrorCode, HostRequest},
    mcp::{
        server_selection::ServerContext,
        tool_filter::{action_is_denied, action_is_enabled},
    },
    upgrade::{self, BoxFacts, Installed, UpgradeError},
};

/// Gather what Unraid's API and the host helper know, then compare it with what
/// Unraid publishes. Only the version is a must. Other gaps are named.
pub(super) async fn run(
    server: ServerContext<'_>,
    target: Option<&str>,
) -> Result<Value, ToolError> {
    let tools = &server.config.tools;
    let failed = |error| {
        server.counters.inc_upstream_err();
        classify_service_error(
            error,
            "upgrade_check",
            server.identity,
            action_is_enabled(tools, "status"),
        )
    };
    server.counters.inc_upstream();
    let info = server.service.info().await.map_err(failed)?;
    let version = info["info"]["versions"]["core"]["unraid"]
        .as_str()
        .filter(|version| !version.is_empty())
        .ok_or_else(|| {
            ToolError::Upstream(
                "ERROR: upgrade_check failed\nReason: the Unraid API didn't say which version it runs"
                    .to_owned(),
            )
        })?;
    let mut installed = Installed {
        version: version.to_owned(),
        ..Installed::default()
    };
    let mut skip = |what: &str, reason: String| {
        installed.not_checked.push(NotChecked {
            what: what.to_owned(),
            reason,
        });
    };

    const PLUGINS: &str = "installed plugins";
    const DISKS: &str = "disabled disks and ReiserFS";
    let off = |action: &str| {
        action_is_denied(tools, action).then(|| format!("this server's settings turn off {action}"))
    };
    if let Some(reason) = off("installed_unraid_plugins") {
        skip(PLUGINS, reason);
    } else {
        server.counters.inc_upstream();
        match server.service.installed_unraid_plugins().await {
            Ok(answer) => {
                installed.plugins = answer["installedUnraidPlugins"].as_array().map(|names| {
                    names
                        .iter()
                        .filter_map(Value::as_str)
                        .map(|name| name.trim_end_matches(".plg").to_owned())
                        .collect()
                });
            }
            Err(error) => skip(PLUGINS, failed(error).to_string()),
        }
        if installed.plugins.as_ref().is_some_and(Vec::is_empty) {
            skip(
                PLUGINS,
                "the Unraid API listed none, which it also does when it can't read them".to_owned(),
            );
        }
    }
    if let Some(reason) = off("array") {
        skip(DISKS, reason);
    } else {
        server.counters.inc_upstream();
        match server.service.array().await {
            Ok(answer) => {
                let disks = ["parities", "disks", "caches"]
                    .iter()
                    .filter_map(|kind| answer["array"][kind].as_array())
                    .flatten();
                for disk in disks {
                    let text = |key: &str| disk[key].as_str().unwrap_or_default();
                    let name = text("name");
                    let trouble = match text("status") {
                        "DISK_DSBL" | "DISK_DSBL_NEW" => "disabled",
                        "DISK_INVALID" => "being rebuilt",
                        "DISK_WRONG" => "not the disk that belongs there",
                        "DISK_NP_MISSING" => "missing",
                        // An unused parity slot has this too, with no disk in it.
                        "DISK_NP_DSBL" if !text("device").is_empty() => "disabled and missing",
                        _ => "",
                    };
                    if !trouble.is_empty() {
                        installed
                            .disks_in_trouble
                            .push(format!("{name} ({trouble})"));
                    }
                    if text("fsType").to_ascii_lowercase().contains("reiserfs") {
                        installed.reiserfs_disks.push(name.to_owned());
                    }
                }
            }
            Err(error) => skip(DISKS, failed(error).to_string()),
        }
    }
    match facts(server).await {
        Ok(facts) => installed.facts = Some(facts),
        Err(reason) => skip(
            "the plugins' own version limits, space on the boot drive, and your changes to its start-up and driver files",
            reason,
        ),
    }

    let report = upgrade::check(server.apps, installed, target)
        .await
        .map_err(|error| match error {
            UpgradeError::Target(message) => ToolError::InvalidParams(message),
            UpgradeError::Public(error) => ToolError::Upstream(format!(
                "ERROR: upgrade_check failed\n\
                 Reason: couldn't read Unraid's list of releases: {error}\n\
                 Hint: this server needs internet access for that."
            )),
        })?;
    serde_json::to_value(report).map_err(|error| ToolError::Internal(error.into()))
}

/// Why there are none is for the person to read, since they can change it.
async fn facts(server: ServerContext<'_>) -> Result<BoxFacts, String> {
    let helper = server.service.host();
    helper.caller().map_err(|error| error.message)?;
    server.counters.inc_upstream();
    let boxes = server.service.box_ids().await.map_err(|_| {
        server.counters.inc_upstream_err();
        "the Unraid API didn't say which box this is".to_owned()
    })?;
    let answer = helper
        .request(HostRequest::UpgradeFacts {}, boxes)
        .await
        .map_err(|error| match error.code {
            // This request never varies, so a helper that refuses it doesn't know it.
            ErrorCode::InvalidRequest => "the host helper is older than this server. Update the \
                                          Unraid MCP plugin on that box"
                .to_owned(),
            _ => error.message,
        })?;
    serde_json::from_value(answer)
        .map_err(|_| "the host helper's answer couldn't be read".to_owned())
}
