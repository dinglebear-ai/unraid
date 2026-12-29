//! Destructive confirmations and API key secrets against a scenario upstream.
//!
//! `auth_modes.rs` covers the confirmation protocol itself. These tests cover
//! what reaches Unraid before an approval, and what the form tells the person.

use std::collections::BTreeSet;

use axum::{
    body::{Body, to_bytes},
    http::{Request, header},
};
use serde_json::{Value, json};
use tower::ServiceExt;
use unraid_rmcp::{
    mcp::router,
    mock::{SCENARIOS, Scenario},
    testing::{execute_tool, mutation_action_calls, state_with_upstream},
};
use wiremock::{Mock, MockServer, Respond, ResponseTemplate, matchers::method};

struct Upstream(Scenario);

impl Respond for Upstream {
    fn respond(&self, request: &wiremock::Request) -> ResponseTemplate {
        ResponseTemplate::new(200).set_body_json(self.0.respond(&query(request)))
    }
}

fn query(request: &wiremock::Request) -> String {
    let body: Value = serde_json::from_slice(&request.body).unwrap();
    body["query"].as_str().unwrap().to_owned()
}

async fn upstream() -> MockServer {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(Upstream(Scenario::load(SCENARIOS[0]).unwrap()))
        .mount(&server)
        .await;
    server
}

/// Mutations Unraid received since the last call.
async fn mutations(server: &MockServer) -> Vec<String> {
    let sent = server.received_requests().await.unwrap();
    server.reset().await;
    Mock::given(method("POST"))
        .respond_with(Upstream(Scenario::load(SCENARIOS[0]).unwrap()))
        .mount(server)
        .await;
    sent.iter()
        .map(query)
        .filter(|query| query.trim_start().starts_with("mutation"))
        .collect()
}

async fn call(app: &axum::Router, arguments: Value, retry: Value) -> Value {
    let mut params = json!({
        "_meta": {
            "io.modelcontextprotocol/protocolVersion": "2026-07-28",
            "io.modelcontextprotocol/clientCapabilities": {"elicitation": {"form": {}}},
        },
        "name": "unraid",
        "arguments": arguments,
    });
    if let Some(retry) = retry.as_object() {
        params.as_object_mut().unwrap().extend(retry.clone());
    }
    let body = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": params});
    let request = Request::post("/mcp")
        .header(header::HOST, "localhost:3100")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::ACCEPT, "application/json, text/event-stream")
        .header("mcp-protocol-version", "2026-07-28")
        .header("mcp-method", "tools/call")
        .header("mcp-name", "unraid")
        .body(Body::from(body.to_string()))
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    serde_json::from_slice(&bytes).unwrap()
}

fn form(response: &Value) -> &str {
    response["result"]["inputRequests"]["confirmation"]["params"]["message"]
        .as_str()
        .unwrap_or_else(|| panic!("expected a form, got: {response}"))
}

fn approve(response: &Value) -> Value {
    json!({
        "requestState": response["result"]["requestState"],
        "inputResponses": {"confirmation": {"action": "accept", "content": {"confirmed": true}}},
    })
}

/// Every write either asks first and sends nothing, or is an ordinary write. The
/// list is spelled out so an action cannot lose its prompt unnoticed.
#[tokio::test]
async fn no_destructive_action_reaches_unraid_before_approval() {
    let server = upstream().await;
    let app = router(state_with_upstream(&server.uri()));
    let mut asked = BTreeSet::new();
    for (action, mut arguments) in mutation_action_calls() {
        if action == "array_set_state" {
            arguments["desired_state"] = json!("STOP");
        }
        let response = call(&app, arguments.clone(), Value::Null).await;
        let sent = mutations(&server).await;
        if response["result"]["resultType"] != "input_required" {
            continue;
        }
        assert!(
            sent.is_empty(),
            "{action} reached Unraid unapproved: {sent:?}"
        );
        asked.insert(action);
        call(&app, arguments, approve(&response)).await;
        assert_eq!(
            mutations(&server).await.len(),
            1,
            "{action} must run once after approval"
        );
    }
    let expected = BTreeSet::from([
        "add_plugin",
        "api_key_add_role",
        "api_key_create",
        "api_key_delete",
        "api_key_update",
        "array_clear_array_disk_statistics",
        "array_remove_disk_from_array",
        "array_set_state",
        "array_unmount_array_disk",
        "configure_ups",
        "connect_sign_in",
        "connect_sign_out",
        "delete_archived_notifications",
        "docker_delete_entries",
        "docker_remove_container",
        "enable_dynamic_remote_access",
        "initiate_flash_backup",
        "onboarding_create_internal_boot_pool",
        "onboarding_reset_onboarding",
        "rclone_delete_r_clone_remote",
        "remove_plugin",
        "reset_docker_template_mappings",
        "setup_remote_access",
        "unraid_plugins_install_language",
        "unraid_plugins_install_plugin",
        "update_api_settings",
        "update_server_identity",
        "update_settings",
        "update_ssh_settings",
        "update_system_time",
        "vm_force_stop",
        "vm_reset",
        "vm_stop",
    ]);
    assert_eq!(asked, expected);
}

#[tokio::test]
async fn the_form_names_what_an_id_points_at() {
    let server = upstream().await;
    let app = router(state_with_upstream(&server.uri()));
    for (arguments, expected) in [
        (
            json!({"action": "docker_remove_container", "id": "a1b2c3d4e5f6"}),
            "container \"plex\"",
        ),
        (
            json!({"action": "vm_reset", "id": "vm-win11"}),
            "VM \"Windows 11\"",
        ),
        (
            json!({"action": "array_unmount_array_disk", "id": "disk-1"}),
            "disk \"disk1\"",
        ),
        (
            json!({"action": "api_key_delete", "ids": ["abc123:key-001", "abc123:key-002"]}),
            "API key \"homelab-readonly\"\n- API key \"automation-admin\"",
        ),
        (
            json!({"action": "docker_delete_entries", "entry_ids": ["folder-1"]}),
            "Docker page entry \"Media\"",
        ),
        (
            json!({"action": "vm_reset", "id": "gone"}),
            "unknown VM: the server lists no clear match for \"gone\"",
        ),
    ] {
        let response = call(&app, arguments, Value::Null).await;
        let message = form(&response);
        assert!(
            message.contains(expected),
            "wanted {expected:?} in: {message}"
        );
    }
}

#[tokio::test]
async fn the_form_still_appears_when_names_cannot_be_looked_up() {
    let app = router(state_with_upstream("http://127.0.0.1:1/graphql"));
    let arguments = json!({"action": "vm_reset", "id": "vm-win11"});
    let response = call(&app, arguments, Value::Null).await;
    let message = form(&response);
    assert!(
        message.contains("VM name unknown") && message.contains("vm-win11"),
        "{message}"
    );
}

/// No lookup asks Unraid for a key's secret, and only a new key returns one.
#[tokio::test]
async fn api_key_secrets_are_returned_only_for_a_new_key() {
    let server = upstream().await;
    let state = state_with_upstream(&server.uri());
    for arguments in [
        json!({"action": "api_keys"}),
        json!({"action": "api_key", "id": "abc123:key-001"}),
        json!({"action": "api_key_update", "id": "abc123:key-001", "name": "renamed"}),
    ] {
        let result = execute_tool(&state, "unraid", arguments.clone())
            .await
            .unwrap();
        assert!(
            !result.to_string().contains("\"key\":"),
            "{arguments}: {result}"
        );
    }
    for request in server.received_requests().await.unwrap() {
        let query = query(&request);
        assert!(
            !query.split_whitespace().any(|word| word == "key"),
            "a lookup selected the secret: {query}"
        );
    }

    let create = json!({"action": "api_key_create", "name": "ci-bot", "roles": ["VIEWER"]});
    let created = execute_tool(&state, "unraid", create.clone())
        .await
        .unwrap();
    assert!(created["apiKey"]["create"]["key"].is_string());

    // Unraid returns the existing key when the name is taken.
    let mut taken = Scenario::load(SCENARIOS[0]).unwrap();
    let existing = taken.payload("api_key_create").unwrap()["apiKey"]["create"].clone();
    taken.set_payload("api_keys", json!({"apiKeys": [existing]}));
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(Upstream(taken))
        .mount(&server)
        .await;
    let state = state_with_upstream(&server.uri());
    let answer = execute_tool(&state, "unraid", create).await.unwrap();
    let key = &answer["apiKey"]["create"];
    assert!(key["key"].is_null() && key["note"].is_string(), "{answer}");
}

/// Unraid reloads its key list a moment after a create and is briefly empty while
/// it does. Neither may turn a second create into a way to read the first secret.
#[tokio::test]
async fn a_stale_or_empty_key_list_never_exposes_an_existing_secret() {
    let server = upstream().await;
    let state = state_with_upstream(&server.uri());
    let create = json!({"action": "api_key_create", "name": "ci-bot", "roles": ["VIEWER"]});
    let secret = |answer: &Value| answer["apiKey"]["create"]["key"].is_string();
    let (first, second) = tokio::join!(
        execute_tool(&state, "unraid", create.clone()),
        execute_tool(&state, "unraid", create.clone()),
    );
    assert!(secret(&first.unwrap()) ^ secret(&second.unwrap()));

    let mut reloading = Scenario::load(SCENARIOS[0]).unwrap();
    reloading.set_payload("api_keys", json!({"apiKeys": []}));
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(Upstream(reloading))
        .mount(&server)
        .await;
    let state = state_with_upstream(&server.uri());
    execute_tool(&state, "unraid", create).await.unwrap_err();
    assert_eq!(
        server.received_requests().await.unwrap().len(),
        1,
        "nothing may be created"
    );
}

/// Unraid writes an explicit `null` over the stored value. That fails the update
/// and leaves its key list unreadable until the API restarts.
#[tokio::test]
async fn updating_a_key_sends_only_what_the_form_shows() {
    let server = upstream().await;
    let state = state_with_upstream(&server.uri());
    let arguments = json!({"action": "api_key_update", "id": "abc123:key-001", "roles": ["GUEST"]});
    execute_tool(&state, "unraid", arguments).await.unwrap();
    let request = &server.received_requests().await.unwrap()[0];
    let body: Value = serde_json::from_slice(&request.body).unwrap();
    assert_eq!(
        body["variables"]["input"],
        json!({"id": "abc123:key-001", "roles": ["GUEST"]})
    );
}

/// An explicit `null` makes Unraid fail a rename, and clears the thresholds that
/// a temperature update left out.
#[tokio::test]
async fn left_out_options_are_not_sent_as_null() {
    let server = upstream().await;
    let state = state_with_upstream(&server.uri());
    for (arguments, expected) in [
        (
            json!({"action": "update_server_identity", "name": "tower"}),
            json!({"name": "tower"}),
        ),
        (
            json!({"action": "update_temperature_config", "input": {"thresholds": {"cpu_warning": 71}}}),
            json!({"input": {"thresholds": {"cpu_warning": 71}}}),
        ),
    ] {
        execute_tool(&state, "unraid", arguments).await.unwrap();
        let request = server.received_requests().await.unwrap().pop().unwrap();
        let body: Value = serde_json::from_slice(&request.body).unwrap();
        assert_eq!(body["variables"], expected);
    }
}
