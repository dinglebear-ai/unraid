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
/// Longest list a person can be expected to check.
const MAX_LIST_ITEMS: usize = 50;
const HIDDEN_VALUE: &str = "(hidden, a secret was provided)";
/// Endings, not substrings: `tokenEndpoint` or `api_key_id` must stay visible.
const SECRET_KEY_ENDINGS: &[&str] = &[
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

    for name in required_parameter_names(action) {
        if arguments.get(*name).is_none_or(Value::is_null) {
            return Err(ErrorData::invalid_params(
                format!("\"{name}\" is required for action={action}."),
                None,
            ));
        }
    }

    for (name, items) in arguments
        .iter()
        .filter_map(|(name, value)| Some((name, value.as_array()?)))
    {
        let repeated = items
            .iter()
            .enumerate()
            .any(|(index, item)| items[..index].contains(item));
        if items.len() > MAX_LIST_ITEMS || repeated {
            return Err(ErrorData::invalid_params(
                format!(
                    "\"{name}\" must list at most {MAX_LIST_ITEMS} different values for action={action}, so that each one can be shown."
                ),
                None,
            ));
        }
    }

    check_arguments(action, arguments)?;
    let mut details = String::new();
    for (name, value) in arguments.iter().filter(|(name, _)| *name != "action") {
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

/// Reject unknown and mistyped arguments, which the dispatcher would leave out.
pub(super) fn check_arguments(
    action: &str,
    arguments: &Map<String, Value>,
) -> Result<(), ErrorData> {
    let definition = legacy_tool_definitions(&[action]);
    let properties = definition
        .first()
        .and_then(|tool| tool.pointer("/inputSchema/properties"))
        .and_then(Value::as_object);
    for (name, value) in arguments.iter().filter(|(name, _)| *name != "action") {
        let Some(schema) = properties.and_then(|known| known.get(name)) else {
            return Err(ErrorData::invalid_params(
                format!(
                    "{} is not a parameter of action={action}.",
                    visible_json(&Value::from(name.as_str()))
                ),
                None,
            ));
        };
        if !value.is_null() {
            let required = required_parameter_names(action).contains(&name.as_str());
            check_type(action, name, schema, value, required)?;
        }
    }
    Ok(())
}

fn check_type(
    action: &str,
    name: &str,
    schema: &Value,
    value: &Value,
    required: bool,
) -> Result<(), ErrorData> {
    let expected = schema.get("type").and_then(Value::as_str);
    let objects = schema.pointer("/items/type").and_then(Value::as_str) == Some("object");
    // An empty optional value clears a setting. An empty required one is a mistake.
    let valid = match expected {
        Some("string") => value
            .as_str()
            .is_some_and(|text| !(required && text.is_empty())),
        Some("boolean") => value.is_boolean(),
        // The Unraid API takes 32-bit integers.
        Some("integer") => value
            .as_i64()
            .is_some_and(|number| i32::try_from(number).is_ok()),
        Some("number") => value.is_number(),
        Some("object") => value.is_object(),
        Some("array") => value.as_array().is_some_and(|items| {
            !(required && items.is_empty())
                && items.iter().all(|item| {
                    if objects {
                        item.is_object()
                    } else {
                        item.is_string()
                    }
                })
        }),
        _ => false,
    };
    if valid {
        return Ok(());
    }
    let expected = match expected {
        Some("string") if required => "a non-empty string",
        Some("string") => "a string",
        Some("boolean") => "true or false",
        Some("integer") => "a 32-bit integer",
        Some("number") => "a number",
        Some("object") => "an object",
        Some("array") if objects => "an array of objects",
        Some("array") if required => "a non-empty array of strings",
        Some("array") => "an array of strings",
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
    // An empty value clears a secret, so it has to be visible.
    let given = match value {
        Value::Null | Value::Bool(_) => false,
        Value::String(text) => !text.is_empty(),
        Value::Number(_) => true,
        Value::Array(items) => !items.is_empty(),
        Value::Object(map) => !map.is_empty(),
    };
    if given
        && SECRET_KEY_ENDINGS
            .iter()
            .any(|ending| key.ends_with(ending))
    {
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
pub(super) fn visible_json(value: &Value) -> String {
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
            "objects" => json!([{"field": format!("value-{variant}")}]),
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
            let kind = |name: &str| match properties[name].pointer("/items/type") {
                Some(items) if items == "object" => "objects".to_owned(),
                _ => properties[name]["type"].as_str().unwrap().to_owned(),
            };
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
    fn only_secrets_are_hidden() {
        let shown = confirmation_details(
            "update_settings",
            &json!({"input": {"sso": {"tokenEndpoint": "https://idp.example", "clientSecret": "s3cret"}}}),
        )
        .unwrap();
        assert!(shown.contains("https://idp.example") && !shown.contains("s3cret"));
        let shown = confirmation_details(
            "update_settings",
            &json!({"input": {"clientSecret": "", "requireToken": false}}),
        )
        .unwrap();
        assert!(!shown.contains(HIDDEN_VALUE), "{shown}");
        let shown = confirmation_details(
            "api_key_add_role",
            &json!({"api_key_id": "srv:key-1", "role": "ADMIN"}),
        )
        .unwrap();
        assert!(shown.contains("srv:key-1"));
    }

    #[test]
    fn an_empty_optional_value_is_allowed_because_it_clears_a_setting() {
        let shown = confirmation_details(
            "api_key_update",
            &json!({"id": "srv:key-1", "description": "", "roles": []}),
        )
        .unwrap();
        assert!(shown.contains("roles: []"));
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
                json!({"action": "api_key_delete", "ids": ["a", "b", "a"]}),
                "different values",
            ),
            (
                json!({"action": "api_key_delete", "ids": (0..=MAX_LIST_ITEMS).map(|id| id.to_string()).collect::<Vec<_>>()}),
                "at most 50",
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
