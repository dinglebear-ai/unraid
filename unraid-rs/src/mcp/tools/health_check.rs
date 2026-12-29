use serde_json::Value;

use super::{ToolError, classify_service_error};
use crate::mcp::server_selection::ServerContext;
use crate::mcp::tool_filter::{action_is_denied, action_is_enabled};

/// Run the health check, leaving out data whose own action an operator denied.
/// An allowlist that names only `health_check` still gets the full check.
pub(super) async fn run(server: ServerContext<'_>) -> Result<Value, ToolError> {
    let tools = &server.config.tools;
    let report = server
        .service
        .health_check(&|action| action_is_denied(tools, action))
        .await
        .map_err(|e| {
            server.counters.inc_upstream();
            server.counters.inc_upstream_err();
            classify_service_error(
                e,
                "health_check",
                server.identity,
                action_is_enabled(tools, "status"),
            )
        })?;
    for _ in 0..report.calls {
        server.counters.inc_upstream();
    }
    for _ in 0..report.failed_calls {
        server.counters.inc_upstream_err();
    }
    serde_json::to_value(report).map_err(|e| ToolError::Internal(e.into()))
}
