//! Upstream-interaction tests against a mocked GraphQL endpoint (wiremock 0.6).
//!
//! Covers three review items:
//!   A. P0-1 — GraphQL injection FIX verification: caller-controlled values
//!      travel as GraphQL `variables`, never interpolated into the query text.
//!   B. P2-8 / Test L1 — malformed / error upstream responses are handled
//!      gracefully and raw upstream bodies are never relayed to the caller.
//!   C. Test L3 — `Counters` survives concurrent increments with no lost updates.

use std::num::NonZeroU64;
use std::time::Duration;

use serde_json::{Value, json};
use unraid_rmcp::observability::Counters;
use unraid_rmcp::testing::{execute_tool, state_with_upstream, state_with_upstream_timeout};
use wiremock::matchers::method;
use wiremock::{Mock, MockServer, ResponseTemplate};

/// Parse the single request body the mock server received as JSON.
async fn first_request_body(server: &MockServer) -> Value {
    let requests = server
        .received_requests()
        .await
        .expect("request recording should be enabled");
    assert_eq!(requests.len(), 1, "expected exactly one upstream request");
    serde_json::from_slice(&requests[0].body).expect("request body should be valid JSON")
}

// ─── A. Injection-fix verification (proves P0-1) ────────────────────────────

#[tokio::test]
async fn log_file_path_travels_as_variable_not_interpolated() {
    let server = MockServer::start().await;
    // Minimal valid `logFile` response (shape from graphql.rs::log_file).
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "logFile": { "path": "x", "content": "", "totalLines": 0, "startLine": 0 } }
        })))
        .mount(&server)
        .await;

    let state = state_with_upstream(&server.uri());

    // Classic GraphQL-injection payload: tries to break out of the string and
    // inject an extra field + comment out the rest.
    let malicious = "/var/log/x\") { injected } #";
    let result = execute_tool(
        &state,
        "unraid",
        json!({ "action": "log_file", "path": malicious }),
    )
    .await;
    assert!(result.is_ok(), "log_file should succeed: {result:?}");

    let body = first_request_body(&server).await;

    // 1. The malicious value is carried verbatim as a GraphQL variable.
    assert_eq!(
        body["variables"]["path"],
        json!(malicious),
        "path must be sent as a GraphQL variable, exactly as supplied"
    );

    // 2. The query text must NOT contain the injected payload — proving the
    //    value was bound as a variable, not spliced into the query string.
    let query = body["query"].as_str().expect("query must be a string");
    assert!(
        !query.contains("injected"),
        "query text must not contain injected substring: {query}"
    );
    assert!(
        !query.contains("\") {"),
        "query text must not contain the raw injection break-out: {query}"
    );
    // The query should still reference the parameterized variable declaration.
    assert!(
        query.contains("$path"),
        "query should use the $path variable: {query}"
    );
}

#[tokio::test]
async fn docker_logs_id_travels_as_variable_not_interpolated() {
    let server = MockServer::start().await;
    // Minimal valid `docker.logs` response (cynic DockerContainerLogs shape).
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "docker": { "logs": { "containerId": "x", "lines": [], "cursor": null } } }
        })))
        .mount(&server)
        .await;

    let state = state_with_upstream(&server.uri());

    // Container id containing a quote — would break a naively interpolated query.
    let malicious_id = "abc\") { injected } #";
    let result = execute_tool(
        &state,
        "unraid",
        json!({ "action": "docker_logs", "id": malicious_id }),
    )
    .await;
    assert!(result.is_ok(), "docker_logs should succeed: {result:?}");

    let body = first_request_body(&server).await;

    assert_eq!(
        body["variables"]["id"],
        json!(malicious_id),
        "id must be sent as a GraphQL variable, exactly as supplied"
    );

    let query = body["query"].as_str().expect("query must be a string");
    assert!(
        !query.contains("injected"),
        "query text must not contain injected substring: {query}"
    );
    assert!(
        !query.contains("\") {"),
        "query text must not contain the raw injection break-out: {query}"
    );
    assert!(
        query.contains("$id"),
        "query should use the $id variable: {query}"
    );
}

// ─── Slow upstream: a timeout is not "unreachable" (issue #563) ──────────────

#[tokio::test]
async fn slow_docker_update_times_out_without_claiming_unreachable() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_delay(Duration::from_secs(5))
                .set_body_json(json!({ "data": null })),
        )
        .mount(&server)
        .await;

    let state = state_with_upstream_timeout(&server.uri(), NonZeroU64::MIN);
    let err = execute_tool(
        &state,
        "unraid",
        json!({ "action": "docker_update_container", "id": "abc" }),
    )
    .await
    .expect_err("a response slower than the timeout should surface as an error");

    assert!(err.contains("within 1s"), "{err}");
    assert!(err.contains("may still be running"), "{err}");
    assert!(!err.contains("unreachable"), "{err}");
    assert!(!err.contains("UNRAID_API_KEY"), "{err}");
    // The update was delivered once, and the server never resends it by itself.
    first_request_body(&server).await;
}

#[tokio::test]
async fn timeout_while_reading_the_body_is_reported_as_a_timeout() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    // wiremock delays the whole response, so stall mid-body with a raw socket.
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/graphql", listener.local_addr().unwrap());
    let server = tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.unwrap();
        let mut buf = [0u8; 4096];
        let _ = socket.read(&mut buf).await.unwrap();
        socket
            .write_all(b"HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: 100\r\n\r\n{")
            .await
            .unwrap();
        std::future::pending::<()>().await;
    });

    let state = state_with_upstream_timeout(&url, NonZeroU64::MIN);
    let err = execute_tool(&state, "unraid", json!({ "action": "array" }))
        .await
        .expect_err("a stalled body should surface as an error");
    server.abort();

    assert!(err.contains("array timed out"), "{err}");
    assert!(!err.contains("non-JSON"), "{err}");
}

// ─── B. Malformed / error responses don't leak raw bodies ───────────────────

#[tokio::test]
async fn http_500_body_is_not_relayed_to_caller() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(
            ResponseTemplate::new(500)
                .set_body_string("internal explosion: SECRET_UPSTREAM_DETAIL token=hunter2"),
        )
        .mount(&server)
        .await;

    let state = state_with_upstream(&server.uri());
    let result = execute_tool(&state, "unraid", json!({ "action": "array" })).await;

    let err = result.expect_err("HTTP 500 should surface as an error");
    assert!(
        !err.contains("SECRET_UPSTREAM_DETAIL"),
        "raw upstream body must not be relayed to the caller: {err}"
    );
    assert!(
        !err.contains("hunter2"),
        "raw upstream body must not be relayed to the caller: {err}"
    );
}

/// Older Unraid versions, and boxes without Connect, lack some fields, and Unraid
/// 7.4 dropped one. It also refuses introspection, so nothing may ask for the schema.
#[tokio::test]
async fn a_field_missing_from_the_schema_is_named_as_such() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(400).set_body_json(json!({
            "errors": [{
                "message": "Cannot query field \"x\" on type \"SomeMutations\".",
                "extensions": { "code": "GRAPHQL_VALIDATION_FAILED" }
            }]
        })))
        .mount(&server)
        .await;
    let state = state_with_upstream(&server.uri());
    for (args, expected) in [
        (
            json!({ "action": "docker_restart", "id": "a1" }),
            "doesn't have this action",
        ),
        (
            json!({ "action": "array_remove_disk_from_array", "id": "d1", "slot": 3 }),
            "can no longer remove a disk",
        ),
    ] {
        let error = execute_tool(&state, "unraid", args)
            .await
            .unwrap_err()
            .to_string();
        assert!(error.contains(expected), "{error}");
        assert!(!error.contains("SomeMutations"), "{error}");
    }
    for request in server.received_requests().await.unwrap() {
        let query = String::from_utf8_lossy(&request.body);
        assert!(!query.contains("__"), "{query}");
    }
}

/// Unraid can't always read the memory speed, and says so on that one field.
#[tokio::test]
async fn info_survives_one_unreadable_field() {
    let scenario = unraid_rmcp::mock::Scenario::load("healthy").unwrap();
    let mut answer =
        scenario.respond("query InfoReadQuery { info { memory { layout { size } } } }");
    assert!(answer["data"]["info"].is_object(), "{answer}");
    answer["errors"] = json!([{ "message": "Int cannot represent non-integer value: NaN",
        "path": ["info", "memory", "layout", 0, "clockSpeed"] }]);
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(200).set_body_json(answer))
        .mount(&server)
        .await;
    let state = state_with_upstream(&server.uri());
    let result = execute_tool(&state, "unraid", json!({ "action": "info" })).await;
    assert!(result.is_ok(), "{result:?}");
}

/// Unraid runs a parity command, then fails to read the history it answers with.
#[tokio::test]
async fn a_parity_command_works_before_the_first_check_has_finished() {
    for (action, message, works) in [
        (
            "parity_check_start",
            "Parity history file not found: /x",
            true,
        ),
        (
            "parity_check_cancel",
            "Parity history file not found: /x",
            true,
        ),
        ("parity_history", "Parity history file not found: /x", true),
        (
            "parity_check_start",
            "Invalid parity check state: start",
            false,
        ),
    ] {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "errors": [{ "message": message }],
                "data": null
            })))
            .mount(&server)
            .await;
        let state = state_with_upstream(&server.uri());
        let result = execute_tool(&state, "unraid", json!({ "action": action })).await;
        assert_eq!(result.is_ok(), works, "{action} {message}: {result:?}");
    }
}

#[tokio::test]
async fn graphql_errors_array_is_not_relayed_to_caller() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "errors": [{ "message": "boom SECRET_GQL field 'array' not found" }]
        })))
        .mount(&server)
        .await;

    let state = state_with_upstream(&server.uri());
    let result = execute_tool(&state, "unraid", json!({ "action": "array" })).await;

    let err = result.expect_err("GraphQL errors should surface as an error");
    assert!(
        !err.contains("SECRET_GQL"),
        "GraphQL error detail must not be relayed to the caller: {err}"
    );
}

#[tokio::test]
async fn missing_data_field_is_handled_gracefully() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({})))
        .mount(&server)
        .await;

    let state = state_with_upstream(&server.uri());
    // No panic, just a clean Err for a response missing the `data` field.
    let result = execute_tool(&state, "unraid", json!({ "action": "array" })).await;
    assert!(
        result.is_err(),
        "response missing 'data' should be an error, got: {result:?}"
    );
}

// ─── C. Counters concurrency (Test L3) ──────────────────────────────────────

#[tokio::test]
async fn counters_survive_concurrent_increments() {
    let c = Counters::new();
    const N: u64 = 100;

    let mut handles = Vec::new();
    for _ in 0..N {
        let c = c.clone();
        handles.push(tokio::spawn(async move {
            c.inc_upstream();
            c.inc_requests();
        }));
    }
    for h in handles {
        h.await.expect("task should not panic");
    }

    let snap = c.snapshot();
    assert_eq!(
        snap.upstream_calls, N,
        "every concurrent inc_upstream must be counted (no lost updates)"
    );
    assert_eq!(
        snap.requests_total, N,
        "every concurrent inc_requests must be counted (no lost updates)"
    );
}
