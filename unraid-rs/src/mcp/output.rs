//! MCP response envelopes preserve the existing JSON text content and expose an
//! action-discriminated, machine-readable result. Shapes are based on the
//! serialized GraphQL response fragments and local response builders. Optional
//! inner fields and additional properties accommodate older Unraid API versions.
use std::sync::LazyLock;

use serde_json::{Value, json};

use crate::token_limit::{MAX_RESPONSE_BYTES, truncate_if_needed};

static SHAPES: LazyLock<Value> = LazyLock::new(|| {
    serde_json::from_str(include_str!("output_shapes.json")).expect("valid output shape catalog")
});

pub(super) fn output_schema(actions: &[&str]) -> Value {
    let success = actions
        .iter()
        .map(|action| {
            json!({
                "properties": {
                    "action": {"const": action},
                    "truncated": {"const": false},
                    "result": SHAPES.get(action).expect("catalog covers each enabled action"),
                },
                "required": ["action", "truncated", "result"],
            })
        })
        .collect::<Vec<_>>();
    let mut variants = success;
    variants.push(json!({
        "properties": {
            "action": {"enum": actions},
            "truncated": {"const": true},
            "result": {"type": "null"},
            "original_bytes": {"type": "integer", "minimum": 0},
            "limit_bytes": {"const": MAX_RESPONSE_BYTES},
        },
        "required": ["action", "truncated", "result", "original_bytes", "limit_bytes"],
    }));
    let result = if let [action] = actions {
        json!({"anyOf": [SHAPES.get(action).expect("known action"), {"type": "null"}]})
    } else {
        json!({"type": ["object", "null"]})
    };
    json!({
        "type": "object",
        "properties": {
            "action": {"enum": actions},
            "result": result,
            "truncated": {"type": "boolean"},
            "original_bytes": {"type": "integer"},
            "limit_bytes": {"type": "integer"},
        },
        "required": ["action", "result", "truncated"],
        "description": "The selected action and its existing response payload; truncated responses have no complete result.",
        "oneOf": variants,
    })
}

/// Return the same text as before, plus a complete result or a bounded marker.
pub(super) fn serialize(action: &str, result: Value) -> anyhow::Result<(String, Value)> {
    let text = serde_json::to_string_pretty(&result)?;
    let bytes = text.len();
    let structured = if bytes > MAX_RESPONSE_BYTES {
        json!({
            "action": action, "truncated": true, "result": null,
            "original_bytes": bytes, "limit_bytes": MAX_RESPONSE_BYTES,
        })
    } else {
        json!({"action": action, "truncated": false, "result": result})
    };
    Ok((truncate_if_needed(text), structured))
}

#[cfg(test)]
#[path = "output_tests.rs"]
mod tests;
