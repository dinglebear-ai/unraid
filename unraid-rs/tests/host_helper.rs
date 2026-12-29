//! Who can reach the host helper through the MCP server, over the real HTTP
//! stack. The helper is a stand-in that records what it was sent.
#![cfg(target_os = "linux")]

use std::{
    path::Path,
    sync::{Arc, Mutex},
};

use axum::{
    body::{Body, to_bytes},
    http::{Request, header},
};
use lab_auth::{jwt::AccessClaims, metadata::canonical_resource_url, state::AuthState};
use serde_json::{Value, json};
use tempfile::TempDir;
use tokio::net::UnixListener;
use tower::util::ServiceExt;
use unraid_rmcp::{
    config::{Config, McpProjectionMode, UnraidConfig},
    host::{
        client::{HelperConfig, HostClient},
        protocol::{
            ErrorCode, HostError, HostRequest, MAX_REQUEST_BYTES, Reply, RequestEnvelope,
            read_message, write_message,
        },
    },
    mcp::{AppState, router},
    servers::UnraidServers,
    testing,
};
use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};

/// The GUID of the box the stand-in helper runs on.
const HERE: &str = "4242-HERE";

type Seen = Arc<Mutex<Vec<(String, HostRequest)>>>;

/// A helper that answers everything. Greetings aren't recorded.
fn stand_in(socket: &Path, disk_usage: bool) -> Seen {
    let listener = UnixListener::bind(socket).unwrap();
    let seen = Seen::default();
    let record = Arc::clone(&seen);
    tokio::spawn(async move {
        while let Ok((mut stream, _)) = listener.accept().await {
            let envelope: RequestEnvelope =
                read_message(&mut stream, MAX_REQUEST_BYTES).await.unwrap();
            let reply = if envelope.request == (HostRequest::Hello {}) {
                Reply::Ok(
                    json!({"helper_version": "9.9.9", "features": {"disk_usage": disk_usage}}),
                )
            } else if envelope.boxes.iter().any(|guid| guid == HERE) {
                record
                    .lock()
                    .unwrap()
                    .push((envelope.caller, envelope.request));
                Reply::Ok(json!({"answered": true}))
            } else {
                Reply::Error(HostError::new(ErrorCode::OtherBox, "another box"))
            };
            write_message(&mut stream, &reply).await.unwrap();
        }
    });
    seen
}

/// An Unraid API that says which box it is and nothing else. Its own test keeps
/// it running.
async fn unraid(guid: &str) -> MockServer {
    let server = MockServer::start().await;
    let vars = json!({"data": {"vars": {"flashGuid": guid, "regGuid": null}}});
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(200).set_body_json(vars))
        .mount(&server)
        .await;
    server
}

fn api(server: &MockServer, name: Option<&str>) -> UnraidConfig {
    UnraidConfig {
        name: name.map(str::to_owned),
        api_url: format!("{}/graphql", server.uri()),
        api_key: "key".into(),
        ..UnraidConfig::default()
    }
}

/// Swap the state's servers for the ones in `config`, with the helper at `socket`.
fn connect(mut state: AppState, socket: &Path, allowed: bool, config: &Config) -> AppState {
    let helper = HelperConfig {
        socket: Some(socket.to_owned()),
    };
    let me = rustix::process::geteuid().as_raw();
    state.servers = UnraidServers::new(config)
        .unwrap()
        .with_host(&HostClient::new(&helper, allowed).trusting_uid(me));
    state.config.allow_host_actions = allowed;
    state
}

/// One server, which is the helper's own box.
async fn here() -> (MockServer, Config) {
    let server = unraid(HERE).await;
    let config = Config {
        unraid: api(&server, None),
        ..Config::default()
    };
    (server, config)
}

async fn post(state: &AppState, method: &str, params: Value, token: Option<&str>) -> Value {
    let body = json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params });
    let mut request = Request::builder()
        .method("POST")
        .uri("/mcp")
        .header(header::HOST, "localhost:3100")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::ACCEPT, "application/json, text/event-stream");
    if let Some(token) = token {
        request = request.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    let request = request.body(Body::from(body.to_string())).unwrap();
    let response = router(state.clone()).oneshot(request).await.unwrap();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    serde_json::from_slice(&bytes).unwrap_or(Value::Null)
}

async fn call(state: &AppState, arguments: Value, token: Option<&str>) -> Value {
    let params = json!({ "name": "unraid", "arguments": arguments });
    post(state, "tools/call", params, token).await
}

/// Whether the caller is shown the host actions.
async fn listed(state: &AppState, token: Option<&str>) -> bool {
    let tools = post(state, "tools/list", json!({}), token).await;
    assert!(tools["result"]["tools"][0].is_object(), "{tools}");
    tools.to_string().contains("disk_usage")
}

async fn helper_status(state: &AppState, token: Option<&str>) -> Value {
    let reply = call(state, json!({"action": "status"}), token).await;
    let text = reply["result"]["content"][0]["text"].as_str().unwrap();
    serde_json::from_str::<Value>(text).unwrap()["host_helper"].clone()
}

fn oauth_token(auth: &AuthState, scope: &str) -> String {
    let now = chrono::Utc::now().timestamp() as usize;
    auth.signing_keys
        .issue_access_token(&AccessClaims {
            iss: auth
                .config
                .public_url
                .as_ref()
                .unwrap()
                .as_str()
                .trim_end_matches('/')
                .to_owned(),
            sub: "user@example.com".into(),
            aud: canonical_resource_url(auth),
            exp: now + 60,
            iat: now,
            jti: "test-jti".into(),
            scope: scope.into(),
            azp: String::new(),
        })
        .unwrap()
}

fn is_forbidden(reply: &Value) -> bool {
    reply["error"]["message"]
        .as_str()
        .is_some_and(|message| message.contains("requires scope: unraid:host"))
}

const ACTIONS: [&str; 3] = ["disk_usage", "disk_usage_result", "disk_usage_cancel"];

#[tokio::test]
async fn the_bearer_token_gains_nothing_until_the_owner_allows_it() {
    let dir = TempDir::new().unwrap();
    let (_unraid, config) = here().await;
    let socket = dir.path().join("h.sock");
    let seen = stand_in(&socket, true);

    let state = connect(testing::bearer_state("t"), &socket, false, &config);
    assert!(!listed(&state, Some("t")).await);
    for action in ACTIONS {
        let reply = call(&state, json!({ "action": action }), Some("t")).await;
        assert!(is_forbidden(&reply), "{action}: {reply}");
    }
    let status = helper_status(&state, Some("t")).await;
    assert_eq!(status["state"], "not_allowed");
    assert_eq!(status["unavailable_actions"], json!(ACTIONS));
    assert!(seen.lock().unwrap().is_empty());

    let state = connect(testing::bearer_state("t"), &socket, true, &config);
    assert!(listed(&state, Some("t")).await);
    let reply = call(
        &state,
        json!({"action": "disk_usage", "disks": ["cache"], "shares": null}),
        Some("t"),
    )
    .await;
    assert!(reply.to_string().contains("answered"), "{reply}");
    let seen = seen.lock().unwrap();
    let [
        (
            caller,
            HostRequest::DiskUsageStart {
                disks,
                shares,
                wake_disks,
                ..
            },
        ),
    ] = &seen[..]
    else {
        panic!("{seen:?}");
    };
    assert!(!caller.is_empty());
    assert_eq!((disks.len(), shares.len(), *wake_disks), (1, 0, false));
}

#[tokio::test]
async fn only_the_host_scope_opens_the_helper_to_oauth_clients() {
    let dir = TempDir::new().unwrap();
    let (_unraid, config) = here().await;
    let socket = dir.path().join("h.sock");
    let seen = stand_in(&socket, true);
    let (state, auth) = testing::oauth_state_with_auth_state(dir.path()).await;
    let allowed = connect(state.clone(), &socket, true, &config);
    for scope in [
        "",
        "unraid:read",
        "unraid:admin",
        "unraid:read unraid:admin",
        "unraid:host2",
        "host",
    ] {
        let token = oauth_token(&auth, scope);
        for action in ACTIONS {
            let reply = call(&allowed, json!({ "action": action }), Some(&token)).await;
            assert!(is_forbidden(&reply), "{scope:?} {action}: {reply}");
        }
        assert!(!listed(&allowed, Some(&token)).await, "{scope:?}");
    }
    assert!(seen.lock().unwrap().is_empty());

    // A token issued while it was allowed stops working when it no longer is.
    let host = oauth_token(&auth, "unraid:host");
    let refused = connect(state, &socket, false, &config);
    let reply = call(&refused, json!({"action": "disk_usage"}), Some(&host)).await;
    assert_eq!(reply["result"]["isError"], true, "{reply}");
    assert!(!listed(&refused, Some(&host)).await);
    assert!(seen.lock().unwrap().is_empty());

    let reply = call(&allowed, json!({"action": "disk_usage"}), Some(&host)).await;
    assert!(reply.to_string().contains("answered"), "{reply}");
    assert_eq!(seen.lock().unwrap()[0].0, "user@example.com");
    // The host scope is not a way around the others either.
    let reply = call(&allowed, json!({"action": "array"}), Some(&host)).await;
    assert!(
        reply["error"]["message"]
            .as_str()
            .unwrap()
            .contains("unraid:read")
    );
}

#[tokio::test]
async fn a_server_without_sign_in_never_reaches_the_helper() {
    let dir = TempDir::new().unwrap();
    let (_unraid, config) = here().await;
    let socket = dir.path().join("h.sock");
    let seen = stand_in(&socket, true);
    let state = connect(testing::loopback_state(), &socket, true, &config);
    assert!(!listed(&state, None).await);
    for action in ACTIONS {
        let reply = call(&state, json!({ "action": action }), None).await;
        let text = reply["result"]["content"][0]["text"].as_str().unwrap();
        assert!(text.contains("signed-in caller"), "{reply}");
    }
    assert!(seen.lock().unwrap().is_empty());
}

#[tokio::test]
async fn a_missing_or_switched_off_helper_hides_its_actions_and_nothing_else() {
    let dir = TempDir::new().unwrap();
    let (_unraid, config) = here().await;
    let off = dir.path().join("off.sock");
    stand_in(&off, false);
    for (socket, expected) in [
        (off, "running"),
        (dir.path().join("none.sock"), "not_answering"),
    ] {
        for projection in [
            McpProjectionMode::Legacy,
            McpProjectionMode::Atomic,
            McpProjectionMode::Both,
        ] {
            let mut state = connect(testing::bearer_state("t"), &socket, true, &config);
            state.config.projection = projection;
            assert!(!listed(&state, Some("t")).await);
        }
        let state = connect(testing::bearer_state("t"), &socket, true, &config);
        let status = helper_status(&state, Some("t")).await;
        assert_eq!(status["state"], expected);
        assert_eq!(status["unavailable_actions"], json!(ACTIONS));
        let explanation = status["explanation"].as_str().unwrap();
        assert!(
            explanation.contains("Settings > Unraid MCP"),
            "{explanation}"
        );
        let help = call(&state, json!({"action": "help"}), Some("t")).await;
        assert!(!help.to_string().contains("disk_usage"));
        assert!(help.to_string().contains("docker_logs"));
    }

    let plain = testing::bearer_state("t");
    assert!(!listed(&plain, Some("t")).await);
    let status = helper_status(&plain, Some("t")).await;
    assert_eq!(status["state"], "not_installed");
}

#[tokio::test]
async fn mistyped_and_unknown_arguments_never_reach_the_helper() {
    let dir = TempDir::new().unwrap();
    let (_unraid, config) = here().await;
    let socket = dir.path().join("h.sock");
    let seen = stand_in(&socket, true);
    let state = connect(testing::bearer_state("t"), &socket, true, &config);
    for arguments in [
        json!({"action": "disk_usage", "shares": "appdata"}),
        json!({"action": "disk_usage", "share": "appdata"}),
        json!({"action": "disk_usage", "path": "/etc"}),
        json!({"action": "disk_usage", "wake_disks": "yes"}),
        json!({"action": "disk_usage", "op": "disk_usage_cancel"}),
        json!({"action": "disk_usage_result", "depth": -1}),
    ] {
        let reply = call(&state, arguments.clone(), Some("t")).await;
        assert!(reply["error"].is_object(), "{arguments}: {reply}");
    }
    assert!(seen.lock().unwrap().is_empty());
}

#[tokio::test]
async fn a_call_for_another_box_is_refused_whichever_server_it_names() {
    let dir = TempDir::new().unwrap();
    let socket = dir.path().join("h.sock");
    let seen = stand_in(&socket, true);
    let (tower, backup) = (unraid(HERE).await, unraid("4242-ELSEWHERE").await);
    // The helper's box is the first server, then the second one.
    for (first, second, first_is_here) in [(&tower, &backup, true), (&backup, &tower, false)] {
        let mut config = Config {
            unraid: api(first, Some("one")),
            ..Config::default()
        };
        config.servers.insert("two".into(), api(second, None));
        let state = connect(testing::bearer_state("t"), &socket, true, &config);
        for action in ACTIONS {
            for (server, is_here) in [
                (json!("one"), first_is_here),
                (json!("two"), !first_is_here),
                // Without a name it goes to the first server, not to the helper's.
                (Value::Null, first_is_here),
            ] {
                let arguments = json!({"action": action, "server": server});
                let reply = call(&state, arguments, Some("t")).await["result"].clone();
                let text = reply["content"][0]["text"].as_str().unwrap();
                assert_eq!(reply["isError"], !is_here, "{action} {server}: {text}");
                assert_eq!(text.contains("answered"), is_here, "{text}");
                assert_eq!(text.contains("another box"), !is_here, "{text}");
            }
        }
    }
    assert_eq!(seen.lock().unwrap().len(), 2 * 3 + 3);
}

#[tokio::test]
async fn an_unraid_that_does_not_say_which_box_it_is_gets_no_answer() {
    let dir = TempDir::new().unwrap();
    let socket = dir.path().join("h.sock");
    let seen = stand_in(&socket, true);
    let silent = unraid("").await;
    let gone = MockServer::builder().start().await;
    for server in [&silent, &gone] {
        let config = Config {
            unraid: api(server, None),
            ..Config::default()
        };
        let state = connect(testing::bearer_state("t"), &socket, true, &config);
        let reply = call(&state, json!({"action": "disk_usage"}), Some("t")).await;
        assert_eq!(reply["result"]["isError"], true, "{reply}");
    }
    assert!(seen.lock().unwrap().is_empty());
}
