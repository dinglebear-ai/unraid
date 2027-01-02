//! Who can reach the host helper through the MCP server, over the real HTTP
//! stack. The helper is a stand-in that records what it was sent.
#![cfg(target_os = "linux")]

use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

use axum::{
    body::{Body, to_bytes},
    http::{Request, header},
};
use lab_auth::{jwt::AccessClaims, metadata::canonical_resource_url, state::AuthState};
use russh::{
    Channel,
    keys::{Algorithm, PrivateKey, PublicKey, key::safe_rng},
    server,
};
use serde_json::{Value, json};
use tempfile::TempDir;
use tokio::net::{TcpListener, UnixListener, UnixStream};
use tower::util::ServiceExt;
use unraid_rmcp::{
    config::{Config, McpProjectionMode, UnraidConfig},
    host::{
        client::{HelperConfig, HostClient},
        protocol::{
            ErrorCode, HostError, HostRequest, MAX_REQUEST_BYTES, Reply, RequestEnvelope,
            read_message, write_message,
        },
        ssh,
    },
    mcp::{AppState, host_action_names, router},
    servers::UnraidServers,
    testing,
};
use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};

/// The GUID of the box the stand-in helper runs on.
const HERE: &str = "4242-HERE";

type Seen = Arc<Mutex<Vec<(String, HostRequest)>>>;

/// A helper that answers everything. Greetings aren't recorded.
fn stand_in(socket: &Path, on: bool) -> Seen {
    stand_in_on(HERE, socket, on)
}

fn stand_in_on(here: &'static str, socket: &Path, on: bool) -> Seen {
    let listener = UnixListener::bind(socket).unwrap();
    let seen = Seen::default();
    let record = Arc::clone(&seen);
    tokio::spawn(async move {
        while let Ok((mut stream, _)) = listener.accept().await {
            let envelope: RequestEnvelope =
                read_message(&mut stream, MAX_REQUEST_BYTES).await.unwrap();
            let reply = if envelope.request == (HostRequest::Hello {}) {
                Reply::Ok(json!({"helper_version": "9.9.9", "features": {
                    "disk_usage": on, "security_check": on, "mover": on, "smart": on, "snapshots": on, "create_shares": on, "user_scripts": on, "cleanup": on, "backups": on,
                }}))
            } else if envelope.boxes.iter().any(|guid| guid == here) {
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
        ssh: None,
    };
    let me = rustix::process::geteuid().as_raw();
    state.servers = UnraidServers::new(config)
        .unwrap()
        .map_hosts(|_| HostClient::new(&helper, allowed).trusting_uid(me));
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

/// A call with what the action can't do without.
fn example(action: &str) -> Value {
    let needs: &[&str] = match action {
        "smart_report" | "smart_test" | "smart_test_stop" => &["disk"],
        "snapshot_take" => &["disk", "share"],
        "snapshot_delete" => &["disk", "share", "snapshot"],
        "app_backup" => &["app", "share"],
        "app_backup_check" | "app_restore" => &["backup"],
        "cleanup_set_aside" => &["folder"],
        "cleanup_put_back" | "cleanup_delete" => &["set_aside"],
        "script_run" | "script_log" => &["script_name"],
        "share_create" => &["new_share"],
        _ => &[],
    };
    let mut arguments = json!({ "action": action });
    for name in needs {
        arguments[*name] = json!("x");
    }
    arguments
}

/// Actions that need the user's yes, which these clients can't ask for.
const ASK_FIRST: &[&str] = &[
    "mover_start",
    "mover_stop",
    "snapshot_delete",
    "app_backup",
    "app_restore",
    "cleanup_set_aside",
    "cleanup_put_back",
    "cleanup_delete",
    "script_run",
    "share_create",
];
/// The rest of those that change something.
const CHANGE: &[&str] = &[
    "disk_usage_cancel",
    "smart_test",
    "smart_test_stop",
    "snapshot_take",
    "app_backup_check",
    "task_cancel",
];

fn is_forbidden(reply: &Value) -> bool {
    reply["error"]["message"]
        .as_str()
        .is_some_and(|message| message.contains("requires scope: unraid:host"))
}

#[tokio::test]
async fn the_bearer_token_gains_nothing_until_the_owner_allows_it() {
    let dir = TempDir::new().unwrap();
    let (_unraid, config) = here().await;
    let socket = dir.path().join("h.sock");
    let seen = stand_in(&socket, true);

    let state = connect(testing::bearer_state("t"), &socket, false, &config);
    assert!(!listed(&state, Some("t")).await);
    for action in host_action_names() {
        let reply = call(&state, json!({ "action": action }), Some("t")).await;
        assert!(is_forbidden(&reply), "{action}: {reply}");
    }
    let status = helper_status(&state, Some("t")).await;
    assert_eq!(status["state"], "not_allowed");
    assert_eq!(status["unavailable_actions"], json!(host_action_names()));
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
        for action in host_action_names() {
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
    for action in host_action_names() {
        let reply = call(&state, example(action), None).await;
        let text = reply["result"]["content"][0]["text"].as_str().unwrap();
        let why = if ASK_FIRST.contains(&action) {
            "elicitation"
        } else {
            "signed-in caller"
        };
        assert!(text.contains(why), "{reply}");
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
        assert_eq!(status["unavailable_actions"], json!(host_action_names()));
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
        for action in host_action_names() {
            for (server, is_here) in [
                (json!("one"), first_is_here),
                (json!("two"), !first_is_here),
                // Without a name it goes to the first server, not to the helper's.
                (Value::Null, first_is_here),
            ] {
                // Changes always need the name.
                let changes = CHANGE.contains(&action) || ASK_FIRST.contains(&action);
                if server.is_null() && changes {
                    let reply = call(&state, example(action), Some("t")).await;
                    assert!(reply.to_string().contains("name a server"), "{reply}");
                    continue;
                }
                let mut arguments = example(action);
                arguments["server"] = server.clone();
                let reply = call(&state, arguments, Some("t")).await["result"].clone();
                let text = reply["content"][0]["text"].as_str().unwrap();
                if ASK_FIRST.contains(&action) {
                    assert!(text.contains("elicitation"), "{text}");
                    continue;
                }
                assert_eq!(reply["isError"], !is_here, "{action} {server}: {text}");
                assert_eq!(text.contains("answered"), is_here, "{text}");
                assert_eq!(text.contains("another box"), !is_here, "{text}");
            }
        }
    }
    // Each read gets through three times, and each change, which needs a name, twice.
    let expected = 3 * (host_action_names().len() - ASK_FIRST.len()) - CHANGE.len();
    assert_eq!(seen.lock().unwrap().len(), expected);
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

/// An SSH server that lets in one key and ties it to the helper at `socket`. It
/// stands in for sshd and the relay, which has its own tests.
#[derive(Clone)]
struct PairedBox {
    accepted: PublicKey,
    socket: PathBuf,
    channel: Option<Arc<Mutex<Option<Channel<server::Msg>>>>>,
}

impl server::Handler for PairedBox {
    type Error = russh::Error;

    async fn auth_publickey(
        &mut self,
        user: &str,
        key: server::VerifiedPublicKey<'_>,
    ) -> Result<server::Auth, Self::Error> {
        if user == "root" && key.public_key.key_data() == self.accepted.key_data() {
            Ok(server::Auth::Accept)
        } else {
            Ok(server::Auth::reject())
        }
    }

    async fn channel_open_session(
        &mut self,
        channel: Channel<server::Msg>,
        reply: server::ChannelOpenHandle,
        _: &mut server::Session,
    ) -> Result<(), Self::Error> {
        self.channel = Some(Arc::new(Mutex::new(Some(channel))));
        reply.accept().await;
        Ok(())
    }

    async fn exec_request(
        &mut self,
        _: russh::ChannelId,
        _: &[u8],
        _: &mut server::Session,
    ) -> Result<(), Self::Error> {
        let channel = self.channel.take().unwrap().lock().unwrap().take().unwrap();
        let socket = self.socket.clone();
        tokio::spawn(async move {
            // Without a helper the relay ends at once.
            if let Ok(mut helper) = UnixStream::connect(socket).await {
                let mut stream = channel.into_stream();
                let _ = tokio::io::copy_bidirectional(&mut stream, &mut helper).await;
            }
        });
        Ok(())
    }
}

/// Starts the SSH server and returns what the settings page would show for it.
async fn ssh_box(accepted: PublicKey, socket: PathBuf) -> String {
    let host_key = PrivateKey::random(&mut safe_rng(), Algorithm::Ed25519).unwrap();
    let shown = host_key.public_key().to_openssh().unwrap();
    let mut config = server::Config::default();
    config.keys = vec![host_key];
    config.auth_rejection_time = std::time::Duration::ZERO;
    let config = Arc::new(config);
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let handler = PairedBox {
        accepted,
        socket,
        channel: None,
    };
    tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            let (config, handler) = (Arc::clone(&config), handler.clone());
            tokio::spawn(async move {
                if let Ok(session) = server::run_stream(config, stream, handler).await {
                    let _ = session.await;
                }
            });
        }
    });
    format!("127.0.0.1:{port} {shown}")
}

#[tokio::test]
async fn a_paired_box_answers_for_itself_and_the_helper_here_for_this_one() {
    const THERE: &str = "4242-THERE";
    let dir = TempDir::new().unwrap();
    let (local, far) = (dir.path().join("h.sock"), dir.path().join("far.sock"));
    let seen_here = stand_in(&local, true);
    let seen_there = stand_in_on(THERE, &far, true);
    let key_file = dir.path().join("key");
    let target = ssh_box(ssh::public_key(&key_file).unwrap(), far).await;
    let other_host_key = ssh_box(
        ssh::public_key(&dir.path().join("other")).unwrap(),
        local.clone(),
    )
    .await;

    let (tower, shart) = (unraid(HERE).await, unraid(THERE).await);
    let mut config = Config {
        unraid: api(&tower, Some("tower")),
        ..Config::default()
    };
    config.servers.insert("shart".into(), api(&shart, None));
    let paired = |target: &str, allowed: bool| {
        let mut state = connect(testing::bearer_state("t"), &local, allowed, &config);
        let client = HostClient::over_ssh(target.parse().unwrap(), key_file.clone(), allowed);
        state.servers = state.servers.map_hosts(|server| {
            if server.identity.name() == Some("shart") {
                client.clone()
            } else {
                server.service.host().clone()
            }
        });
        state
    };
    let ask = |server: &str| json!({"action": "disk_usage", "server": server});

    let state = paired(&target, true);
    for (server, seen) in [("tower", &seen_here), ("shart", &seen_there)] {
        let reply = call(&state, ask(server), Some("t")).await;
        assert!(reply.to_string().contains("answered"), "{server}: {reply}");
        assert_eq!(seen.lock().unwrap().len(), 1, "{server}");
    }
    let status = helper_status(&state, Some("t")).await;
    for server in ["tower", "shart"] {
        assert_eq!(status["servers"][server]["state"], "running", "{status}");
    }

    // Off here means off for every box, and nothing is sent.
    let state = paired(&target, false);
    assert!(!listed(&state, Some("t")).await);
    assert!(is_forbidden(&call(&state, ask("shart"), Some("t")).await));

    // Another host key at the address, and a box that no longer accepts ours.
    let (address, _) = other_host_key.split_once(' ').unwrap();
    let (_, host_key) = target.split_once(' ').unwrap();
    for (target, reason) in [
        (format!("{address} {host_key}"), "another SSH host key"),
        (
            other_host_key.clone(),
            "doesn't accept this server's SSH key",
        ),
    ] {
        let state = paired(&target, true);
        // The box being wrong doesn't hide the action, and the refusal says why.
        assert!(listed(&state, Some("t")).await);
        let reply = call(&state, ask("shart"), Some("t")).await;
        assert_eq!(reply["result"]["isError"], true, "{reply}");
        assert!(reply.to_string().contains(reason), "{reply}");
        let status = helper_status(&state, Some("t")).await;
        assert_eq!(status["servers"]["shart"]["state"], "not_answering");
        assert_eq!(status["servers"]["tower"]["state"], "running");
    }
    assert_eq!(seen_here.lock().unwrap().len(), 1);
    assert_eq!(seen_there.lock().unwrap().len(), 1);
}

#[test]
fn each_server_gets_the_helper_its_own_setting_names() {
    let key = PrivateKey::random(&mut safe_rng(), Algorithm::Ed25519).unwrap();
    let line = format!("media.lan:22 {}", key.public_key().to_openssh().unwrap());
    let mut config = Config::default();
    config.unraid.name = Some("tower".into());
    for name in ["media", "media-api"] {
        let api = UnraidConfig {
            api_url: format!("https://{name}.lan/graphql"),
            api_key: "key".into(),
            ..UnraidConfig::default()
        };
        config.servers.insert(name.into(), api);
    }
    config.servers.get_mut("media").unwrap().helper.ssh = Some(line.parse().unwrap());
    config.unraid.api_url = "https://tower.lan/graphql".into();
    config.unraid.api_key = "key".into();
    let servers = UnraidServers::new(&config).unwrap();
    let remote: Vec<_> = servers
        .iter()
        .filter(|server| server.service.host().is_remote())
        .map(|server| server.identity.helper_variable())
        .collect();
    assert_eq!(remote, ["UNRAID_SERVER_MEDIA_HELPER_SSH"]);
    let all: Vec<_> = servers
        .iter()
        .map(|server| server.identity.helper_variable())
        .collect();
    assert_eq!(all[0], "UNRAID_HELPER_SSH");
    assert_eq!(all[2], "UNRAID_SERVER_MEDIA_API_HELPER_SSH");
}

#[tokio::test]
async fn a_box_that_goes_quiet_does_not_keep_a_connection() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let dir = TempDir::new().unwrap();
    let key_file = dir.path().join("key");
    let key = ssh::public_key(&key_file).unwrap().to_openssh().unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let target = format!("{} {key}", listener.local_addr().unwrap());
    let client = HostClient::over_ssh(target.parse().unwrap(), key_file, true);
    let asked = tokio::spawn(async move { client.availability().await });
    let (mut stream, _) = listener.accept().await.unwrap();
    stream.write_all(b"SSH-2.0-quiet\r\n").await.unwrap();
    let closed = async { while stream.read(&mut [0; 1024]).await.is_ok_and(|n| n > 0) {} };
    tokio::time::timeout(std::time::Duration::from_secs(45), closed)
        .await
        .expect("the connection stayed open");
    let answer = asked.await.unwrap().explain();
    assert!(answer.contains("in time"), "{answer}");
}

#[tokio::test]
async fn a_helper_that_is_busy_for_long_still_gets_to_answer_over_ssh() {
    let dir = TempDir::new().unwrap();
    let (key_file, socket) = (dir.path().join("key"), dir.path().join("helper.sock"));
    let listener = UnixListener::bind(&socket).unwrap();
    tokio::spawn(async move {
        let (mut stream, _) = listener.accept().await.unwrap();
        let _: RequestEnvelope = read_message(&mut stream, MAX_REQUEST_BYTES).await.unwrap();
        // Longer than a connection without any sign of life is kept.
        tokio::time::sleep(std::time::Duration::from_secs(35)).await;
        let reply = Reply::Ok(json!({"answered": true}));
        write_message(&mut stream, &reply).await.unwrap();
    });
    let target = ssh_box(ssh::public_key(&key_file).unwrap(), socket).await;
    let client = HostClient::over_ssh(target.parse().unwrap(), key_file, true).for_caller("a");
    let answer = client.request(HostRequest::SnapshotList {}, vec![HERE.into()]);
    assert_eq!(answer.await.unwrap(), json!({"answered": true}));
}
