//! Integration tests for auth-mode routing behaviour.
//!
//! Uses the real axum router via `tower::ServiceExt::oneshot` — no live server
//! needed. Covers the locked decisions from the OAuth epic:
//!
//! - `/.well-known/oauth-authorization-server` and `/jwks` → 200 only when
//!   `Mounted { auth_state: Some(_) }`; 404 in bearer-only and LoopbackDev.
//! - `POST /register` → 404 in ALL modes.
//! - `GET /auth/login`  → 404 in ALL modes.
//! - `GET /health`      → 200 in ALL modes (always unauthenticated).
//! - `POST /mcp` without credentials → 401 when Mounted, 200 when LoopbackDev.
//! - `tools/list` with AuthContext present + no scope → 200 (discovery does
//!   not require a specific scope, only an AuthContext).

use axum::{
    body::to_bytes,
    http::{Request, StatusCode, header},
};
use tempfile::TempDir;
use tower::util::ServiceExt;
use unraid_rmcp::{mcp::router, testing};

// ── shared helpers ────────────────────────────────────────────────────────────

fn jsonrpc_body(method: &str) -> Vec<u8> {
    serde_json::to_vec(&serde_json::json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": method,
    }))
    .unwrap()
}

fn tool_call_body(arguments: serde_json::Value) -> Vec<u8> {
    serde_json::to_vec(&serde_json::json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "tools/call",
        "params": {
            "name": "unraid",
            "arguments": arguments,
        },
    }))
    .unwrap()
}

async fn get_status(app: axum::Router, uri: &str) -> StatusCode {
    let req = Request::builder()
        .method("GET")
        .uri(uri)
        .body(axum::body::Body::empty())
        .unwrap();
    app.oneshot(req).await.unwrap().status()
}

async fn post_mcp(
    app: axum::Router,
    body: Vec<u8>,
    token: Option<&str>,
) -> (StatusCode, serde_json::Value) {
    let mut b = Request::builder()
        .method("POST")
        .uri("/mcp")
        .header(header::HOST, "localhost:3100")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::ACCEPT, "application/json, text/event-stream");
    if let Some(t) = token {
        b = b.header("Authorization", format!("Bearer {t}"));
    }
    let resp = app
        .oneshot(b.body(axum::body::Body::from(body)).unwrap())
        .await
        .unwrap();
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
    let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap_or(serde_json::Value::Null);
    (status, json)
}

// ── discovery endpoints ───────────────────────────────────────────────────────

/// `/.well-known/oauth-authorization-server` → 200 when OAuth mounted.
#[tokio::test]
async fn well_known_returns_200_when_oauth_mounted() {
    let dir = TempDir::new().unwrap();
    let state = testing::oauth_state(dir.path()).await;
    assert_eq!(
        get_status(router(state), "/.well-known/oauth-authorization-server").await,
        StatusCode::OK,
        "OAuth discovery endpoint must be 200 when auth_state is Some"
    );
}

/// `/.well-known/oauth-authorization-server` → 404 in bearer-only mode.
#[tokio::test]
async fn well_known_returns_404_when_bearer_only() {
    let state = testing::bearer_state("test-token");
    assert_eq!(
        get_status(router(state), "/.well-known/oauth-authorization-server").await,
        StatusCode::NOT_FOUND,
        "OAuth discovery endpoint must be 404 in bearer-only mode"
    );
}

/// `/.well-known/oauth-authorization-server` → 404 when LoopbackDev.
#[tokio::test]
async fn well_known_returns_404_when_loopback_dev() {
    let state = testing::loopback_state();
    assert_eq!(
        get_status(router(state), "/.well-known/oauth-authorization-server").await,
        StatusCode::NOT_FOUND,
        "OAuth discovery endpoint must be 404 in LoopbackDev mode"
    );
}

/// `/jwks` → 200 when OAuth mounted.
#[tokio::test]
async fn jwks_returns_200_when_oauth_mounted() {
    let dir = TempDir::new().unwrap();
    let state = testing::oauth_state(dir.path()).await;
    assert_eq!(
        get_status(router(state), "/jwks").await,
        StatusCode::OK,
        "/jwks must be 200 when OAuth mounted"
    );
}

/// `/jwks` → 404 when bearer-only.
#[tokio::test]
async fn jwks_returns_404_when_bearer_only() {
    let state = testing::bearer_state("test-token");
    assert_eq!(
        get_status(router(state), "/jwks").await,
        StatusCode::NOT_FOUND,
        "/jwks must be 404 in bearer-only mode"
    );
}

/// `/jwks` → 404 when LoopbackDev.
#[tokio::test]
async fn jwks_returns_404_when_loopback_dev() {
    let state = testing::loopback_state();
    assert_eq!(
        get_status(router(state), "/jwks").await,
        StatusCode::NOT_FOUND,
        "/jwks must be 404 in LoopbackDev mode"
    );
}

// ── /register and /auth/login are excluded in ALL modes ──────────────────────

/// `POST /register` → 404 in ALL three modes.
/// Locked Decision: `/register` is excluded from `bearer_only_router`.
#[tokio::test]
async fn register_returns_404_in_all_modes() {
    let d3 = TempDir::new().unwrap();
    let loopback = testing::loopback_state();
    let bearer = testing::bearer_state("tok");
    let oauth = testing::oauth_state(d3.path()).await;

    for (label, state) in [
        ("LoopbackDev", loopback),
        ("bearer-only", bearer),
        ("OAuth", oauth),
    ] {
        let req = Request::builder()
            .method("POST")
            .uri("/register")
            .header(header::CONTENT_TYPE, "application/json")
            .body(axum::body::Body::from(r#"{"redirect_uris":[]}"#))
            .unwrap();
        let status = router(state).oneshot(req).await.unwrap().status();
        assert_eq!(
            status,
            StatusCode::NOT_FOUND,
            "POST /register must not be mounted in {label} mode (Locked Decision)"
        );
    }
}

/// `GET /auth/login` → 404 when OAuth is NOT active (no OAuth router mounted).
/// When OAuth IS active we use lab_auth::routes::router() (not bearer_only_router)
/// so that DCR /register is available; this means /auth/login is also mounted then.
#[tokio::test]
async fn auth_login_returns_404_without_oauth() {
    let loopback = testing::loopback_state();
    let bearer = testing::bearer_state("tok");

    for (label, state) in [("LoopbackDev", loopback), ("bearer-only", bearer)] {
        let status = get_status(router(state), "/auth/login").await;
        assert_eq!(
            status,
            StatusCode::NOT_FOUND,
            "GET /auth/login must not be mounted in {label} mode"
        );
    }
}

// ── /health is always unauthenticated ────────────────────────────────────────

/// `/health` → 200 in ALL modes without credentials.
#[tokio::test]
async fn health_returns_200_in_all_modes() {
    let d3 = TempDir::new().unwrap();
    let loopback = testing::loopback_state();
    let bearer = testing::bearer_state("tok");
    let oauth = testing::oauth_state(d3.path()).await;

    for (label, state) in [
        ("LoopbackDev", loopback),
        ("bearer-only", bearer),
        ("OAuth", oauth),
    ] {
        let status = get_status(router(state), "/health").await;
        assert_eq!(
            status,
            StatusCode::OK,
            "/health must be 200 in {label} mode (always unauthenticated)"
        );
    }
}

// ── /mcp credential enforcement ──────────────────────────────────────────────

/// `POST /mcp` without credentials → 401 when Mounted (bearer-only).
#[tokio::test]
async fn mcp_without_credentials_returns_401_when_mounted() {
    let state = testing::bearer_state("secret-token");
    let (status, _) = post_mcp(router(state), jsonrpc_body("tools/list"), None).await;
    assert_eq!(
        status,
        StatusCode::UNAUTHORIZED,
        "/mcp must return 401 when credentials absent and policy is Mounted"
    );
}

/// `POST /mcp` without credentials → 200 when LoopbackDev (no auth applied).
#[tokio::test]
async fn mcp_without_credentials_succeeds_when_loopback_dev() {
    let state = testing::loopback_state();
    let (status, value) = post_mcp(router(state), jsonrpc_body("tools/list"), None).await;
    assert_eq!(
        status,
        StatusCode::OK,
        "/mcp must return 200 in LoopbackDev mode without credentials"
    );
    let tools = value["result"]["tools"].as_array();
    assert!(
        tools.is_some_and(|t| !t.is_empty()),
        "tools/list should return the unraid tool in LoopbackDev mode"
    );
}

// ── tools/list does not require a scope, only an AuthContext ─────────────────

/// `tools/list` with valid bearer token (AuthContext present) → 200.
/// The server must NOT gate `tools/list` on any specific scope.
#[tokio::test]
async fn tools_list_succeeds_with_auth_context() {
    let state = testing::bearer_state("discover-token");
    let (status, value) = post_mcp(
        router(state),
        jsonrpc_body("tools/list"),
        Some("discover-token"),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::OK,
        "tools/list must succeed when AuthContext is present"
    );
    let tools = value["result"]["tools"].as_array();
    assert!(
        tools.is_some_and(|t| t.iter().any(|tool| tool["name"] == "unraid")),
        "tools/list must return the unraid tool"
    );
}

// ── oauth-protected-resource discovery ───────────────────────────────────────

/// `/.well-known/oauth-protected-resource` → 200 when OAuth mounted.
/// This companion endpoint is required by RFC 9728 and some MCP clients.
#[tokio::test]
async fn protected_resource_returns_200_when_oauth_mounted() {
    let dir = TempDir::new().unwrap();
    let state = testing::oauth_state(dir.path()).await;
    assert_eq!(
        get_status(router(state), "/.well-known/oauth-protected-resource").await,
        StatusCode::OK,
        "/.well-known/oauth-protected-resource must be 200 when auth_state is Some"
    );
}

/// `/.well-known/oauth-protected-resource` → 404 in bearer-only mode.
#[tokio::test]
async fn protected_resource_returns_404_when_bearer_only() {
    let state = testing::bearer_state("test-token");
    assert_eq!(
        get_status(router(state), "/.well-known/oauth-protected-resource").await,
        StatusCode::NOT_FOUND,
        "/.well-known/oauth-protected-resource must be 404 in bearer-only mode"
    );
}

// ── discovery response body validation ───────────────────────────────────────

/// `/.well-known/oauth-authorization-server` response body must include
/// `issuer`, `authorization_endpoint`, `token_endpoint`, and `jwks_uri`.
#[tokio::test]
async fn well_known_response_body_has_required_fields() {
    let dir = TempDir::new().unwrap();
    let state = testing::oauth_state(dir.path()).await;
    let req = Request::builder()
        .method("GET")
        .uri("/.well-known/oauth-authorization-server")
        .body(axum::body::Body::empty())
        .unwrap();
    let resp = router(state).oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let bytes = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
    let body: serde_json::Value =
        serde_json::from_slice(&bytes).expect("discovery body must be valid JSON");
    for field in &[
        "issuer",
        "authorization_endpoint",
        "token_endpoint",
        "jwks_uri",
    ] {
        assert!(
            body[field].is_string(),
            "/.well-known/oauth-authorization-server must contain field '{field}'; got: {body}"
        );
    }
}

/// `/jwks` response body must contain a non-empty `keys` array.
#[tokio::test]
async fn jwks_response_body_has_keys_array() {
    let dir = TempDir::new().unwrap();
    let state = testing::oauth_state(dir.path()).await;
    let req = Request::builder()
        .method("GET")
        .uri("/jwks")
        .body(axum::body::Body::empty())
        .unwrap();
    let resp = router(state).oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let bytes = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
    let body: serde_json::Value =
        serde_json::from_slice(&bytes).expect("JWKS body must be valid JSON");
    let keys = body["keys"]
        .as_array()
        .expect("JWKS must have a 'keys' array");
    assert!(!keys.is_empty(), "JWKS 'keys' array must be non-empty");
}

// ── bearer mutation scope + elicitation contract ─────────────────────────────

/// A configured static bearer token is an operator credential. It must carry
/// unraid:admin so the advertised mutation surface is reachable; ordinary writes
/// remain direct and fail here only because the test upstream is intentionally down.
#[tokio::test]
async fn static_bearer_token_reaches_ordinary_write_dispatch() {
    let state = testing::bearer_state("admin-token");
    let (status, value) = post_mcp(
        router(state),
        tool_call_body(serde_json::json!({
            "action": "create_notification",
            "title": "Test",
            "subject": "Bearer mutation scope",
            "description": "Contract test",
            "importance": "INFO"
        })),
        Some("admin-token"),
    )
    .await;

    assert_eq!(status, StatusCode::OK);
    let body = value.to_string();
    assert!(
        !body.contains("forbidden") && !body.contains("requires scope: unraid:admin"),
        "static bearer token must carry admin scope; got: {body}"
    );
    assert!(
        body.contains("upstream unreachable"),
        "ordinary write should reach dispatch and fail only at the stub upstream; got: {body}"
    );
}

/// Server policy is checked before scope: a bearer-authenticated caller (the
/// static token carries unraid:admin, so every scope check would pass) hitting
/// a policy-disabled action must get the "disabled by server policy" error —
/// never a scope error, and never a dispatch attempt.
#[tokio::test]
async fn policy_disabled_action_rejects_authenticated_caller_with_policy_error() {
    let mut state = testing::bearer_state("admin-token");
    state.config.tools.disabled = vec!["vm_stop".into()];
    let counters = state.counters.clone();
    let (status, value) = post_mcp(
        router(state),
        tool_call_body(serde_json::json!({
            "action": "vm_stop",
            "id": "vm-1"
        })),
        Some("admin-token"),
    )
    .await;

    assert_eq!(status, StatusCode::OK);
    let body = value.to_string();
    assert!(
        body.contains("disabled by server policy"),
        "policy-disabled action must surface the policy error; got: {body}"
    );
    assert!(
        !body.contains("requires scope"),
        "policy must win over scope errors; got: {body}"
    );
    assert!(
        !body.contains("upstream unreachable"),
        "policy-disabled action must not reach dispatch; got: {body}"
    );
    let snapshot = counters.snapshot();
    assert_eq!(snapshot.requests_total, 1);
    assert_eq!(snapshot.errors_total, 1);
    assert_eq!(snapshot.upstream_calls, 0);
}

/// Destructive writes still require MCP elicitation after bearer authorization.
/// A raw HTTP caller that did not advertise form elicitation must fail closed
/// before the GraphQL mutation is attempted.
#[tokio::test]
async fn destructive_write_without_elicitation_capability_fails_closed() {
    let state = testing::bearer_state("admin-token");
    let (status, value) = post_mcp(
        router(state),
        tool_call_body(serde_json::json!({
            "action": "vm_reset",
            "id": "vm-1"
        })),
        Some("admin-token"),
    )
    .await;

    assert_eq!(status, StatusCode::OK);
    let body = value.to_string();
    assert!(
        body.contains("requires MCP form elicitation"),
        "destructive write must require client elicitation capability; got: {body}"
    );
    assert!(
        !body.contains("upstream unreachable"),
        "destructive write must stop before GraphQL dispatch; got: {body}"
    );
}

// ── destructive confirmation over HTTP (protocol 2026-07-28) ─────────────────

/// One destructive `tools/call` on protocol 2026-07-28, with optional
/// `requestState`/`inputResponses` from a previous round.
async fn post_modern_vm_reset(
    app: axum::Router,
    capabilities: serde_json::Value,
    id: &str,
    retry: serde_json::Value,
) -> serde_json::Value {
    let arguments = serde_json::json!({"action": "vm_reset", "id": id});
    post_modern_call(app, capabilities, arguments, retry).await
}

async fn post_modern_call(
    app: axum::Router,
    capabilities: serde_json::Value,
    arguments: serde_json::Value,
    retry: serde_json::Value,
) -> serde_json::Value {
    let mut params = serde_json::json!({
        "_meta": {
            "io.modelcontextprotocol/protocolVersion": "2026-07-28",
            "io.modelcontextprotocol/clientCapabilities": capabilities,
        },
        "name": "unraid",
        "arguments": arguments,
    });
    if let Some(retry) = retry.as_object() {
        params.as_object_mut().unwrap().extend(retry.clone());
    }
    let body = serde_json::json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "tools/call",
        "params": params,
    });
    let request = Request::builder()
        .method("POST")
        .uri("/mcp")
        .header(header::HOST, "localhost:3100")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::ACCEPT, "application/json, text/event-stream")
        .header(header::AUTHORIZATION, "Bearer admin-token")
        .header("mcp-protocol-version", "2026-07-28")
        .header("mcp-method", "tools/call")
        .header("mcp-name", "unraid")
        .body(axum::body::Body::from(serde_json::to_vec(&body).unwrap()))
        .unwrap();
    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    serde_json::from_slice(&bytes).unwrap()
}

fn form_elicitation() -> serde_json::Value {
    serde_json::json!({"elicitation": {"form": {}}})
}

fn retry_with(state: &str, answer: serde_json::Value) -> serde_json::Value {
    serde_json::json!({
        "requestState": state,
        "inputResponses": {"confirmation": answer},
    })
}

fn accepted() -> serde_json::Value {
    serde_json::json!({"action": "accept", "content": {"confirmed": true}})
}

/// Ask for the reset and return the `requestState` of the confirmation prompt.
async fn ask_to_reset_vm_1(app: &axum::Router) -> String {
    let prompt = post_modern_vm_reset(
        app.clone(),
        form_elicitation(),
        "vm-1",
        serde_json::Value::Null,
    )
    .await;
    let result = &prompt["result"];
    assert_eq!(result["resultType"], "input_required", "got: {prompt}");
    let form = &result["inputRequests"]["confirmation"];
    assert_eq!(form["method"], "elicitation/create");
    let message = form["params"]["message"].as_str().unwrap();
    assert!(message.contains("vm_reset") && message.contains("vm-1"));
    assert!(!prompt.to_string().contains("upstream unreachable"));
    result["requestState"].as_str().unwrap().to_owned()
}

#[tokio::test]
async fn confirmed_destructive_write_over_http_dispatches_once() {
    let state = testing::bearer_state("admin-token");
    let counters = state.counters.clone();
    let app = router(state);
    let handle = ask_to_reset_vm_1(&app).await;
    // The form looks up the VM's name; nothing else may reach Unraid.
    assert_eq!(counters.snapshot().upstream_calls, 1);

    let retry = retry_with(&handle, accepted());
    let done = post_modern_vm_reset(app.clone(), form_elicitation(), "vm-1", retry.clone()).await;
    assert!(
        done.to_string().contains("upstream unreachable"),
        "an approved call must reach dispatch and fail only at the stub upstream; got: {done}"
    );
    assert_eq!(counters.snapshot().upstream_calls, 2);

    let replay = post_modern_vm_reset(app, form_elicitation(), "vm-1", retry).await;
    assert!(
        replay["error"]["message"]
            .as_str()
            .is_some_and(|message| message.contains("requestState")),
        "a replayed approval must be rejected; got: {replay}"
    );
    assert_eq!(counters.snapshot().upstream_calls, 2);
}

#[tokio::test]
async fn declined_or_altered_destructive_write_over_http_never_dispatches() {
    let state = testing::bearer_state("admin-token");
    let counters = state.counters.clone();
    let app = router(state);

    let handle = ask_to_reset_vm_1(&app).await;
    let declined = post_modern_vm_reset(
        app.clone(),
        form_elicitation(),
        "vm-1",
        retry_with(&handle, serde_json::json!({"action": "decline"})),
    )
    .await;
    assert!(declined.to_string().contains("was declined by the user"));

    let handle = ask_to_reset_vm_1(&app).await;
    let altered = post_modern_vm_reset(
        app,
        form_elicitation(),
        "vm-2",
        retry_with(&handle, accepted()),
    )
    .await;
    assert!(
        altered["error"]["message"]
            .as_str()
            .is_some_and(|message| message.contains("different call")),
        "approval for vm-1 must not reset vm-2; got: {altered}"
    );
    // Two forms, so two name lookups and nothing else.
    assert_eq!(counters.snapshot().upstream_calls, 2);
}

#[tokio::test]
async fn modern_client_without_elicitation_fails_closed() {
    let state = testing::bearer_state("admin-token");
    let counters = state.counters.clone();
    let refused = post_modern_vm_reset(
        router(state),
        serde_json::json!({}),
        "vm-1",
        serde_json::Value::Null,
    )
    .await;
    assert!(
        refused
            .to_string()
            .contains("requires MCP form elicitation")
    );
    assert_eq!(counters.snapshot().upstream_calls, 0);
}

/// The form must name what the dispatcher will act on, and a call it cannot
/// describe must be rejected before anyone is asked.
#[tokio::test]
async fn confirmation_form_shows_the_arguments_that_run() {
    let state = testing::bearer_state("admin-token");
    let counters = state.counters.clone();
    let app = router(state);

    let prompt = post_modern_call(
        app.clone(),
        form_elicitation(),
        serde_json::json!({"action": "rclone_delete_r_clone_remote", "name": "offsite"}),
        serde_json::Value::Null,
    )
    .await;
    let message = prompt["result"]["inputRequests"]["confirmation"]["params"]["message"]
        .as_str()
        .unwrap();
    assert!(message.contains("name: \"offsite\""), "got: {message}");

    let misleading = post_modern_call(
        app,
        form_elicitation(),
        serde_json::json!({
            "action": "rclone_delete_r_clone_remote",
            "name": "offsite",
            "remote_name": "old-test-remote",
        }),
        serde_json::Value::Null,
    )
    .await;
    assert_eq!(misleading["error"]["code"], -32602, "got: {misleading}");
    assert_eq!(counters.snapshot().upstream_calls, 0);
}

/// Browser clients need the headers that protocol 2026-07-28 requires.
#[tokio::test]
async fn cors_preflight_allows_the_modern_protocol_headers() {
    let request = Request::builder()
        .method("OPTIONS")
        .uri("/mcp")
        .header(header::HOST, "localhost:3100")
        .header(header::ORIGIN, "http://localhost:3100")
        .header(header::ACCESS_CONTROL_REQUEST_METHOD, "POST")
        .header(
            header::ACCESS_CONTROL_REQUEST_HEADERS,
            "mcp-protocol-version, mcp-method, mcp-name",
        )
        .body(axum::body::Body::empty())
        .unwrap();
    let response = router(testing::bearer_state("admin-token"))
        .oneshot(request)
        .await
        .unwrap();
    let allowed = response.headers()[header::ACCESS_CONTROL_ALLOW_HEADERS]
        .to_str()
        .unwrap()
        .to_lowercase();
    for name in ["mcp-protocol-version", "mcp-method", "mcp-name"] {
        assert!(allowed.contains(name), "{name} is missing from {allowed}");
    }
}
