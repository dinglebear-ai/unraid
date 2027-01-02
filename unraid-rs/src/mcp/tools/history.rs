use std::sync::Arc;

use serde_json::Value;

use super::ToolError;
use crate::{
    history::{History, key},
    mcp::{server_selection::ServerContext, tool_filter::action_is_denied},
};

fn history(server: ServerContext<'_>) -> Result<&Arc<History>, ToolError> {
    server.history.ok_or_else(|| {
        ToolError::InvalidParams(
            "This server keeps no history, or couldn't open its file, which its log would say. \
             Its owner can turn history on with Keep history in \
             Settings > Unraid MCP, or UNRAID_RMCP_HISTORY=true. It starts from then. It needs the \
             HTTP server, not stdio."
                .to_owned(),
        )
    })
}

fn within(name: &str, given: Option<usize>, default: i64, most: i64) -> Result<i64, ToolError> {
    let value = given.map_or(default, |given| i64::try_from(given).unwrap_or(i64::MAX));
    if (1..=most).contains(&value) {
        Ok(value)
    } else {
        Err(ToolError::InvalidParams(format!(
            "\"{name}\" must be from 1 to {most}."
        )))
    }
}

pub(super) async fn metrics(
    server: ServerContext<'_>,
    metric: Option<String>,
    hours: Option<usize>,
) -> Result<Value, ToolError> {
    let history = history(server)?;
    let hours = within(
        "hours",
        hours,
        24,
        crate::history::metrics::KEEP_HOURS / 3600,
    )?;
    let now = chrono::Utc::now().timestamp();
    let answer = history
        .metrics(
            key(server.identity),
            metric.unwrap_or_default(),
            hours,
            now,
            &|action| action_is_denied(&server.config.tools, action),
        )
        .await?;
    serde_json::to_value(answer).map_err(|error| ToolError::Internal(error.into()))
}

pub(super) async fn changes(
    server: ServerContext<'_>,
    days: Option<usize>,
) -> Result<Value, ToolError> {
    let history = history(server)?;
    let days = within("days", days, 7, 365)?;
    let answer = history
        .changes(
            key(server.identity),
            days,
            chrono::Utc::now().timestamp(),
            server.service.host().caller().is_ok(),
            &|action| action_is_denied(&server.config.tools, action),
        )
        .await?;
    serde_json::to_value(answer).map_err(|error| ToolError::Internal(error.into()))
}
