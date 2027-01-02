//! End-to-end test of the actual `runraid` binary as a black box.
//!
//! Starts a real HTTP mock (wiremock) backed by the scenario fixtures, points the
//! compiled binary at it via `UNRAID_API_URL`, and asserts it runs and renders.
//! This covers the process / config-loading / CLI-formatter path that the
//! in-process dispatch tests skip.
//!
//! Note: this proves the binary *plumbs* data through correctly — not that a real
//! Unraid returns this shape (the mock returns our own fixtures). Only a live
//! integration test closes that gap.

use std::process::Command;

use serde_json::Value;
use unraid_rmcp::mock::Scenario;
use wiremock::{Mock, MockServer, Request, Respond, ResponseTemplate};

struct ScenarioResponder {
    scenario: Scenario,
}
impl Respond for ScenarioResponder {
    fn respond(&self, request: &Request) -> ResponseTemplate {
        let body: Value = serde_json::from_slice(&request.body).unwrap_or(Value::Null);
        let query = body.get("query").and_then(Value::as_str).unwrap_or("");
        ResponseTemplate::new(200).set_body_json(self.scenario.respond(query))
    }
}

async fn mock_server(scenario: &str) -> MockServer {
    let server = MockServer::start().await;
    Mock::given(wiremock::matchers::method("POST"))
        .respond_with(ScenarioResponder {
            scenario: Scenario::load(scenario).unwrap(),
        })
        .mount(&server)
        .await;
    server
}

/// Run the compiled `runraid` binary against the mock and return (stdout, ok).
fn run_runraid(url: &str, args: &[&str]) -> (String, bool) {
    let out = Command::new(env!("CARGO_BIN_EXE_runraid"))
        .args(args)
        .env("UNRAID_API_URL", url)
        .env("UNRAID_API_KEY", "test")
        .env("UNRAID_API_SKIP_TLS_VERIFY", "1")
        .output()
        .expect("spawn runraid");
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        out.status.success(),
    )
}

#[tokio::test]
async fn binary_renders_representative_actions() {
    let server = mock_server("healthy").await;
    let url = server.uri();

    // (cli args, a substring the human output should contain)
    let cases: &[(&[&str], &str)] = &[
        (&["array"], "Array:"),
        (&["disks"], "DEVICE"),
        (&["docker"], "container(s)"),
        (&["ups"], "Battery:"),
        (&["online"], "online"),
        (&["api-keys", "--json"], "apiKeys"),
    ];
    for (args, needle) in cases {
        let (stdout, ok) = run_runraid(&url, args);
        assert!(ok, "`runraid {args:?}` should exit 0; stdout:\n{stdout}");
        assert!(
            stdout.contains(needle),
            "`runraid {args:?}` stdout should contain {needle:?}; got:\n{stdout}"
        );
    }
}

/// Spawn `runraid mcp` with the given tool-policy env and expect a startup
/// failure: non-zero exit and the config error on stderr.
fn run_runraid_startup_failure(env: &[(&str, &str)]) -> String {
    let home = tempfile::tempdir().unwrap();
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_runraid"));
    cmd.arg("mcp")
        .env("HOME", home.path())
        .env_remove("UNRAID_HOME")
        .env("UNRAID_API_URL", "http://localhost:1/graphql")
        .env("UNRAID_API_KEY", "test")
        .env_remove("UNRAID_RMCP_ENABLED_TOOLS")
        .env_remove("UNRAID_RMCP_DISABLED_TOOLS");
    for (key, value) in env {
        cmd.env(key, value);
    }
    let out = cmd.output().expect("spawn runraid");
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(
        !out.status.success(),
        "runraid must refuse to start with env {env:?}; stderr:\n{stderr}"
    );
    stderr
}

/// A typo'd selector must fail startup loudly (fail closed) instead of
/// silently leaving the action exposed.
#[test]
fn binary_refuses_to_start_on_unknown_tool_selector() {
    let stderr = run_runraid_startup_failure(&[("UNRAID_RMCP_DISABLED_TOOLS", "unraid.dockre")]);
    assert!(
        stderr.contains("unknown selector") && stderr.contains("unraid.dockre"),
        "stderr should name the invalid selector; got:\n{stderr}"
    );
    assert!(
        stderr.contains("[mcp.tools].disabled / UNRAID_RMCP_DISABLED_TOOLS"),
        "stderr should name both config sources; got:\n{stderr}"
    );
}

/// A set, non-empty value that parses to zero selectors (separators only) must
/// also fail startup: the operator visibly set a policy that would otherwise
/// silently do nothing. (The empty string stays valid — it means unset.)
#[test]
fn binary_refuses_to_start_on_separator_only_tool_selector_value() {
    let stderr = run_runraid_startup_failure(&[("UNRAID_RMCP_DISABLED_TOOLS", ",")]);
    assert!(
        stderr.contains("UNRAID_RMCP_DISABLED_TOOLS") && stderr.contains("no selectors"),
        "stderr should explain the zero-selector value; got:\n{stderr}"
    );
}

fn run_runraid_config_failure(config: &str) -> String {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("config.toml"), config).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_runraid"))
        .arg("mcp")
        .current_dir(dir.path())
        .env("UNRAID_HOME", dir.path())
        .env("UNRAID_API_URL", "http://localhost:1/graphql")
        .env("UNRAID_API_KEY", "test")
        .env_remove("UNRAID_RMCP_ENABLED_TOOLS")
        .env_remove("UNRAID_RMCP_DISABLED_TOOLS")
        .output()
        .expect("spawn runraid");
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(
        !out.status.success(),
        "runraid must reject config {config:?}; stderr: {stderr}"
    );
    stderr
}

/// Unknown keys under `[mcp.tools]` are security-sensitive typos and must
/// fail closed instead of silently leaving actions exposed.
#[test]
fn binary_refuses_unknown_mcp_tools_toml_keys() {
    let stderr = run_runraid_config_failure("[mcp.tools]\ndisable = [\"vm_reset\"]\n");
    assert!(
        stderr.contains("unknown field") && stderr.contains("disable"),
        "parse error must identify the typo; got: {stderr}"
    );
}

#[test]
fn binary_refuses_misspelled_mcp_tools_table() {
    let stderr = run_runraid_config_failure("[mcp.tool]\ndisabled = [\"vm_reset\"]\n");
    assert!(
        stderr.contains("unknown field") && stderr.contains("tool"),
        "parse error must identify the misspelled table; got: {stderr}"
    );
}

#[test]
fn binary_refuses_malformed_dotenv_before_policy() {
    let dir = tempfile::tempdir().unwrap();
    let mut contents = vec![0xff, b'\n'];
    contents.extend_from_slice(b"UNRAID_RMCP_DISABLED_TOOLS=*\n");
    std::fs::write(dir.path().join(".env"), contents).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_runraid"))
        .arg("definitely-not-a-command")
        .env("UNRAID_HOME", dir.path())
        .env("UNRAID_API_URL", "http://localhost:1/graphql")
        .env("UNRAID_API_KEY", "test")
        .output()
        .expect("spawn runraid");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "malformed .env must fail closed");
    assert!(
        stderr.contains("failed to parse .env"),
        "stderr must identify the malformed file; got: {stderr}"
    );
}

#[tokio::test]
async fn binary_passes_id_argument() {
    let server = mock_server("healthy").await;
    let (stdout, ok) = run_runraid(&server.uri(), &["api-key", "abc123:key-001", "--json"]);
    assert!(ok, "api-key lookup should exit 0; stdout:\n{stdout}");
    assert!(stdout.contains("apiKey"), "got:\n{stdout}");
}

// ── several servers ───────────────────────────────────────────────────────────

/// Run the binary in an empty home and folder with only the given variables.
fn run_clean(dir: &std::path::Path, args: &[&str], env: &[(&str, &str)]) -> (String, String, bool) {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_runraid"));
    cmd.args(args)
        .current_dir(dir)
        .env_clear()
        .env("HOME", dir)
        .env("UNRAID_HOME", dir);
    for (key, value) in env {
        cmd.env(key, value);
    }
    let out = cmd.output().expect("spawn runraid");
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
        out.status.success(),
    )
}

async fn calls_to(server: &MockServer) -> usize {
    server.received_requests().await.unwrap().len()
}

#[tokio::test]
async fn cli_commands_go_to_the_named_server() {
    let (tootie, shart) = (mock_server("healthy").await, mock_server("healthy").await);
    let (tootie_url, shart_url) = (tootie.uri(), shart.uri());
    let env = [
        ("UNRAID_API_NAME", "tootie"),
        ("UNRAID_API_URL", tootie_url.as_str()),
        ("UNRAID_API_KEY", "tootie-key"),
        ("UNRAID_SERVERS", "shart"),
        ("UNRAID_SERVER_SHART_API_URL", shart_url.as_str()),
        ("UNRAID_SERVER_SHART_API_KEY", "shart-key"),
    ];
    let home = tempfile::tempdir().unwrap();
    let run = |args: &[&str]| run_clean(home.path(), args, &env);

    // A read without a server uses the first one and says so, away from stdout.
    let (stdout, stderr, ok) = run(&["online", "--json"]);
    assert!(ok, "{stderr}");
    assert!(stderr.contains("Server: tootie") && !stdout.contains("tootie"));
    assert_eq!((calls_to(&tootie).await, calls_to(&shart).await), (1, 0));

    for args in [
        &["--server", "shart", "docker-restart", "a1b2c3d4e5f6"][..],
        &["docker-restart", "a1b2c3d4e5f6", "--server=shart"],
    ] {
        let (_, stderr, ok) = run(args);
        assert!(ok, "{stderr}");
    }
    assert_eq!((calls_to(&tootie).await, calls_to(&shart).await), (1, 2));
    for request in shart.received_requests().await.unwrap() {
        assert_eq!(request.headers["x-api-key"], "shart-key");
    }

    for args in [
        &["docker-restart", "a1b2c3d4e5f6"][..],
        &["parity-check-start"],
        &["parity-check-start", "--sever", "shart"],
        &["docker-restart", "a1b2c3d4e5f6", "--server", "tower"],
        &["docker-restart", "a1b2c3d4e5f6", "--server"],
        &["docker-restart", "a1b2c3d4e5f6", "--server="],
        &["--server", "tootie", "vm-stop", "x", "--server", "shart"],
        &["doctor", "--server", "shart"],
    ] {
        let (_, stderr, ok) = run(args);
        assert!(!ok, "{args:?} must be refused; stderr:\n{stderr}");
    }
    assert_eq!((calls_to(&tootie).await, calls_to(&shart).await), (1, 2));

    let (stdout, _, ok) = run(&["servers-configured"]);
    assert!(ok && stdout.contains("tootie") && stdout.contains("shart"));

    // Pairing names one server, asks nothing of it, and keeps the key it made.
    assert!(!run(&["host", "add"]).2);
    let (first, stderr, ok) = run(&["--server", "shart", "host", "add"]);
    assert!(ok, "{stderr}");
    let link = format!("{shart_url}/Settings/UnraidMCP?pair=ssh-ed25519+");
    assert!(first.contains(&link), "{first}");
    assert!(first.contains("UNRAID_SERVER_SHART_HELPER_SSH="), "{first}");
    assert_eq!(run(&["--server", "shart", "host", "add"]).0, first);

    // What the box's page gives back has to be whole, or nothing starts.
    let mut env = env.to_vec();
    env.push(("UNRAID_SERVER_SHART_HELPER_SSH", "shart.lan:22"));
    let (_, stderr, ok) = run_clean(home.path(), &["servers-configured"], &env);
    assert!(
        !ok && stderr.contains("UNRAID_SERVER_SHART_HELPER_SSH"),
        "{stderr}"
    );
}

#[tokio::test]
async fn servers_can_come_from_config_toml_with_keys_from_the_environment() {
    let shart = mock_server("healthy").await;
    let home = tempfile::tempdir().unwrap();
    std::fs::write(
        home.path().join("config.toml"),
        format!(
            "default_server = \"shart\"\n\
             [servers.shart]\napi_url = \"{}\"\n\
             [servers.backup-box]\napi_url = \"http://127.0.0.1:1\"\napi_key = \"b\"\n",
            shart.uri()
        ),
    )
    .unwrap();
    let key = ("UNRAID_SERVER_SHART_API_KEY", "shart-key");
    let (stdout, stderr, ok) = run_clean(home.path(), &["online", "--json"], &[key]);
    assert!(ok && stdout.contains("online"), "{stderr}");
    assert_eq!(calls_to(&shart).await, 1);

    // The variable for a name with a hyphen.
    let moved = ("UNRAID_SERVER_BACKUP_BOX_API_URL", &*shart.uri());
    let args = ["online", "--server", "backup-box"];
    let (_, stderr, ok) = run_clean(home.path(), &args, &[key, moved]);
    assert!(!ok && stderr.contains("same address"), "{stderr}");

    // UNRAID_SERVERS adds to the tables, so it can't drop one by leaving it out.
    let listed = ("UNRAID_SERVERS", "third");
    let third = ("UNRAID_SERVER_THIRD_API_URL", "http://127.0.0.1:2");
    let third_key = ("UNRAID_SERVER_THIRD_API_KEY", "c");
    let args = ["docker-restart", "x"];
    let (_, stderr, ok) = run_clean(home.path(), &args, &[key, listed, third, third_key]);
    let all = "Configured servers: backup-box, shart, third.";
    assert!(!ok && stderr.contains(all), "{stderr}");
}

/// Without this, a change that names no server would run on the one that's left.
#[tokio::test]
async fn settings_for_an_unlisted_server_stop_the_start() {
    let tootie = mock_server("healthy").await;
    let url = tootie.uri();
    let home = tempfile::tempdir().unwrap();
    let env = [
        ("UNRAID_API_URL", url.as_str()),
        ("UNRAID_API_KEY", "k"),
        ("UNRAID_SERVER_SHART_API_URL", "http://127.0.0.1:1"),
        ("UNRAID_SERVER_SHART_API_KEY", "0therkey"),
    ];
    for args in [
        &["docker-restart", "x"][..],
        &["online"],
        &["mcp"],
        &["serve"],
    ] {
        let (_, stderr, ok) = run_clean(home.path(), args, &env);
        assert!(
            !ok && stderr.contains("UNRAID_SERVER_SHART_API_KEY"),
            "{stderr}"
        );
        assert!(!stderr.contains("0therkey"), "{stderr}");
    }
    assert_eq!(calls_to(&tootie).await, 0);
}

/// A broken setting is often a badly quoted key, so the message may name the
/// setting but not show the line.
#[test]
fn startup_errors_never_show_a_key() {
    const KEY: &str = "5ecre7key";
    for broken in [
        format!("[servers.shart]\napi_key = {KEY}\n"),
        "[servers.shart]\napi_key = 573773\n".to_owned(),
        format!("[servers.shart]\napi_key = [\"{KEY}\"]\n"),
        format!("[servers.shart]\napi_key = \"{KEY}\"\nurl = \"x\"\n"),
        format!("[unraid]\napi_key = \"{KEY}\n"),
        format!("[servers]\nshart = \"{KEY}\"\n"),
    ] {
        let home = tempfile::tempdir().unwrap();
        std::fs::write(home.path().join("config.toml"), &broken).unwrap();
        let (stdout, stderr, ok) = run_clean(home.path(), &["online"], &[]);
        assert!(!ok && stderr.contains("config.toml"), "{broken}: {stderr}");
        assert!(
            !format!("{stdout}{stderr}").contains(KEY) && !stderr.contains("573773"),
            "{broken}: {stderr}"
        );
    }
    for broken in [
        format!("UNRAID_SERVER_SHART_API_KEY={KEY} \"x\n"),
        format!("UNRAID_SERVER_SHART_API_KEY='{KEY}\n"),
        format!("{KEY}\n"),
    ] {
        let home = tempfile::tempdir().unwrap();
        std::fs::write(home.path().join(".env"), &broken).unwrap();
        let (_, stderr, ok) = run_clean(home.path(), &["online"], &[]);
        assert!(!ok && stderr.contains(".env"), "{broken}: {stderr}");
        assert!(!stderr.contains(KEY), "{broken}: {stderr}");
    }
}

#[tokio::test]
async fn logs_never_show_a_key() {
    let shart = mock_server("healthy").await;
    let url = shart.uri();
    let home = tempfile::tempdir().unwrap();
    let env = [
        ("UNRAID_SERVERS", "shart"),
        ("UNRAID_SERVER_SHART_API_URL", url.as_str()),
        ("UNRAID_SERVER_SHART_API_KEY", "5ecre7key"),
        ("RUST_LOG", "trace"),
    ];
    let (_, stderr, ok) = run_clean(home.path(), &["online"], &env);
    assert!(ok && stderr.contains("TRACE"), "{stderr}");
    assert!(!stderr.contains("5ecre7key"), "{stderr}");
}

/// `setup repair` rewrites `.env` from what it loaded.
#[test]
fn setup_repair_keeps_every_server() {
    let home = tempfile::tempdir().unwrap();
    let settings = [
        "UNRAID_API_NAME=tootie",
        "UNRAID_API_URL=https://10.0.0.2/graphql",
        "UNRAID_API_KEY=k1",
        "UNRAID_API_SKIP_TLS_VERIFY=true",
        "UNRAID_DEFAULT_SERVER=shart",
        "UNRAID_SERVERS=backup-box,shart",
        "UNRAID_SERVER_BACKUP_BOX_API_URL=https://10.0.0.4/graphql",
        "UNRAID_SERVER_BACKUP_BOX_API_KEY=k3",
        "UNRAID_SERVER_BACKUP_BOX_API_SKIP_TLS_VERIFY=false",
        "UNRAID_SERVER_BACKUP_BOX_API_CA_BUNDLE=/ca.pem",
        "UNRAID_SERVER_BACKUP_BOX_API_TIMEOUT_SECS=30",
        "UNRAID_SERVER_SHART_API_URL=https://10.0.0.3/graphql",
        "UNRAID_SERVER_SHART_API_KEY=k2",
        "UNRAID_SERVER_SHART_API_SKIP_TLS_VERIFY=true",
        "UNRAID_RMCP_TOKEN=t",
    ];
    // Settings that `.env` overrides must still be overridden after the rewrite.
    let table = "[servers.backup-box]\nskip_tls_verify = true\ntimeout_secs = 90\n";
    std::fs::write(home.path().join("config.toml"), table).unwrap();
    let env_file = home.path().join(".env");
    std::fs::write(&env_file, settings.join("\n")).unwrap();
    let (stdout, stderr, ok) = run_clean(home.path(), &["setup", "repair"], &[]);
    assert!(ok, "{stdout}{stderr}");
    let written = std::fs::read_to_string(&env_file).unwrap();
    for setting in settings {
        assert!(
            written.lines().any(|line| line == setting),
            "{setting} is gone:\n{written}"
        );
    }
}

#[tokio::test]
async fn doctor_checks_each_server_with_its_own_key() {
    let (tootie, shart) = (mock_server("healthy").await, mock_server("healthy").await);
    let away = MockServer::start().await;
    Mock::given(wiremock::matchers::method("POST"))
        .respond_with(ResponseTemplate::new(307).insert_header("location", shart.uri()))
        .mount(&away)
        .await;
    let (tootie_url, shart_url, away_url) = (tootie.uri(), shart.uri(), away.uri());
    let home = tempfile::tempdir().unwrap();
    let env = [
        ("UNRAID_API_NAME", "tootie"),
        ("UNRAID_API_URL", tootie_url.as_str()),
        ("UNRAID_API_KEY", "tootie-key"),
        ("UNRAID_SERVERS", "shart,away"),
        ("UNRAID_SERVER_SHART_API_URL", shart_url.as_str()),
        ("UNRAID_SERVER_SHART_API_KEY", "shart-key"),
        ("UNRAID_SERVER_AWAY_API_URL", away_url.as_str()),
        ("UNRAID_SERVER_AWAY_API_KEY", "away-key"),
    ];
    let (stdout, stderr, _) = run_clean(home.path(), &["doctor", "--json"], &env);
    for (server, key) in [
        (&tootie, "tootie-key"),
        (&shart, "shart-key"),
        (&away, "away-key"),
    ] {
        let received = server.received_requests().await.unwrap();
        assert_eq!(received.len(), 1);
        assert_eq!(received[0].headers["x-api-key"], key);
    }
    let checks: Value = serde_json::from_str(&stdout).unwrap();
    let reachable = |name: &str| {
        let wanted = format!("Upstream reachable ({name})");
        let checks = checks.as_array().unwrap();
        checks.iter().find(|check| check["name"] == wanted).unwrap()["ok"].clone()
    };
    assert_eq!(reachable("shart"), true);
    assert_eq!(reachable("away"), false);
    assert!(!format!("{stdout}{stderr}").contains("-key"));
}

/// The settings page writes this command into root's SSH keys, so its name is fixed.
#[cfg(target_os = "linux")]
#[test]
fn the_relay_says_when_there_is_no_helper() {
    let home = tempfile::tempdir().unwrap();
    let (_, stderr, ok) = run_clean(home.path(), &["host-relay"], &[]);
    assert!(
        !ok && stderr.contains("isn't running on this box"),
        "{stderr}"
    );
}
