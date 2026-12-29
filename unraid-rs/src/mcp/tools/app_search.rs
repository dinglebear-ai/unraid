use serde_json::Value;

use super::ToolError;
use crate::apps::{Kind, Query};
use crate::mcp::AppState;

/// A result can take 1.5 KB, so this many fit under the response limit.
const MAX_RESULTS: usize = 20;
const MAX_QUERY_CHARS: usize = 200;

pub(super) async fn run(
    state: &AppState,
    query: &str,
    kind: Option<&str>,
    limit: Option<usize>,
    offset: Option<usize>,
) -> Result<Value, ToolError> {
    if !query.chars().any(char::is_alphanumeric) || query.chars().count() > MAX_QUERY_CHARS {
        return Err(ToolError::InvalidParams(format!(
            "\"query\" needs at least one letter or digit, and at most {MAX_QUERY_CHARS} characters."
        )));
    }
    let kind = kind
        .map(|text| {
            Kind::parse(text).ok_or_else(|| {
                ToolError::InvalidParams(format!(
                    "\"kind\" must be \"docker\" or \"plugin\", got {text:?}."
                ))
            })
        })
        .transpose()?;
    let results = state
        .service
        .app_search(Query {
            text: query,
            kind,
            limit: limit.unwrap_or(10).clamp(1, MAX_RESULTS),
            offset: offset.unwrap_or(0),
        })
        .await
        .map_err(|error| {
            ToolError::Upstream(format!(
                "ERROR: app_search failed\n\
                 Reason: {error}\n\
                 Hint: this server needs internet access to download the list. \
                 Your Unraid server isn't involved."
            ))
        })?;
    serde_json::to_value(results).map_err(|e| ToolError::Internal(e.into()))
}
