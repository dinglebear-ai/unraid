//! One install, several Unraid servers.
//!
//! The rules that matter: a change only ever reaches the server it names, an
//! approval only counts there, and each API key only goes to its own server.

use std::collections::BTreeSet;

use axum::{
    body::{Body, to_bytes},
    http::{Request, header},
};
use serde_json::{Value, json};
use tower::ServiceExt;
use unraid_rmcp::{
    config::{Config, McpProjectionMode, UnraidConfig},
    mcp::{all_action_names, host_action_names, router, write_action_names},
    mock::{SCENARIOS, Scenario},
    testing::{
        execute_tool, mutation_action_calls, state_with_servers, state_with_upstream,
        upstream_action_calls, upstream_mutation_action_calls,
    },
};
use wiremock::{Mock, MockServer, Respond, ResponseTemplate, matchers::method};

const TOOTIE_KEY: &str = "tootie-key-3f9a";
const SHART_KEY: &str = "shart-key-77c1";

/// An Unraid API that knows one key and turns every other one away.
struct Upstream {
    scenario: Scenario,
    key: &'static str,
}

impl Respond for Upstream {
    fn respond(&self, request: &wiremock::Request) -> ResponseTemplate {
        if key_of(request) != self.key {
            return ResponseTemplate::new(401).set_body_string("wrong key");
        }
        let body: Value = serde_json::from_slice(&request.body).unwrap();
        ResponseTemplate::new(200)
            .set_body_json(self.scenario.respond(body["query"].as_str().unwrap()))
    }
}

fn key_of(request: &wiremock::Request) -> String {
    let key = request.headers.get("x-api-key").expect("a key is sent");
    key.to_str().unwrap().to_owned()
}

async fn unraid(key: &'static str, scenario: Scenario) -> MockServer {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(Upstream { scenario, key })
        .mount(&server)
        .await;
    server
}

fn healthy() -> Scenario {
    Scenario::load(SCENARIOS[0]).unwrap()
}

fn api(url: &str, key: &str) -> UnraidConfig {
    UnraidConfig {
        api_url: format!("{url}/graphql"),
        api_key: key.into(),
        ..UnraidConfig::default()
    }
}

/// `tootie` in `[unraid]` and `shart` in `[servers.shart]`.
fn two_servers(tootie: &str, shart: &str) -> Config {
    let mut config = Config {
        unraid: api(tootie, TOOTIE_KEY),
        ..Config::default()
    };
    config.unraid.name = Some("tootie".into());
    config.servers.insert("shart".into(), api(shart, SHART_KEY));
    config
}

struct Pair {
    tootie: MockServer,
    shart: MockServer,
    app: axum::Router,
}

impl Pair {
    async fn start() -> Self {
        Self::with(|_| {}).await
    }

    async fn with(change: impl FnOnce(&mut Config)) -> Self {
        let tootie = unraid(TOOTIE_KEY, healthy()).await;
        let shart = unraid(SHART_KEY, healthy()).await;
        let mut config = two_servers(&tootie.uri(), &shart.uri());
        change(&mut config);
        let app = router(state_with_servers(&config).unwrap());
        Self { tootie, shart, app }
    }

    /// Requests each server got so far, `(tootie, shart)`.
    async fn received(&self) -> (usize, usize) {
        (
            self.tootie.received_requests().await.unwrap().len(),
            self.shart.received_requests().await.unwrap().len(),
        )
    }

    async fn call(&self, arguments: Value) -> Value {
        call(&self.app, "unraid", arguments, Value::Null).await
    }
}

async fn post(app: &axum::Router, name: &str, method: &str, mut params: Value) -> Value {
    params["_meta"] = json!({
        "io.modelcontextprotocol/protocolVersion": "2026-07-28",
        "io.modelcontextprotocol/clientInfo": {"name": "test", "version": "0"},
        "io.modelcontextprotocol/clientCapabilities": {"elicitation": {"form": {}}},
    });
    let body = json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params});
    let mut request = Request::post("/mcp")
        .header(header::HOST, "localhost")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::ACCEPT, "application/json, text/event-stream")
        .header("mcp-protocol-version", "2026-07-28")
        .header("mcp-method", method);
    if !name.is_empty() {
        request = request.header("mcp-name", name);
    }
    let response = app
        .clone()
        .oneshot(request.body(Body::from(body.to_string())).unwrap())
        .await
        .unwrap();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    serde_json::from_slice(&bytes).unwrap_or_else(|error| {
        panic!("{error}: {}", String::from_utf8_lossy(&bytes));
    })
}

async fn call(app: &axum::Router, tool: &str, arguments: Value, retry: Value) -> Value {
    let mut params = json!({"name": tool, "arguments": arguments});
    if let Some(retry) = retry.as_object() {
        params.as_object_mut().unwrap().extend(retry.clone());
    }
    post(app, tool, "tools/call", params).await
}

fn approve(response: &Value) -> Value {
    json!({
        "requestState": response["result"]["requestState"],
        "inputResponses": {
            "confirmation": {"action": "accept", "content": {"confirmed": true}},
        },
    })
}

fn asks(response: &Value) -> bool {
    response["result"]["resultType"] == "input_required"
}

fn form(response: &Value) -> &str {
    response["result"]["inputRequests"]["confirmation"]["params"]["message"]
        .as_str()
        .unwrap_or_else(|| panic!("no form in {response}"))
}

fn error(response: &Value) -> &str {
    response["error"]["message"]
        .as_str()
        .unwrap_or_else(|| panic!("not refused: {response}"))
}

fn text(response: &Value) -> &str {
    response["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_else(|| panic!("no text in {response}"))
}

fn on(mut arguments: Value, server: impl Into<Value>) -> Value {
    arguments["server"] = server.into();
    arguments
}

// ── a change names its server ─────────────────────────────────────────────────

#[tokio::test]
async fn no_change_runs_without_a_known_server() {
    let pair = Pair::start().await;
    let calls = mutation_action_calls();
    assert_eq!(calls.len(), write_action_names().len());
    for (action, arguments) in calls {
        let message = error(&pair.call(arguments.clone()).await).to_owned();
        assert!(
            message.contains("shart, tootie") || message.contains("tootie, shart"),
            "{action} must list the servers: {message}"
        );
        for wrong in [
            json!("tower"),
            json!(""),
            json!("Tootie"),
            json!(" tootie"),
            json!("tootie,shart"),
            json!("all"),
            json!(null),
            json!(1),
            json!(["tootie"]),
            json!({"name": "tootie"}),
        ] {
            error(&pair.call(on(arguments.clone(), wrong)).await);
        }
    }
    assert_eq!(pair.received().await, (0, 0));
}

#[tokio::test]
async fn a_default_server_never_covers_a_change() {
    let pair = Pair::with(|config| config.default_server = Some("shart".into())).await;
    error(
        &pair
            .call(json!({"action": "docker_restart", "id": "a1b2c3d4e5f6"}))
            .await,
    );
    assert_eq!(pair.received().await, (0, 0));
}

/// Every action, both kinds, in both directions. The upstream turns away any key
/// but its own, so a success also shows that the right key was used.
#[tokio::test]
async fn every_action_reaches_only_the_server_it_names() {
    let pair = Pair::start().await;
    for (name, own_key) in [("tootie", TOOTIE_KEY), ("shart", SHART_KEY)] {
        for (action, arguments) in upstream_action_calls()
            .into_iter()
            .chain(upstream_mutation_action_calls())
            .chain([("health_check", json!({"action": "health_check"}))])
        {
            let (tootie_before, shart_before) = pair.received().await;
            let arguments = on(arguments, name);
            let mut response = pair.call(arguments.clone()).await;
            if asks(&response) {
                assert!(form(&response).contains(&format!("On server: {name}")));
                response = call(&pair.app, "unraid", arguments, approve(&response)).await;
            }
            let (tootie, shart) = pair.received().await;
            let (reached, spared) = if name == "tootie" {
                (tootie - tootie_before, shart - shart_before)
            } else {
                (shart - shart_before, tootie - tootie_before)
            };
            assert!(reached > 0, "{action} did not reach {name}");
            assert_eq!(spared, 0, "{action} for {name} reached the other server");
            if response["result"]["isError"] != true {
                let result: Value = serde_json::from_str(text(&response)).unwrap();
                assert_eq!(result["_server"], name, "{action}");
            } else {
                assert!(text(&response).contains(&format!("on server {name}")));
            }
        }
        let server = if name == "tootie" {
            &pair.tootie
        } else {
            &pair.shart
        };
        for request in server.received_requests().await.unwrap() {
            assert_eq!(key_of(&request), own_key);
        }
    }
}

// ── an approval counts on one server ──────────────────────────────────────────

#[tokio::test]
async fn an_approval_for_one_server_is_useless_on_another() {
    let pair = Pair::start().await;
    let reset = json!({"action": "vm_reset", "id": "vm-win11"});
    for elsewhere in [
        on(reset.clone(), "shart"),
        reset.clone(),
        on(reset.clone(), Value::Null),
    ] {
        let here = on(reset.clone(), "tootie");
        let asked = pair.call(here.clone()).await;
        let before = pair.received().await;
        error(&call(&pair.app, "unraid", elsewhere, approve(&asked)).await);
        assert_eq!(pair.received().await, before, "a misplaced approval ran");
    }

    // Trying it elsewhere spends it, so it can't come back to its own server.
    let here = on(reset.clone(), "tootie");
    let asked = pair.call(here.clone()).await;
    error(&call(&pair.app, "unraid", on(reset, "shart"), approve(&asked)).await);
    let before = pair.received().await;
    error(&call(&pair.app, "unraid", here, approve(&asked)).await);
    assert_eq!(pair.received().await, before);
}

/// Two servers can give different things the same ID, so the name in the form has
/// to come from the server the change is for.
#[tokio::test]
async fn the_form_looks_names_up_on_the_named_server() {
    let mut other = healthy();
    let mut vms = other.payload("vms").unwrap().clone();
    vms["vms"]["domains"][0]["name"] = json!("Shart desktop");
    let id = vms["vms"]["domains"][0]["id"].clone();
    other.set_payload("vms", vms);
    let tootie = unraid(TOOTIE_KEY, healthy()).await;
    let shart = unraid(SHART_KEY, other).await;
    let config = two_servers(&tootie.uri(), &shart.uri());
    let app = router(state_with_servers(&config).unwrap());

    let reset = json!({"action": "vm_reset", "id": id});
    let asked = call(&app, "unraid", on(reset.clone(), "shart"), Value::Null).await;
    assert!(form(&asked).contains("Shart desktop"), "{}", form(&asked));
    assert!(form(&asked).contains("On server: shart"));
    assert!(tootie.received_requests().await.unwrap().is_empty());
    let asked = call(&app, "unraid", on(reset, "tootie"), Value::Null).await;
    assert!(!form(&asked).contains("Shart desktop"));
    assert!(form(&asked).contains("On server: tootie"));
}

// ── reads ─────────────────────────────────────────────────────────────────────

#[tokio::test]
async fn a_read_without_a_server_uses_the_default_and_says_so() {
    let first = Pair::start().await;
    let result = first.call(json!({"action": "docker"})).await;
    assert!(text(&result).starts_with("{\n  \"_server\": \"tootie\""));
    assert_eq!(first.received().await, (1, 0));

    let chosen = Pair::with(|config| config.default_server = Some("shart".into())).await;
    let result = chosen.call(json!({"action": "docker"})).await;
    assert!(text(&result).starts_with("{\n  \"_server\": \"shart\""));
    assert_eq!(chosen.received().await, (0, 1));
}

/// With only named servers there is no first one, and picking one by alphabet
/// would be a guess.
#[tokio::test]
async fn a_read_is_refused_when_no_server_is_the_default() {
    let pair = Pair::with(|config| {
        let mut tootie = std::mem::take(&mut config.unraid);
        tootie.name = None;
        config.servers.insert("tootie".into(), tootie);
    })
    .await;
    let message = error(&pair.call(json!({"action": "docker"})).await).to_owned();
    assert!(message.contains("shart, tootie"), "{message}");
    assert_eq!(pair.received().await, (0, 0));
    text(
        &pair
            .call(json!({"action": "docker", "server": "shart"}))
            .await,
    );
    assert_eq!(pair.received().await, (0, 1));
}

#[tokio::test]
async fn actions_about_this_program_take_no_server() {
    let pair = Pair::start().await;
    for action in ["servers_configured", "status", "help"] {
        text(&pair.call(json!({"action": action})).await);
        let refused = pair
            .call(json!({"action": action, "server": "shart"}))
            .await;
        assert!(error(&refused).contains("is not a parameter"));
    }
    // The app list is the same for every server, so a search names none.
    let refused = pair
        .call(json!({"action": "app_search", "query": "plex", "server": "shart"}))
        .await;
    assert!(error(&refused).contains("is not a parameter"));
}

// ── one dead server ───────────────────────────────────────────────────────────

#[tokio::test]
async fn an_unreachable_server_leaves_the_others_working() {
    let shart = unraid(SHART_KEY, healthy()).await;
    let config = two_servers("http://127.0.0.1:1", &shart.uri());
    let app = router(state_with_servers(&config).unwrap());
    let ask = |arguments| call(&app, "unraid", arguments, Value::Null);

    text(&ask(json!({"action": "docker", "server": "shart"})).await);
    let failed = ask(json!({"action": "docker"})).await;
    let message = text(&failed);
    assert!(message.contains("on server tootie"), "{message}");
    assert!(message.contains("UNRAID_API_URL"), "{message}");

    let overview: Value =
        serde_json::from_str(text(&ask(json!({"action": "servers_configured"})).await)).unwrap();
    let servers = overview["servers"].as_array().unwrap();
    assert_eq!(servers[0]["name"], "tootie");
    assert_eq!(servers[0]["default"], true);
    assert_eq!(servers[0]["reachable"], false);
    assert_eq!(servers[1]["name"], "shart");
    assert_eq!(servers[1]["default"], false);
    assert_eq!(servers[1]["reachable"], true);

    // The other way round, with the healthy one first.
    let config = two_servers(
        &shart.uri().replace("127.0.0.1", "localhost"),
        "http://127.0.0.1:1",
    );
    let state = state_with_servers(&config).unwrap();
    let overview = execute_tool(&state, "unraid", json!({"action": "servers_configured"})).await;
    assert_eq!(overview.unwrap()["servers"][1]["reachable"], false);
    let failed = json!({"action": "docker", "server": "shart"});
    let failed = execute_tool(&state, "unraid", failed).await.unwrap_err();
    assert!(failed.contains("UNRAID_SERVER_SHART_API_URL"), "{failed}");

    // Public endpoint: still 200, and it doesn't say which server is down.
    let response = app
        .clone()
        .oneshot(Request::get("/health").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(response.status(), 200);
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let health: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(health["status"], "degraded");
    assert_eq!(health["upstream"]["error"], "1 of 2 servers don't answer");
    assert!(!health.to_string().contains("tootie"));
}

// ── keys ──────────────────────────────────────────────────────────────────────

/// A server that answers every call with a redirect.
async fn redirecting_to(location: &str) -> MockServer {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(307).insert_header("location", location))
        .mount(&server)
        .await;
    server
}

/// Following a redirect would send the key along and run the change over there.
#[tokio::test]
async fn a_call_never_follows_a_redirect_to_another_server() {
    let shart = unraid(SHART_KEY, healthy()).await;
    let port = format!("{}/graphql", shart.uri());
    for target in [port.clone(), port.replace("127.0.0.1", "localhost")] {
        let tootie = redirecting_to(&target).await;
        let state = state_with_servers(&two_servers(&tootie.uri(), &shart.uri())).unwrap();
        for arguments in [
            json!({"action": "docker"}),
            json!({"action": "docker_restart", "id": "a1b2c3d4e5f6", "server": "tootie"}),
        ] {
            let failed = execute_tool(&state, "unraid", arguments).await;
            assert!(failed.unwrap_err().contains("307"));
        }
        execute_tool(&state, "unraid", json!({"action": "servers_configured"}))
            .await
            .unwrap();
    }
    for request in shart.received_requests().await.unwrap() {
        assert_eq!(key_of(&request), SHART_KEY);
    }
}

/// Another path on the same address can be another server behind one proxy.
#[tokio::test]
async fn a_redirect_may_only_tidy_the_address() {
    for (target, followed) in [("/graphql/", true), ("/shart/graphql", false)] {
        let tootie = MockServer::start().await;
        Mock::given(method("POST"))
            .and(wiremock::matchers::path("/graphql"))
            .respond_with(ResponseTemplate::new(307).insert_header("location", target))
            .mount(&tootie)
            .await;
        Mock::given(method("POST"))
            .and(wiremock::matchers::path(target))
            .respond_with(Upstream {
                scenario: healthy(),
                key: TOOTIE_KEY,
            })
            .mount(&tootie)
            .await;
        let config = two_servers(&tootie.uri(), "http://127.0.0.1:1");
        let state = state_with_servers(&config).unwrap();
        let result = execute_tool(&state, "unraid", json!({"action": "docker"})).await;
        assert_eq!(result.is_ok(), followed, "{target}: {result:?}");
    }
}

#[tokio::test]
async fn no_key_or_address_shows_up_in_an_answer() {
    // Each server is given the other's key, so every call is turned away.
    let tootie = unraid(SHART_KEY, healthy()).await;
    let shart = unraid(TOOTIE_KEY, healthy()).await;
    let config = two_servers(&tootie.uri(), &shart.uri());
    let app = router(state_with_servers(&config).unwrap());
    for arguments in [
        json!({"action": "docker"}),
        json!({"action": "docker", "server": "shart"}),
        json!({"action": "docker", "server": "tower"}),
        json!({"action": "vm_start", "id": "1"}),
        json!({"action": "vm_reset", "id": "1", "server": "shart"}),
        json!({"action": "servers_configured"}),
        json!({"action": "status"}),
        json!({"action": "help"}),
    ] {
        let answer = call(&app, "unraid", arguments, Value::Null)
            .await
            .to_string();
        for secret in [TOOTIE_KEY, SHART_KEY, &tootie.uri(), &shart.uri()] {
            assert!(!answer.contains(secret), "{answer}");
        }
    }
    let failed = call(
        &app,
        "unraid",
        json!({"action": "docker", "server": "shart"}),
        Value::Null,
    )
    .await;
    assert!(text(&failed).contains("UNRAID_SERVER_SHART_API_KEY"));

    let shown = format!("{config:?}");
    assert!(!shown.contains(TOOTIE_KEY) && !shown.contains(SHART_KEY));
}

// ── what clients see ──────────────────────────────────────────────────────────

async fn tools(app: &axum::Router) -> Vec<Value> {
    let listed = post(app, "", "tools/list", json!({})).await;
    listed["result"]["tools"].as_array().unwrap().clone()
}

#[tokio::test]
async fn the_schemas_say_which_actions_need_a_server() {
    let pair = Pair::with(|config| config.mcp.projection = McpProjectionMode::Both).await;
    let local = BTreeSet::from(["app_search", "servers_configured", "status", "help"]);
    let writes: BTreeSet<_> = write_action_names().into_iter().collect();
    let listed = tools(&pair.app).await;
    // This install has no host helper, so its actions aren't offered.
    let offered = all_action_names().len() - host_action_names().len();
    assert_eq!(listed.len(), offered + 1);
    for tool in listed {
        let name = tool["name"].as_str().unwrap();
        let property = &tool["inputSchema"]["properties"]["server"];
        let required = tool["inputSchema"]["required"].as_array().unwrap();
        let action = name.strip_prefix("unraid_").unwrap_or_default();
        assert_eq!(
            property["enum"] == json!(["tootie", "shart"]),
            !local.contains(action),
            "{name}: {property}"
        );
        assert_eq!(
            required.contains(&json!("server")),
            writes.contains(action),
            "{name}"
        );
    }
    // The atomic tools go through the same checks.
    let restart = json!({"id": "a1b2c3d4e5f6"});
    error(
        &call(
            &pair.app,
            "unraid_docker_restart",
            restart.clone(),
            Value::Null,
        )
        .await,
    );
    assert_eq!(pair.received().await, (0, 0));
    text(
        &call(
            &pair.app,
            "unraid_docker_restart",
            on(restart, "shart"),
            Value::Null,
        )
        .await,
    );
    assert_eq!(pair.received().await, (0, 1));
}

#[tokio::test]
async fn a_single_unnamed_server_works_as_before() {
    let server = unraid("test", healthy()).await;
    let state = state_with_upstream(&server.uri());
    let app = router(state);
    for tool in tools(&app).await {
        assert!(tool["inputSchema"]["properties"]["server"].is_null());
    }
    let ask = |arguments| call(&app, "unraid", arguments, Value::Null);
    let read: Value = serde_json::from_str(text(&ask(json!({"action": "docker"})).await)).unwrap();
    assert!(read["_server"].is_null());
    text(&ask(json!({"action": "docker_restart", "id": "a1b2c3d4e5f6"})).await);
    let asked = ask(json!({"action": "vm_reset", "id": "vm-win11"})).await;
    assert!(!form(&asked).contains("On server"));

    let before = server.received_requests().await.unwrap().len();
    let named = ask(json!({"action": "docker_restart", "id": "a1b2c3d4e5f6", "server": "tower"}));
    assert!(error(&named.await).contains("which has no name"));
    assert_eq!(server.received_requests().await.unwrap().len(), before);
}

#[tokio::test]
async fn a_single_named_server_needs_no_name_but_refuses_a_wrong_one() {
    let server = unraid(SHART_KEY, healthy()).await;
    let mut config = Config::default();
    config
        .servers
        .insert("shart".into(), api(&server.uri(), SHART_KEY));
    let app = router(state_with_servers(&config).unwrap());
    let restart = json!({"action": "docker_restart", "id": "a1b2c3d4e5f6"});
    text(&call(&app, "unraid", restart.clone(), Value::Null).await);
    error(&call(&app, "unraid", on(restart, "tootie"), Value::Null).await);
    assert_eq!(server.received_requests().await.unwrap().len(), 1);
}

// ── configuration ─────────────────────────────────────────────────────────────

fn refused(config: &Config) -> String {
    match state_with_servers(config) {
        Ok(_) => panic!("accepted {config:?}"),
        Err(error) => format!("{error:#}"),
    }
}

#[test]
fn server_lists_that_could_mislead_are_refused() {
    let good = two_servers("https://10.0.0.2", "https://10.0.0.3");
    state_with_servers(&good).unwrap();

    let mut config = good.clone();
    config.unraid.name = None;
    assert!(refused(&config).contains("UNRAID_API_NAME"));

    let mut config = good.clone();
    config.unraid.name = Some("shart".into());
    assert!(refused(&config).contains("used twice"));

    for same in [
        "https://10.0.0.2",
        "http://10.0.0.2",
        "https://10.0.0.2:443",
    ] {
        let config = two_servers("https://10.0.0.2", same);
        assert!(refused(&config).contains("same address"), "{same}");
    }
    for same in ["https://tower.local.", "https://tower.local//"] {
        let config = two_servers("https://Tower.local", same);
        assert!(refused(&config).contains("same address"), "{same}");
    }
    state_with_servers(&two_servers("http://10.0.0.2:81", "http://10.0.0.2:82")).unwrap();

    let mut config = good.clone();
    config.default_server = Some("tower".into());
    assert!(refused(&config).contains("not a configured"));

    for name in [
        "", "Shart", "sh art", "-shart", "shart-", "sh_art", "shárt", "a\nb",
    ] {
        let mut config = good.clone();
        config
            .servers
            .insert(name.into(), api("https://10.0.0.4", "k"));
        assert!(
            refused(&config).contains("Invalid Unraid server name"),
            "{name:?}"
        );
    }

    let mut config = good.clone();
    config.servers.get_mut("shart").unwrap().name = Some("other".into());
    assert!(refused(&config).contains("must not set `name`"));

    let mut config = good;
    config.servers.get_mut("shart").unwrap().api_key.clear();
    assert!(refused(&config).contains("UNRAID_SERVER_SHART_API_KEY is not set"));
}
