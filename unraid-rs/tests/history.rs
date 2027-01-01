//! Metric history and the change log: recorded from Unraid's API, then read
//! through the real dispatch.

use std::sync::Arc;

use serde_json::{Value, json};
use unraid_rmcp::{
    history::History,
    mcp::AppState,
    mock::Scenario,
    testing::{execute_tool, state_with_upstream},
};
use wiremock::{Mock, MockServer, Request, ResponseTemplate, matchers::method};

async fn state(server: &MockServer) -> AppState {
    AppState {
        history: Some(Arc::new(History::in_memory().unwrap())),
        ..state_with_upstream(&format!("{}/graphql", server.uri()))
    }
}

/// Answers every query from the healthy fixture, with `edit` applied first.
async fn answer(server: &MockServer, edit: fn(&mut Value)) {
    server.reset().await;
    let scenario = Scenario::load("healthy").unwrap();
    Mock::given(method("POST"))
        .respond_with(move |request: &Request| {
            let body: Value = request.body_json().unwrap();
            let mut data = scenario.respond(body["query"].as_str().unwrap());
            edit(&mut data);
            ResponseTemplate::new(200).set_body_json(data)
        })
        .mount(server)
        .await;
}

async fn record(state: &AppState, at: i64, denied: &str) {
    let server = state.servers.iter().next().unwrap();
    let history = state.history.as_ref().unwrap();
    history
        .record("", &server.service, at, true, &|action| action == denied)
        .await;
}

#[tokio::test]
async fn a_changed_app_shows_up_and_readings_can_be_followed() {
    let server = MockServer::start().await;
    let state = state(&server).await;
    let now = chrono::Utc::now().timestamp();
    answer(&server, |_| {}).await;
    record(&state, now - 3600, "").await;
    answer(&server, |data| {
        if let Some(app) = data.pointer_mut("/data/docker/containers/0") {
            app["id"] = json!("newid");
        }
    })
    .await;
    record(&state, now, "").await;

    let log = execute_tool(&state, "unraid", json!({"action": "config_changes"}))
        .await
        .unwrap();
    let changes = log["changes"].as_array().unwrap();
    assert_eq!(changes.len(), 1, "{log}");
    assert_eq!(
        (&changes[0]["item"], &changes[0]["setting"]),
        (&json!("plex"), &json!("id"))
    );
    assert!(log["not_checked"].to_string().contains("files"), "{log}");

    let metrics = execute_tool(
        &state,
        "unraid",
        json!({"action": "metric_history", "metric": "free_bytes:disk1"}),
    )
    .await
    .unwrap();
    assert_eq!(
        metrics["series"][0]["latest"],
        json!(2_100_000_000.0 * 1000.0)
    );
    assert!(
        metrics["series"][0].get("forecast").is_none(),
        "an hour is no trend"
    );
    assert_eq!(metrics["gaps"].as_array().unwrap().len(), 1);
    // SMART and temperature sensors wake sleeping disks.
    for request in server.received_requests().await.unwrap() {
        let query = String::from_utf8_lossy(&request.body).into_owned();
        assert!(
            !query.contains("temperature") && !query.contains("smartStatus"),
            "{query}"
        );
    }
}

#[tokio::test]
async fn what_the_owner_turned_off_is_not_recorded() {
    let server = MockServer::start().await;
    let state = state(&server).await;
    answer(&server, |_| {}).await;
    record(&state, chrono::Utc::now().timestamp(), "docker").await;
    let log = execute_tool(&state, "unraid", json!({"action": "config_changes"}))
        .await
        .unwrap();
    let watched = log["watched"].to_string();
    assert!(
        watched.contains("shares") && !watched.contains("apps"),
        "{log}"
    );
}

#[tokio::test]
async fn without_a_history_it_says_how_to_start_one() {
    let state = state_with_upstream("http://127.0.0.1:1/graphql");
    for action in ["config_changes", "metric_history"] {
        let error = execute_tool(&state, "unraid", json!({ "action": action }))
            .await
            .unwrap_err();
        assert!(error.contains("UNRAID_RMCP_HISTORY"), "{error}");
    }
}
