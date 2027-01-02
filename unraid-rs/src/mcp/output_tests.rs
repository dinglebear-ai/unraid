use super::*;
use crate::mcp::schemas::ACTIONS;

#[test]
fn all_actions_have_a_shape_and_atomic_schemas_only_advertise_their_action() {
    assert_eq!(SHAPES.as_object().unwrap().len(), ACTIONS.len());
    for action in ACTIONS {
        let schema = output_schema(&[action.name]);
        assert_eq!(
            schema["oneOf"][0]["properties"]["action"]["const"],
            action.name
        );
        assert_eq!(schema["oneOf"][0]["properties"]["result"]["type"], "object");
    }
    let schema = output_schema(&["docker", "status"]);
    assert_eq!(schema["oneOf"].as_array().unwrap().len(), 3);
    assert_eq!(
        schema["oneOf"][2]["properties"]["action"]["enum"],
        json!(["docker", "status"])
    );
}

#[test]
fn text_is_unchanged_and_structured_result_has_same_payload() {
    let original = json!({"docker": {"containers": {"items": [{"id": "fixture"}], "total": 1}}});
    let (text, structured) = serialize("docker", original.clone()).unwrap();
    assert_eq!(serde_json::from_str::<Value>(&text).unwrap(), original);
    assert_eq!(
        structured,
        json!({"action": "docker", "truncated": false, "result": original})
    );
}

#[test]
fn oversized_payload_does_not_escape_through_structured_content() {
    let original = json!({"logFile": {"content": "🦀".repeat(MAX_RESPONSE_BYTES)}});
    let (text, structured) = serialize("log_file", original).unwrap();
    assert!(text.contains("[TRUNCATED:"));
    assert_eq!(structured["result"], Value::Null);
    assert_eq!(structured["truncated"], true);
    assert!(structured.to_string().len() < 256);
}
