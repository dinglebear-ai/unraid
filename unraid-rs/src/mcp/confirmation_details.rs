//! What a confirmation form says about the arguments of a destructive call.
//!
//! A person can only approve what the form shows. So every argument that would be
//! sent is listed, and a call whose arguments cannot be shown exactly as they will
//! run is rejected before anyone is asked.

use rmcp::ErrorData;
use serde_json::{Map, Value};

use super::{action_params::required_parameter_names, schemas::legacy_tool_definitions};

/// Longest argument list a form may carry. Longer calls are rejected, because a
/// shortened list could hide the part that matters.
const MAX_DETAILS_CHARS: usize = 4_000;
const HIDDEN_VALUE: &str = "(hidden, a secret was provided)";
const SECRET_KEY_PARTS: &[&str] = &[
    "password",
    "passphrase",
    "keyfile",
    "secret",
    "token",
    "apikey",
];

/// Check the arguments of a destructive action and list them for the form.
///
/// Rejects missing, unknown and mistyped arguments. The dispatcher drops some of
/// those silently, which would let the form and the executed call differ.
pub(super) fn confirmation_details(action: &str, arguments: &Value) -> Result<String, ErrorData> {
    let empty = Map::new();
    let arguments = arguments.as_object().unwrap_or(&empty);
    let definition = legacy_tool_definitions(&[action]);
    let properties = definition
        .first()
        .and_then(|tool| tool.pointer("/inputSchema/properties"))
        .and_then(Value::as_object)
        .unwrap_or(&empty);

    for name in required_parameter_names(action) {
        if arguments.get(*name).is_none_or(Value::is_null) {
            return Err(ErrorData::invalid_params(
                format!("\"{name}\" is required for action={action}."),
                None,
            ));
        }
    }

    let mut details = String::new();
    for (name, value) in arguments.iter().filter(|(name, _)| *name != "action") {
        let Some(schema) = properties.get(name) else {
            return Err(ErrorData::invalid_params(
                format!(
                    "{} is not a parameter of action={action}.",
                    visible_json(&Value::from(name.as_str()))
                ),
                None,
            ));
        };
        if !value.is_null() {
            check_type(action, name, schema, value)?;
        }
        details.push_str(&format!("\n- {name}: {}", shown_value(name, value)));
    }
    if details.chars().count() > MAX_DETAILS_CHARS {
        return Err(ErrorData::invalid_params(
            format!(
                "The arguments for action={action} are too long to show in a confirmation. Split the call into smaller ones."
            ),
            None,
        ));
    }
    Ok(details)
}

fn check_type(action: &str, name: &str, schema: &Value, value: &Value) -> Result<(), ErrorData> {
    let expected = schema.get("type").and_then(Value::as_str);
    let valid = match expected {
        Some("string") => value.as_str().is_some_and(|text| !text.is_empty()),
        Some("boolean") => value.is_boolean(),
        // The Unraid API takes 32-bit integers.
        Some("integer") => value
            .as_i64()
            .is_some_and(|number| i32::try_from(number).is_ok()),
        Some("object") => value.is_object(),
        Some("array") => value
            .as_array()
            .is_some_and(|items| !items.is_empty() && items.iter().all(Value::is_string)),
        _ => false,
    };
    if valid {
        return Ok(());
    }
    let expected = match expected {
        Some("string") => "a non-empty string",
        Some("boolean") => "true or false",
        Some("integer") => "a 32-bit integer",
        Some("object") => "an object",
        Some("array") => "a non-empty array of strings",
        _ => "a supported value",
    };
    Err(ErrorData::invalid_params(
        format!("\"{name}\" must be {expected} for action={action}."),
        None,
    ))
}

fn shown_value(name: &str, value: &Value) -> String {
    visible_json(&hide_secrets(name, value))
}

fn hide_secrets(name: &str, value: &Value) -> Value {
    let key = name.to_lowercase().replace(['_', '-'], "");
    if !value.is_null() && SECRET_KEY_PARTS.iter().any(|part| key.contains(part)) {
        return Value::from(HIDDEN_VALUE);
    }
    match value {
        Value::Object(map) => map
            .iter()
            .map(|(key, value)| (key.clone(), hide_secrets(key, value)))
            .collect::<Map<_, _>>()
            .into(),
        Value::Array(items) => items.iter().map(|item| hide_secrets("", item)).collect(),
        other => other.clone(),
    }
}

/// JSON on one line, with characters escaped that would be invisible or would
/// reorder the text around them.
fn visible_json(value: &Value) -> String {
    let mut shown = String::new();
    for character in value.to_string().chars() {
        if is_deceptive(character) {
            shown.push_str(&format!("\\u{{{:x}}}", u32::from(character)));
        } else {
            shown.push(character);
        }
    }
    shown
}

fn is_deceptive(character: char) -> bool {
    character.is_control()
        || matches!(
            u32::from(character),
            0x00AD
                | 0x034F
                | 0x061C
                | 0x115F..=0x1160
                | 0x17B4..=0x17B5
                | 0x180B..=0x180F
                | 0x200B..=0x200F
                | 0x2028..=0x202E
                | 0x2060..=0x206F
                | 0x3164
                | 0xFE00..=0xFE0F
                | 0xFEFF
                | 0xFFA0
                | 0xFFF0..=0xFFFB
                | 0xE0000..=0xE0FFF
        )
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::mcp::{action_params::ACTION_PARAMETERS, elicitation::DESTRUCTIVE_ACTIONS};

    fn sample(kind: &str, variant: usize) -> Value {
        match kind {
            "string" => json!(format!("value-{variant}")),
            "boolean" => json!(variant == 0),
            "integer" => json!(variant + 1),
            "object" => json!({"field": format!("value-{variant}")}),
            "array" => json!([format!("value-{variant}")]),
            other => panic!("no sample for type {other}"),
        }
    }

    #[test]
    fn every_argument_of_every_destructive_action_is_shown() {
        for action in DESTRUCTIVE_ACTIONS {
            let definition = legacy_tool_definitions(&[action]);
            let properties = definition[0]["inputSchema"]["properties"].clone();
            let names = ACTION_PARAMETERS
                .iter()
                .find(|(candidate, _)| candidate == action)
                .map_or(&[][..], |(_, names)| *names);
            let kind = |name: &str| properties[name]["type"].as_str().unwrap().to_owned();
            let mut arguments = json!({"action": action});
            for name in names {
                arguments[*name] = sample(&kind(name), 0);
            }
            let before = confirmation_details(action, &arguments).unwrap();
            for name in names {
                assert!(before.contains(&format!("\n- {name}: ")), "{action}.{name}");
                let mut changed = arguments.clone();
                changed[*name] = sample(&kind(name), 1);
                let after = confirmation_details(action, &changed).unwrap();
                let secret = after.contains(&format!("{name}: \"{HIDDEN_VALUE}\""));
                assert!(
                    before != after || secret,
                    "{action}.{name} can change without the form changing"
                );
            }
        }
    }

    #[test]
    fn secrets_are_hidden_at_any_depth() {
        let shown = confirmation_details(
            "connect_sign_in",
            &json!({"action": "connect_sign_in", "api_key": "s3cret", "user_info": {"email": "a@example.com", "idToken": "s3cret"}}),
        )
        .unwrap();
        assert!(shown.contains("a@example.com"));
        assert!(!shown.contains("s3cret"), "{shown}");
    }

    #[test]
    fn calls_that_cannot_be_shown_as_they_run_are_rejected() {
        for (arguments, reason) in [
            (json!({"action": "vm_reset"}), "\"id\" is required"),
            (
                json!({"action": "vm_reset", "id": null}),
                "\"id\" is required",
            ),
            (json!({"action": "vm_reset", "id": ""}), "non-empty string"),
            (json!({"action": "vm_reset", "id": 7}), "non-empty string"),
            (
                json!({"action": "rclone_delete_r_clone_remote", "name": "a", "remote_name": "b"}),
                "is not a parameter",
            ),
            (
                json!({"action": "update_ssh_settings", "enabled": true, "port": 4_294_967_318_u64}),
                "32-bit integer",
            ),
            (
                json!({"action": "api_key_delete", "ids": ["a", 7]}),
                "array of strings",
            ),
            (
                json!({"action": "vm_reset", "id": "x".repeat(MAX_DETAILS_CHARS)}),
                "too long",
            ),
        ] {
            let action = arguments["action"].as_str().unwrap().to_owned();
            let error = confirmation_details(&action, &arguments).unwrap_err();
            assert!(
                error.message.contains(reason),
                "{arguments}: {}",
                error.message
            );
        }
    }

    #[test]
    fn deceptive_characters_are_escaped() {
        let shown = confirmation_details(
            "vm_reset",
            &json!({"id": "vm-1\nDry run only\u{202e}\u{2028}\u{200b}"}),
        )
        .unwrap();
        assert_eq!(
            shown,
            "\n- id: \"vm-1\\nDry run only\\u{202e}\\u{2028}\\u{200b}\""
        );
    }
}
