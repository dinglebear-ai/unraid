//! `runraid` command-line and MCP server entry point.

use anyhow::Result;
use rmcp::{ServiceExt, transport::stdio};
use std::{collections::BTreeMap, sync::Arc};
use tracing::info;

use unraid_rmcp::{
    config::{AuthMode, Config, default_data_dir},
    history::{self, History},
    host::ssh,
    mcp::{self, AppState, AuthPolicy},
    observability::Counters,
    servers::{Access, UnraidServers},
};

mod cli;

#[tokio::main]
async fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();

    match args.as_slice() {
        [f] if matches!(f.as_str(), "--help" | "-h" | "help") => {
            print_usage();
            return Ok(());
        }
        [f] if matches!(f.as_str(), "--version" | "-V" | "version") => {
            println!("unraid-rmcp {}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        // Root, and started by the Unraid plugin alone. It comes before anything
        // that reads the MCP server's settings, because it must not trust them.
        #[cfg(target_os = "linux")]
        [f, rest @ ..] if f == "host-helper" => {
            tracing_subscriber::fmt()
                .with_max_level(tracing::Level::INFO)
                .with_writer(std::io::stderr)
                .with_ansi(false)
                .init();
            return unraid_rmcp::host::helper::run(rest).await;
        }
        // Started by another server's SSH key. It reads no settings either.
        #[cfg(target_os = "linux")]
        [f] if f == "host-relay" => unraid_rmcp::host::relay::run().await,
        _ => {}
    }

    // Load ~/.unraid/.env (or /data/.env in a container) before any Config::load
    // so the binary works on bare metal without a process manager injecting env.
    // Non-overriding: explicit process env still wins.
    unraid_rmcp::config::load_dotenv();

    let stdio_mode = matches!(args.as_slice(), [c] if c == "mcp");
    let serve_mode = args.is_empty()
        || matches!(args.as_slice(), [c] if c == "serve")
        || matches!(args.as_slice(), [a, b] if a == "serve" && b == "mcp");

    // Dual logging: console (aurora-colored stderr) + JSON file.
    // In stdio/CLI modes we suppress info-level to keep stdout clean.
    if stdio_mode || !serve_mode {
        // Minimal logging for stdio/CLI: warnings only to stderr.
        tracing_subscriber::fmt()
            .with_env_filter(
                tracing_subscriber::EnvFilter::try_from_default_env()
                    .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("warn")),
            )
            .with_writer(std::io::stderr)
            .with_ansi(unraid_rmcp::logging::should_colorize())
            .try_init()
            .ok();
    } else {
        let data_dir = unraid_rmcp::config::default_data_dir();
        if let Err(e) = unraid_rmcp::logging::init_logging(&data_dir, "unraid-rmcp") {
            // Fall back to simple stderr logging if file init fails.
            eprintln!("Warning: could not init file logging: {e}");
            tracing_subscriber::fmt()
                .with_env_filter(
                    tracing_subscriber::EnvFilter::try_from_default_env()
                        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
                )
                .with_writer(std::io::stderr)
                .try_init()
                .ok();
        }
    }

    if serve_mode {
        serve_mcp().await
    } else if stdio_mode {
        serve_stdio_mcp().await
    } else {
        run_cli(args).await
    }
}

/// Returns true if `host` is a loopback bind target: the IPv4 `127.0.0.0/8`
/// range, the IPv6 loopback `::1` (bracketed or not), or `localhost`
/// (case-insensitive). Shared by `validate_bind_security` and
/// `build_auth_policy` so the no-auth guard and the auto-bypass agree on what
/// counts as loopback.
fn is_loopback_host(host: &str) -> bool {
    // Parse as an IP (covering all of 127.0.0.0/8 and ::1) rather than a string
    // prefix, so e.g. "127.evil.com" is NOT treated as loopback. Strip optional
    // IPv6 brackets first ("[::1]" -> "::1").
    let trimmed = host
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .unwrap_or(host);
    if let Ok(ip) = trimmed.parse::<std::net::IpAddr>() {
        return ip.is_loopback();
    }
    host.eq_ignore_ascii_case("localhost")
}

/// Safety guard: refuse to start if binding to a non-loopback address with auth disabled
/// unless the operator explicitly sets UNRAID_NOAUTH=true.
fn validate_bind_security(config: &Config) -> Result<()> {
    let host = &config.mcp.host;
    let is_loopback = is_loopback_host(host);
    let auth_disabled = config.mcp.no_auth;

    if !is_loopback && auth_disabled {
        let noauth_override = std::env::var("UNRAID_NOAUTH")
            .map(|v| matches!(v.to_lowercase().as_str(), "1" | "true" | "yes"))
            .unwrap_or(false);

        if !noauth_override {
            anyhow::bail!(
                "Security error: binding to non-loopback address '{}' with auth disabled.\n\
                 This exposes the MCP endpoint without any authentication.\n\
                 Options:\n\
                 1. Set UNRAID_RMCP_HOST=127.0.0.1 to restrict to local connections\n\
                 2. Remove no_auth=true / UNRAID_RMCP_DISABLE_HTTP_AUTH from your config\n\
                 3. Set UNRAID_NOAUTH=true to explicitly acknowledge this risk",
                host
            );
        }
        tracing::warn!(
            host = %host,
            "UNRAID_NOAUTH=true: starting with auth disabled on non-loopback — ensure upstream auth is in place"
        );
    }
    Ok(())
}

async fn serve_mcp() -> Result<()> {
    let config = Config::load()?;
    validate_bind_security(&config)?;
    let state = build_state(config).await?;
    history::start(&state);

    info!(
        bind = %state.config.bind_addr(),
        server_name = %state.config.server_name,
        unraid_servers = ?state.servers.names(),
        auth = ?state.auth_policy,
        "unraid-rmcp starting"
    );

    let bind = state.config.bind_addr();
    let app = mcp::router(state).layer(tower_http::trace::TraceLayer::new_for_http());
    let listener = tokio::net::TcpListener::bind(&bind).await?;
    info!(bind = %bind, "MCP HTTP server listening");

    axum::serve(listener, app.into_make_service())
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    unraid_rmcp::docker_restart::finish_restarts().await;
    Ok(())
}

async fn serve_stdio_mcp() -> Result<()> {
    // Stdio is always LoopbackDev — a trusted local pipe with no HTTP auth
    // context. Running the HTTP auth policy here yields `Mounted` (the default
    // bind host is non-loopback and `no_auth` defaults to false), and
    // `require_auth_context` then fails every tool call with "missing http
    // context" because a stdio pipe carries no `request::Parts`. Matches the
    // sibling servers (runifi, rgotify, rarcane), which hardcode this too.
    let config = Config::load()?;
    let servers = UnraidServers::new(&config)?;
    let state = AppState {
        config: config.mcp,
        auth_policy: AuthPolicy::LoopbackDev,
        servers,
        apps: Arc::default(),
        history: None,
        counters: Counters::new(),
    };
    let svc = mcp::rmcp_server(state).serve(stdio()).await?;
    let ended = svc.waiting().await;
    unraid_rmcp::docker_restart::finish_restarts().await;
    ended?;
    Ok(())
}

async fn run_cli(mut args: Vec<String>) -> Result<()> {
    let requested = cli::take_server_flag(&mut args)?;
    let (cmd, json) = cli::CliCommand::parse(&args)?;
    // Translate CLAUDE_PLUGIN_OPTION_* into UNRAID_* env vars BEFORE Config::load()
    // so the plugin hook can call the binary directly (no plugin-setup.sh wrapper).
    // unrust is template-style: check() validates the pre-loaded &Config, so the
    // mapping must happen before the load, not inside the handler.
    if matches!(cmd, cli::CliCommand::Setup(_)) {
        cli::setup::apply_plugin_options();
    }
    if requested.is_some() && !cmd.asks_one_server() {
        anyhow::bail!("--server only goes with commands that ask one Unraid server");
    }
    let config = Config::load()?;

    // Doctor does not need a live service/client connection.
    if matches!(cmd, cli::CliCommand::Doctor) {
        return cli::doctor::run_doctor(&config, json).await;
    }
    if let cli::CliCommand::Setup(command) = cmd {
        return cli::setup::run_setup(&config, command).await;
    }

    let servers = UnraidServers::new(&config)?;
    if matches!(cmd, cli::CliCommand::ServersConfigured) {
        return cli::print_servers(&servers.overview().await, json);
    }
    let access = if cmd.only_reads() {
        Access::Read
    } else {
        Access::Change
    };
    let server = servers
        .select(requested.as_deref(), access)
        .map_err(|error| anyhow::anyhow!("{error}\nUse --server <name>."))?;
    // Say which server answered when the caller left it to the default.
    if requested.is_none()
        && servers.iter().len() > 1
        && let Some(name) = server.identity.name()
    {
        eprintln!("Server: {name}");
    }
    if matches!(cmd, cli::CliCommand::HostAdd) {
        let (_, api_url, _) = server.service.raw_client_parts();
        let key = ssh::public_key(&ssh::key_file())?;
        let steps = ssh::pairing_steps(
            server.identity.name(),
            api_url,
            &server.identity.helper_variable(),
            &key,
        )?;
        println!("{steps}");
        return Ok(());
    }
    cli::run(&server.service, cmd, json).await
}

async fn build_state(config: Config) -> Result<AppState> {
    let auth_policy = build_auth_policy(&config).await?;
    let servers = UnraidServers::new(&config)?;
    // A damaged history file is no reason to go without the rest of the server.
    let history = config.mcp.history.then(|| {
        History::open(&default_data_dir().join("history.db"))
            .inspect_err(|error| tracing::error!(%error, "history is off: couldn't open its file"))
    });
    let history = history.and_then(Result::ok).map(Arc::new);
    Ok(AppState {
        config: config.mcp,
        auth_policy,
        servers,
        apps: Arc::default(),
        history,
        counters: Counters::new(),
    })
}

fn oauth_source_vars(
    config: &Config,
    vars: impl IntoIterator<Item = (String, String)>,
) -> Vec<(String, String)> {
    let mut vars = vars.into_iter().collect::<BTreeMap<_, _>>();
    let auth = &config.mcp.auth;

    vars.insert(
        "UNRAID_RMCP_AUTH_MODE".into(),
        match auth.mode {
            AuthMode::Bearer => "bearer",
            AuthMode::OAuth => "oauth",
        }
        .into(),
    );
    if let Some(value) = auth.public_url.as_deref().filter(|value| !value.is_empty()) {
        vars.insert("UNRAID_RMCP_PUBLIC_URL".into(), value.into());
    }
    if let Some(value) = auth
        .google_client_id
        .as_deref()
        .filter(|value| !value.is_empty())
    {
        vars.insert("UNRAID_RMCP_GOOGLE_CLIENT_ID".into(), value.into());
    }
    if let Some(value) = auth
        .google_client_secret
        .as_deref()
        .filter(|value| !value.is_empty())
    {
        vars.insert("UNRAID_RMCP_GOOGLE_CLIENT_SECRET".into(), value.into());
    }
    if !auth.admin_email.is_empty() {
        vars.insert(
            "UNRAID_RMCP_AUTH_ADMIN_EMAIL".into(),
            auth.admin_email.clone(),
        );
    }
    vars.insert(
        "UNRAID_RMCP_AUTH_SQLITE_PATH".into(),
        auth.sqlite_path.clone(),
    );
    vars.insert("UNRAID_RMCP_AUTH_KEY_PATH".into(), auth.key_path.clone());
    if !auth.allowed_client_redirect_uris.is_empty() {
        vars.insert(
            "UNRAID_RMCP_AUTH_ALLOWED_REDIRECT_URIS".into(),
            auth.allowed_client_redirect_uris.join(","),
        );
    }
    vars.insert(
        "UNRAID_RMCP_AUTH_ACCESS_TOKEN_TTL_SECS".into(),
        auth.access_token_ttl_secs.to_string(),
    );
    vars.insert(
        "UNRAID_RMCP_AUTH_REFRESH_TOKEN_TTL_SECS".into(),
        auth.refresh_token_ttl_secs.to_string(),
    );
    vars.insert(
        "UNRAID_RMCP_AUTH_CODE_TTL_SECS".into(),
        auth.auth_code_ttl_secs.to_string(),
    );
    vars.insert(
        "UNRAID_RMCP_AUTH_REGISTER_REQUESTS_PER_MINUTE".into(),
        auth.register_rpm.to_string(),
    );
    vars.insert(
        "UNRAID_RMCP_AUTH_AUTHORIZE_REQUESTS_PER_MINUTE".into(),
        auth.authorize_rpm.to_string(),
    );

    vars.into_iter().collect()
}

async fn build_auth_policy(config: &Config) -> Result<AuthPolicy> {
    if config.mcp.no_auth || is_loopback_host(&config.mcp.host) {
        return Ok(AuthPolicy::LoopbackDev);
    }
    if config.mcp.auth.mode == AuthMode::OAuth {
        let auth_cfg = lab_auth::config::AuthConfigBuilder::new()
            .env_prefix("UNRAID_RMCP")
            .default_data_dir(unraid_rmcp::config::default_data_dir())
            .session_cookie_name("unraid_rmcp_session")
            .scopes_supported(mcp::supported_scopes(config.mcp.allow_host_actions))
            .default_scope("unraid:read")
            .resource_path("/mcp")
            .enable_dynamic_registration(true)
            .disable_static_token_with_oauth(config.mcp.auth.disable_static_token_with_oauth)
            .build_from_sources(oauth_source_vars(config, std::env::vars()))
            .map_err(|e| anyhow::anyhow!("OAuth config error: {e}"))?;
        let auth_state = lab_auth::state::AuthState::new(auth_cfg)
            .await
            .map_err(|e| anyhow::anyhow!("OAuth state init error: {e}"))?;
        Ok(AuthPolicy::Mounted {
            auth_state: Some(Arc::new(auth_state)),
        })
    } else {
        Ok(AuthPolicy::Mounted { auth_state: None })
    }
}

fn print_usage() {
    eprintln!(
        "Usage:
  unraid [serve]                        Start MCP HTTP server
  unraid mcp                            Start MCP stdio transport
  unraid doctor [--json]                Validate environment and config
  unraid setup check                    Check plugin setup without mutating appdata
  unraid setup repair                   Create missing appdata/env setup files
  unraid setup plugin-hook [--no-repair]  Plugin hook JSON contract

Several servers:
  unraid servers-configured [--json]    Configured servers and which ones answer
  unraid --server <name> <command>      Run a command on that server. A command
                                        that changes something always needs it.
  unraid --server <name> host add       Let this server use the host helper on
                                        that server's box, over SSH

Core:
  unraid health-check [--json]          What's wrong with the server, in one report
  unraid array [--json]                 Array state, disk health, parity
  unraid disks [--json]                 Physical disks with SMART
  unraid docker [--json]                Docker containers
  unraid docker logs <id> [--tail N] [--json]
  unraid vms [--json]                   Virtual machines
  unraid server [--json]                Server identity and IPs
  unraid info [--json]                  OS, CPU, memory, versions
  unraid shares [--json]                User shares
  unraid notifications [--json]         Active alerts

System:
  unraid services [--json]              Running system services
  unraid network [--json]               Network access URLs
  unraid metrics [--json]               Live CPU, memory, temperature
  unraid vars [--json]                  System configuration variables
  unraid registration [--json]          License state and expiry
  unraid flash [--json]                 USB flash drive info

Logs:
  unraid log-files [--json]             List available log files
  unraid log <path> [--lines N] [--start-line N] [--json]

Storage:
  unraid parity-history [--json]        Past parity check results
  unraid rclone [--json]                Backup remote configurations

UPS:
  unraid ups [--json]                   UPS devices: battery, power, status
  unraid ups-config [--json]            UPS monitoring configuration

Remote access:
  unraid remote-access [--json]         WAN access config
  unraid connect [--json]               Unraid Connect status

Plugins:
  unraid plugins [--json]               Installed community plugins

Environment:
  UNRAID_API_URL                  Unraid GraphQL endpoint (required)
  UNRAID_API_KEY                  Unraid API key (required)
  UNRAID_API_SKIP_TLS_VERIFY      Skip TLS cert check
  UNRAID_API_NAME                 Name of that server, once there are more
  UNRAID_SERVERS                  Names of more servers, comma-separated. Each one
                                  has UNRAID_SERVER_<NAME>_API_URL, _API_KEY, ...
  UNRAID_DEFAULT_SERVER           Server that reads use when none is named
  UNRAID_API_TIMEOUT_SECS         Seconds to wait for one API response (default 30)
  UNRAID_RMCP_HOST                 Bind host (default 0.0.0.0)
  UNRAID_RMCP_PORT                 Bind port (default 40010)
  UNRAID_RMCP_ENABLED_TOOLS        Comma-separated MCP tool/action allowlist
  UNRAID_RMCP_DISABLED_TOOLS       Comma-separated MCP tool/action denylist
  UNRAID_RMCP_DISABLE_HTTP_AUTH    Disable MCP auth
  RUST_LOG                        Log filter"
    );
}

async fn shutdown_signal() {
    let ctrl_c = async {
        if let Err(e) = tokio::signal::ctrl_c().await {
            tracing::error!(error = %e, "CTRL+C handler failed");
            std::future::pending::<()>().await;
        }
    };

    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut s) => {
                s.recv().await;
            }
            Err(e) => {
                tracing::error!(error = %e, "SIGTERM handler failed");
                std::future::pending::<()>().await;
            }
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! { _ = ctrl_c => {}, _ = terminate => {} }
    tracing::info!("Shutdown signal received");
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use axum::{
        body::{Body, to_bytes},
        http::{Request, StatusCode, header},
    };
    use tower::ServiceExt;

    use super::{AuthMode, Config, build_state, mcp, oauth_source_vars};

    #[test]
    fn oauth_source_vars_project_configured_redirects_and_preserve_extra_env() {
        let mut config = Config::default();
        config.mcp.auth.mode = AuthMode::OAuth;
        config.mcp.auth.sqlite_path = "/tmp/unraid-auth.db".into();
        config.mcp.auth.register_rpm = 42;
        config.mcp.auth.allowed_client_redirect_uris = vec![
            "https://grok.com/connectors/oauth/callback".into(),
            "https://www.grok.com/connectors/oauth/callback".into(),
        ];

        let vars = oauth_source_vars(
            &config,
            [
                (
                    "UNRAID_RMCP_AUTH_ALLOWED_REDIRECT_URIS".to_string(),
                    "https://stale.example/callback".to_string(),
                ),
                (
                    "UNRAID_RMCP_GOOGLE_SCOPES".to_string(),
                    "openid,email".to_string(),
                ),
            ],
        )
        .into_iter()
        .collect::<BTreeMap<_, _>>();

        assert_eq!(
            vars.get("UNRAID_RMCP_AUTH_ALLOWED_REDIRECT_URIS")
                .map(String::as_str),
            Some(
                "https://grok.com/connectors/oauth/callback,https://www.grok.com/connectors/oauth/callback"
            )
        );
        assert_eq!(
            vars.get("UNRAID_RMCP_GOOGLE_SCOPES").map(String::as_str),
            Some("openid,email")
        );
        assert_eq!(
            vars.get("UNRAID_RMCP_AUTH_SQLITE_PATH").map(String::as_str),
            Some("/tmp/unraid-auth.db")
        );
        assert_eq!(
            vars.get("UNRAID_RMCP_AUTH_REGISTER_REQUESTS_PER_MINUTE")
                .map(String::as_str),
            Some("42")
        );
        assert_eq!(
            vars.get("UNRAID_RMCP_AUTH_MODE").map(String::as_str),
            Some("oauth")
        );
    }

    #[tokio::test]
    async fn hosted_grok_client_registers_with_configured_redirect() {
        let dir = tempfile::tempdir().unwrap();
        let mut config = Config::default();
        config.unraid.api_url = "http://127.0.0.1:1/graphql".into();
        config.unraid.api_key = "test-key".into();
        config.mcp.host = "0.0.0.0".into();
        config.mcp.auth.mode = AuthMode::OAuth;
        config.mcp.auth.public_url = Some("https://mcp.example.com".into());
        config.mcp.auth.google_client_id = Some("test-client-id".into());
        config.mcp.auth.google_client_secret = Some("test-client-secret".into());
        config.mcp.auth.admin_email = "admin@example.com".into();
        config.mcp.auth.sqlite_path = dir.path().join("auth.db").display().to_string();
        config.mcp.auth.key_path = dir.path().join("signing.pem").display().to_string();
        config.mcp.auth.allowed_client_redirect_uris =
            vec!["https://grok.com/connectors/oauth/callback".into()];

        let app = mcp::router(build_state(config).await.unwrap());
        let request = Request::builder()
            .method("POST")
            .uri("/register")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                serde_json::json!({
                    "client_name": "Grok",
                    "redirect_uris": ["https://grok.com/connectors/oauth/callback"],
                    "token_endpoint_auth_method": "none",
                    "grant_types": ["authorization_code", "refresh_token"],
                    "response_types": ["code"]
                })
                .to_string(),
            ))
            .unwrap();
        let response = app.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), 64 * 1024).await.unwrap();
        let registration: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert!(registration["client_id"].as_str().is_some());
    }
}
