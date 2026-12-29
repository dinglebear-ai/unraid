use serde_json::Value;

use super::{ToolError, classify_service_error};
use crate::mcp::AppState;
use crate::mcp::tool_filter::{action_is_denied, action_is_enabled};

/// Run the health check, leaving out data whose own action an operator denied.
/// An allowlist that names only `health_check` still gets the full check.
pub(super) async fn run(state: &AppState) -> Result<Value, ToolError> {
    let tools = &state.config.tools;
    let report = state
        .service
        .health_check(&|action| action_is_denied(tools, action))
        .await
        .map_err(|e| {
            state.counters.inc_upstream();
            state.counters.inc_upstream_err();
            classify_service_error(e, "health_check", action_is_enabled(tools, "status"))
        })?;
    for _ in 0..report.calls {
        state.counters.inc_upstream();
    }
    for _ in 0..report.failed_calls {
        state.counters.inc_upstream_err();
    }
    serde_json::to_value(report).map_err(|e| ToolError::Internal(e.into()))
}
