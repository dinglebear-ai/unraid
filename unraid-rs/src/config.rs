use std::collections::{BTreeMap, HashSet};
use std::num::NonZeroU64;

use anyhow::Context;

use serde::{Deserialize, Serialize};

use crate::{
    host::client::HelperConfig,
    servers::{ServerIdentity, validate_servers},
};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    /// Server that reads use when the caller names none (UNRAID_DEFAULT_SERVER).
    /// Without it that is the server in `[unraid]`. Changes never use it.
    pub default_server: Option<String>,
    pub mcp: McpConfig,
    /// The first Unraid server, and for most installs the only one.
    pub unraid: UnraidConfig,
    /// More Unraid servers by name (UNRAID_SERVERS, UNRAID_SERVER_<NAME>_API_*).
    pub servers: BTreeMap<String, UnraidConfig>,
}

/// How to reach one Unraid server's GraphQL API.
///
/// `[unraid]` and every `[servers.<name>]` take the same settings. The variables
/// below are for `[unraid]`; `shart` uses UNRAID_SERVER_SHART_API_URL and so on.
#[derive(Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct UnraidConfig {
    /// Name for the server in `[unraid]` (UNRAID_API_NAME). Only needed once
    /// `[servers]` holds others. A `[servers.<name>]` table must not set it.
    pub name: Option<String>,
    /// Full GraphQL endpoint URL (UNRAID_API_URL)
    pub api_url: String,
    /// API key for the `x-api-key` header (UNRAID_API_KEY)
    pub api_key: String,
    /// Skip TLS certificate verification (UNRAID_API_SKIP_TLS_VERIFY)
    pub skip_tls_verify: bool,
    /// Path to an extra PEM CA bundle to trust (UNRAID_API_CA_BUNDLE).
    ///
    /// This is the verifying counterpart to `skip_tls_verify`: it lets a
    /// self-signed or private-CA endpoint be trusted *without* disabling
    /// verification. The Python server accepted a bundle path in
    /// `UNRAID_VERIFY_SSL`, so upgraded plugin installs migrate onto this key.
    pub ca_bundle: Option<String>,
    /// Seconds to wait for a complete response to one request
    /// (UNRAID_API_TIMEOUT_SECS). Zero is rejected: it would fail every request.
    ///
    /// The default stays below the MCP TypeScript SDK's 60s request timeout, so
    /// a slow mutation returns our own "may still be running" error instead of
    /// the client's generic one. Raise both together to wait out image pulls.
    pub timeout_secs: NonZeroU64,
    /// The helper on the box this program runs on (UNRAID_HELPER_SOCKET). Only
    /// `[unraid]` takes it, whichever server that box is.
    pub helper: HelperConfig,
}

impl std::fmt::Debug for UnraidConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let key = if self.api_key.is_empty() {
            "(not set)"
        } else {
            "(hidden)"
        };
        f.debug_struct("UnraidConfig")
            .field("name", &self.name)
            .field("api_url", &self.api_url)
            .field("api_key", &key)
            .field("skip_tls_verify", &self.skip_tls_verify)
            .field("ca_bundle", &self.ca_bundle)
            .field("timeout_secs", &self.timeout_secs)
            .finish()
    }
}

impl Default for UnraidConfig {
    fn default() -> Self {
        Self {
            name: None,
            api_url: String::new(),
            api_key: String::new(),
            skip_tls_verify: false,
            ca_bundle: None,
            timeout_secs: default_api_timeout_secs(),
            helper: HelperConfig::default(),
        }
    }
}

/// MCP HTTP server configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct McpConfig {
    #[serde(default = "default_mcp_host")]
    pub host: String,
    #[serde(default = "default_mcp_port")]
    pub port: u16,
    #[serde(default = "default_server_name")]
    pub server_name: String,
    /// Disable auth entirely (only legal when bound to loopback)
    pub no_auth: bool,
    /// Static bearer token (UNRAID_RMCP_TOKEN)
    pub api_token: Option<String>,
    pub allowed_hosts: Vec<String>,
    pub allowed_origins: Vec<String>,
    /// MCP tool projection exposed at the protocol boundary.
    pub projection: McpProjectionMode,
    /// Granular MCP tool/action exposure policy.
    pub tools: McpToolsConfig,
    /// Let this server grant the `unraid:host` scope, which host helper actions
    /// need (UNRAID_RMCP_ALLOW_HOST_ACTIONS). The static bearer token then
    /// carries it, and an OAuth client may ask for it. Off by default, so a
    /// token issued before the owner turned this on gains nothing.
    pub allow_host_actions: bool,
    /// Keep readings and changes to settings in the data directory
    /// (UNRAID_RMCP_HISTORY). Only the HTTP server records.
    pub history: bool,
    pub auth: AuthConfig,
}

impl McpConfig {
    pub fn bind_addr(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }
}

/// Granular MCP tool/action filtering (nested under `[mcp.tools]`).
///
/// An empty `enabled` list means all tools/actions are eligible. Entries in
/// `disabled` always win. Selectors may be `*`, `unraid`, `unraid.*`, a
/// bare action such as `docker_logs`, or a qualified action such as
/// `unraid.docker_logs`.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum McpProjectionMode {
    /// Existing single `unraid(action=...)` tool.
    #[default]
    Legacy,
    /// One focused MCP tool per enabled action.
    Atomic,
    /// Publish legacy and atomic projections during migration.
    Both,
}

fn parse_mcp_projection_mode(value: &str) -> anyhow::Result<McpProjectionMode> {
    match value.trim().to_ascii_lowercase().as_str() {
        "legacy" => Ok(McpProjectionMode::Legacy),
        "atomic" => Ok(McpProjectionMode::Atomic),
        "both" => Ok(McpProjectionMode::Both),
        other => {
            anyhow::bail!("UNRAID_RMCP_PROJECTION: expected legacy, atomic, or both; got {other:?}")
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
pub struct McpToolsConfig {
    pub enabled: Vec<String>,
    pub disabled: Vec<String>,
}

/// OAuth / auth sub-config (nested under `[mcp.auth]` in config.toml)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct AuthConfig {
    pub mode: AuthMode,
    pub public_url: Option<String>,
    pub google_client_id: Option<String>,
    pub google_client_secret: Option<String>,
    pub admin_email: String,
    pub allowed_emails: Vec<String>,
    pub sqlite_path: String,
    pub key_path: String,
    pub access_token_ttl_secs: u64,
    pub refresh_token_ttl_secs: u64,
    pub auth_code_ttl_secs: u64,
    pub register_rpm: u32,
    pub authorize_rpm: u32,
    pub disable_static_token_with_oauth: bool,
    pub allowed_client_redirect_uris: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum AuthMode {
    #[default]
    Bearer,
    OAuth,
}

// ── defaults ──────────────────────────────────────────────────────────────────

fn data_dir_from_sources(
    unraid_home: Option<std::ffi::OsString>,
    is_container: bool,
    home: Option<std::ffi::OsString>,
) -> std::path::PathBuf {
    if let Some(path) = unraid_home.filter(|value| !value.is_empty()) {
        return std::path::PathBuf::from(path);
    }
    if is_container {
        return std::path::PathBuf::from("/data");
    }
    std::path::PathBuf::from(home.unwrap_or_else(|| std::ffi::OsString::from("/tmp")))
        .join(".unraid")
}

/// Returns the data directory. `UNRAID_HOME` is an explicit override used by
/// native service integrations such as the Unraid plugin; otherwise containers
/// use `/data` and local installs use `~/.unraid/`.
/// Container detection checks for `/.dockerenv` or `RUNNING_IN_CONTAINER`.
pub fn default_data_dir() -> std::path::PathBuf {
    let unraid_home = std::env::var_os("UNRAID_HOME");
    let is_container = std::path::Path::new("/.dockerenv").exists()
        || std::env::var("RUNNING_IN_CONTAINER")
            .map(|v| matches!(v.to_lowercase().as_str(), "1" | "true" | "yes"))
            .unwrap_or(false);
    let home = std::env::var_os("HOME");

    if unraid_home.as_ref().is_none_or(|value| value.is_empty()) && !is_container && home.is_none()
    {
        tracing::warn!(
            "HOME is not set; falling back to /tmp for the data directory — secrets \
             (.env, auth.db, JWT key) will be world-readable and non-persistent. \
             Set HOME (or run in a container, which uses /data) to fix this."
        );
    }

    data_dir_from_sources(unraid_home, is_container, home)
}

/// Load `<UNRAID_HOME>/.env` when explicitly configured, otherwise
/// `~/.unraid/.env` (or `/data/.env` in a container), into the process
/// environment if present.
///
/// A missing file is ignored, and existing NON-EMPTY env vars are not
/// overridden — values injected by docker-compose/systemd or plugin config still
/// take precedence. Empty process values are treated as placeholders and may be
/// filled from `.env`, preventing optional plugin entries from masking persisted
/// credentials or tool policy. A present but malformed file is fatal so a parse
/// error cannot silently skip a later deny rule or credential. Call once at
/// startup before `Config::load`. A symlinked `.env` is refused (the dir holds
/// secrets; mirrors axon).
pub fn load_dotenv() {
    let env_path = default_data_dir().join(".env");
    match std::fs::symlink_metadata(&env_path) {
        Ok(md) if md.file_type().is_symlink() => {
            eprintln!(
                "error: refusing to load symlinked .env at {} (potential symlink attack)",
                env_path.display()
            );
            std::process::exit(1);
        }
        Ok(_) => {
            if let Err(error) = load_dotenv_file(&env_path) {
                eprintln!(
                    "error: failed to parse .env at {}: {}",
                    env_path.display(),
                    dotenv_problem(&error)
                );
                std::process::exit(1);
            }
        }
        Err(_) => {}
    }
}

/// Say what is wrong with a `.env` file. The usual error quotes the whole line,
/// which can be a key, so this one gives at most the variable's name.
fn dotenv_problem(error: &dotenvy::Error) -> String {
    match error {
        dotenvy::Error::LineParse(line, _) => {
            let name = line.split_once('=').map(|(name, _)| name.trim());
            let is_name = |name: &&str| {
                !name.is_empty()
                    && name.bytes().all(|byte| {
                        byte.is_ascii_uppercase() || byte.is_ascii_digit() || byte == b'_'
                    })
            };
            match name.filter(is_name) {
                Some(name) => format!("the value of {name} is not valid. Put it in single quotes."),
                None => "a line is not in the form NAME=value".to_owned(),
            }
        }
        other => other.to_string(),
    }
}

fn load_dotenv_file(path: &std::path::Path) -> Result<(), dotenvy::Error> {
    let iter = dotenvy::from_path_iter(path)?;
    let mut seen = HashSet::new();
    for item in iter {
        let (key, value) = item?;
        // Match dotenvy's normal first-declaration-wins behavior.
        if !seen.insert(key.clone()) {
            continue;
        }
        let should_set = std::env::var_os(&key).is_none_or(|existing| existing.is_empty());
        if should_set {
            // SAFETY: load_dotenv() runs once during process startup, before any
            // worker threads or async tasks are created, so environment mutation
            // cannot race another thread.
            unsafe { std::env::set_var(key, value) };
        }
    }
    Ok(())
}

fn default_api_timeout_secs() -> NonZeroU64 {
    const { NonZeroU64::new(30).unwrap() }
}
fn default_mcp_host() -> String {
    "0.0.0.0".into()
}
fn default_mcp_port() -> u16 {
    40010
}
fn default_server_name() -> String {
    "unraid-rmcp".into()
}
fn default_auth_sqlite_path() -> String {
    default_data_dir()
        .join("auth.db")
        .to_string_lossy()
        .into_owned()
}
fn default_auth_key_path() -> String {
    default_data_dir()
        .join("auth-jwt.pem")
        .to_string_lossy()
        .into_owned()
}
fn default_access_token_ttl_secs() -> u64 {
    3600
}
fn default_refresh_token_ttl_secs() -> u64 {
    86400 * 30
}
fn default_auth_code_ttl_secs() -> u64 {
    300
}
fn default_register_rpm() -> u32 {
    10
}
fn default_authorize_rpm() -> u32 {
    60
}

impl Default for McpConfig {
    fn default() -> Self {
        Self {
            host: default_mcp_host(),
            port: default_mcp_port(),
            server_name: default_server_name(),
            no_auth: false,
            api_token: None,
            allowed_hosts: Vec::new(),
            allowed_origins: Vec::new(),
            projection: McpProjectionMode::default(),
            tools: McpToolsConfig::default(),
            allow_host_actions: false,
            history: false,
            auth: AuthConfig::default(),
        }
    }
}

impl Default for AuthConfig {
    fn default() -> Self {
        Self {
            mode: AuthMode::default(),
            public_url: None,
            google_client_id: None,
            google_client_secret: None,
            admin_email: String::new(),
            allowed_emails: Vec::new(),
            sqlite_path: default_auth_sqlite_path(),
            key_path: default_auth_key_path(),
            access_token_ttl_secs: default_access_token_ttl_secs(),
            refresh_token_ttl_secs: default_refresh_token_ttl_secs(),
            auth_code_ttl_secs: default_auth_code_ttl_secs(),
            register_rpm: default_register_rpm(),
            authorize_rpm: default_authorize_rpm(),
            disable_static_token_with_oauth: true,
            allowed_client_redirect_uris: Vec::new(),
        }
    }
}

// ── Config loading ────────────────────────────────────────────────────────────

impl Config {
    pub fn load() -> anyhow::Result<Self> {
        let mut config = Config::default();

        match std::fs::read_to_string("config.toml") {
            Ok(contents) => {
                config = parse_config_toml(&contents)?;
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(anyhow::anyhow!("Failed to read config.toml: {e}")),
        }

        // Env overrides (UNRAID_RMCP_* prefix)
        env_str("UNRAID_RMCP_HOST", &mut config.mcp.host);
        env_parse("UNRAID_RMCP_PORT", &mut config.mcp.port)?;
        env_bool("UNRAID_RMCP_NO_AUTH", &mut config.mcp.no_auth)?;
        env_opt_str("UNRAID_RMCP_TOKEN", &mut config.mcp.api_token);
        env_list("UNRAID_RMCP_ALLOWED_HOSTS", &mut config.mcp.allowed_hosts);
        env_list(
            "UNRAID_RMCP_ALLOWED_ORIGINS",
            &mut config.mcp.allowed_origins,
        );
        if let Ok(value) = std::env::var("UNRAID_RMCP_PROJECTION")
            && !value.is_empty()
        {
            config.mcp.projection = parse_mcp_projection_mode(&value)?;
        }
        env_tool_selector_list("UNRAID_RMCP_ENABLED_TOOLS", &mut config.mcp.tools.enabled)?;
        env_tool_selector_list("UNRAID_RMCP_DISABLED_TOOLS", &mut config.mcp.tools.disabled)?;
        env_bool(
            "UNRAID_RMCP_ALLOW_HOST_ACTIONS",
            &mut config.mcp.allow_host_actions,
        )?;
        env_bool("UNRAID_RMCP_HISTORY", &mut config.mcp.history)?;
        env_opt_str("UNRAID_RMCP_PUBLIC_URL", &mut config.mcp.auth.public_url);
        env_str(
            "UNRAID_RMCP_AUTH_ADMIN_EMAIL",
            &mut config.mcp.auth.admin_email,
        );
        env_opt_str(
            "UNRAID_RMCP_GOOGLE_CLIENT_ID",
            &mut config.mcp.auth.google_client_id,
        );
        env_opt_str(
            "UNRAID_RMCP_GOOGLE_CLIENT_SECRET",
            &mut config.mcp.auth.google_client_secret,
        );
        env_str(
            "UNRAID_RMCP_AUTH_SQLITE_PATH",
            &mut config.mcp.auth.sqlite_path,
        );
        env_str("UNRAID_RMCP_AUTH_KEY_PATH", &mut config.mcp.auth.key_path);
        env_list(
            "UNRAID_RMCP_AUTH_ALLOWED_REDIRECT_URIS",
            &mut config.mcp.auth.allowed_client_redirect_uris,
        );
        env_parse(
            "UNRAID_RMCP_AUTH_ACCESS_TOKEN_TTL_SECS",
            &mut config.mcp.auth.access_token_ttl_secs,
        )?;
        env_parse(
            "UNRAID_RMCP_AUTH_REFRESH_TOKEN_TTL_SECS",
            &mut config.mcp.auth.refresh_token_ttl_secs,
        )?;
        env_parse(
            "UNRAID_RMCP_AUTH_CODE_TTL_SECS",
            &mut config.mcp.auth.auth_code_ttl_secs,
        )?;
        env_parse(
            "UNRAID_RMCP_AUTH_REGISTER_REQUESTS_PER_MINUTE",
            &mut config.mcp.auth.register_rpm,
        )?;
        env_parse(
            "UNRAID_RMCP_AUTH_AUTHORIZE_REQUESTS_PER_MINUTE",
            &mut config.mcp.auth.authorize_rpm,
        )?;
        if let Ok(v) = std::env::var("UNRAID_RMCP_AUTH_MODE")
            && !v.is_empty()
        {
            config.mcp.auth.mode = match v.to_lowercase().as_str() {
                "oauth" => AuthMode::OAuth,
                _ => AuthMode::Bearer,
            };
        }

        // Unraid API, first server and then the named ones
        env_opt_str("UNRAID_API_NAME", &mut config.unraid.name);
        env_api(&ServerIdentity::first(None), &mut config.unraid)?;
        env_opt_str("UNRAID_DEFAULT_SERVER", &mut config.default_server);
        config.default_server.take_if(|name| name.is_empty());
        env_servers(&mut config.servers)?;
        if let Some(socket) = std::env::var_os("UNRAID_HELPER_SOCKET")
            && !socket.is_empty()
        {
            config.unraid.helper.socket = Some(socket.into());
        }
        validate_servers(&config)?;

        // Honour UNRAID_RMCP_DISABLE_HTTP_AUTH from the existing .env
        if std::env::var("UNRAID_RMCP_DISABLE_HTTP_AUTH")
            .map(|v| matches!(v.to_lowercase().as_str(), "1" | "true" | "yes"))
            .unwrap_or(false)
        {
            config.mcp.no_auth = true;
        }

        // UNRAID_NOAUTH=true is the explicit "I know what I'm doing" override
        // that bypasses the non-loopback bind safety check in main.rs.
        // It does NOT set no_auth itself — it merely permits it.
        // (auth gating is handled in build_auth_policy; this flag is read in main.rs)

        crate::mcp::validate_tool_config(&config.mcp.tools)
            .map_err(|error| anyhow::anyhow!("Invalid MCP tool configuration: {error}"))?;

        Ok(config)
    }
}

/// Parse `config.toml`. The usual error quotes the line it stopped at or the value
/// it didn't expect, and either can be a key, so this one only says where it is and
/// what belongs there.
fn parse_config_toml(contents: &str) -> anyhow::Result<Config> {
    toml::from_str(contents).map_err(|error| {
        let line = error
            .span()
            .map(|span| {
                let before = &contents.as_bytes()[..span.start.min(contents.len())];
                let line = before.iter().filter(|byte| **byte == b'\n').count() + 1;
                format!(" at line {line}")
            })
            .unwrap_or_default();
        let problem = match error.message() {
            quoted
                if quoted.starts_with("invalid type:") || quoted.starts_with("invalid value:") =>
            {
                let expected = quoted.rsplit_once(", expected ").map(|(_, rest)| rest);
                format!(
                    "wrong kind of value, expected {}",
                    expected.unwrap_or("another")
                )
            }
            other => other.to_owned(),
        };
        anyhow::anyhow!("Failed to parse config.toml{line}: {problem}")
    })
}

// ── env helpers ───────────────────────────────────────────────────────────────

fn env_api(server: &ServerIdentity, api: &mut UnraidConfig) -> anyhow::Result<()> {
    env_str(&server.variable("URL"), &mut api.api_url);
    env_str(&server.variable("KEY"), &mut api.api_key);
    env_bool(
        &server.variable("SKIP_TLS_VERIFY"),
        &mut api.skip_tls_verify,
    )?;
    env_opt_str(&server.variable("CA_BUNDLE"), &mut api.ca_bundle);
    let helper = server.helper_variable();
    if let Some(value) = std::env::var(&helper)
        .ok()
        .filter(|value| !value.is_empty())
    {
        let target = value
            .parse()
            .with_context(|| format!("{helper} is not valid"))?;
        api.helper.ssh = Some(target);
    }
    env_parse(&server.variable("TIMEOUT_SECS"), &mut api.timeout_secs)
}

/// Env settings for the named servers.
///
/// `UNRAID_SERVERS` adds names to the ones `config.toml` has tables for, so neither
/// can make a server disappear unnoticed. A server's own variables replace the
/// single values in its table.
fn env_servers(servers: &mut BTreeMap<String, UnraidConfig>) -> anyhow::Result<()> {
    let listed = std::env::var("UNRAID_SERVERS").unwrap_or_default();
    let names: Vec<&str> = listed
        .split(',')
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .collect();
    if names.is_empty() && !listed.is_empty() {
        anyhow::bail!("UNRAID_SERVERS is set but names no server");
    }
    for (index, name) in names.iter().enumerate() {
        if names[..index].contains(name) {
            anyhow::bail!("UNRAID_SERVERS names {name:?} twice");
        }
        servers.entry((*name).to_owned()).or_default();
    }
    for (name, api) in servers.iter_mut() {
        env_api(&ServerIdentity::additional(name), api)?;
    }
    refuse_unlisted_server_variables(servers)
}

/// An address or key for a server that isn't listed means the list is wrong. With
/// that server missing, a change that names none could run on the one that is left.
fn refuse_unlisted_server_variables(
    servers: &BTreeMap<String, UnraidConfig>,
) -> anyhow::Result<()> {
    let known: Vec<String> = servers
        .keys()
        .map(|name| ServerIdentity::additional(name).variable(""))
        .collect();
    let mut unlisted: Vec<String> = std::env::vars_os()
        .filter(|(_, value)| !value.is_empty())
        .filter_map(|(key, _)| key.into_string().ok())
        .filter(|key| {
            key.starts_with("UNRAID_SERVER_")
                && (key.ends_with("_API_URL") || key.ends_with("_API_KEY"))
                && !known.iter().any(|prefix| key.starts_with(prefix))
        })
        .collect();
    if unlisted.is_empty() {
        return Ok(());
    }
    unlisted.sort();
    anyhow::bail!(
        "{} set for a server that isn't configured. Add its name to UNRAID_SERVERS, or remove {}.",
        match unlisted.as_slice() {
            [one] => format!("{one} is"),
            many => format!("{} are", many.join(", ")),
        },
        if unlisted.len() == 1 { "it" } else { "them" }
    )
}

fn env_str(key: &str, target: &mut String) {
    if let Ok(v) = std::env::var(key)
        && !v.is_empty()
    {
        *target = v;
    }
}

fn env_opt_str(key: &str, target: &mut Option<String>) {
    if let Ok(v) = std::env::var(key)
        && !v.is_empty()
    {
        *target = Some(v);
    }
}

fn env_parse<T: std::str::FromStr>(key: &str, target: &mut T) -> anyhow::Result<()> {
    if let Ok(v) = std::env::var(key)
        && !v.is_empty()
    {
        *target = v
            .parse()
            .map_err(|_| anyhow::anyhow!("{key}: invalid value {v:?}"))?;
    }
    Ok(())
}

fn env_bool(key: &str, target: &mut bool) -> anyhow::Result<()> {
    if let Ok(v) = std::env::var(key) {
        match v.to_lowercase().as_str() {
            "1" | "true" | "yes" => *target = true,
            "0" | "false" | "no" => *target = false,
            other => anyhow::bail!("{key}: expected bool, got {other:?}"),
        }
    }
    Ok(())
}

/// Env override for the two `[mcp.tools]` selector lists ONLY — the generic
/// `env_list` semantics are deliberately not reused here:
///
/// - Set to the empty string `""` → treated as unset (the toml value stays).
///   The agent plugin's `.mcp.json` passes `""` for both vars by default, so
///   empty MUST NOT be an error or default plugin installs would fail to start.
/// - Set, non-empty, but parsing to ZERO selectors (whitespace/commas only,
///   e.g. `","`) → fail config load. The operator visibly set a policy and it
///   would otherwise silently do nothing.
/// - Otherwise the parsed selectors REPLACE the `[mcp.tools]` toml list — env
///   and toml are never merged. A set env var is the complete policy for that
///   list (documented in README.md, .env.example, and config.toml).
fn env_tool_selector_list(key: &str, target: &mut Vec<String>) -> anyhow::Result<()> {
    let Ok(v) = std::env::var(key) else {
        return Ok(());
    };
    if v.is_empty() {
        return Ok(());
    }
    let items: Vec<String> = v
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    if items.is_empty() {
        anyhow::bail!(
            "{key}: value {v:?} contains no selectors; \
             unset the variable or provide comma-separated selectors"
        );
    }
    *target = items;
    Ok(())
}

fn env_list(key: &str, target: &mut Vec<String>) {
    if let Ok(v) = std::env::var(key) {
        let items: Vec<String> = v
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        if !items.is_empty() {
            *target = items;
        }
    }
}

#[cfg(test)]
mod data_dir_tests {
    use super::data_dir_from_sources;
    use std::{ffi::OsString, path::PathBuf};

    #[test]
    fn explicit_unraid_home_wins_over_all_other_sources() {
        assert_eq!(
            data_dir_from_sources(
                Some(OsString::from("/mnt/user/appdata/unraid-mcp")),
                true,
                Some(OsString::from("/home/ignored")),
            ),
            PathBuf::from("/mnt/user/appdata/unraid-mcp")
        );
    }

    #[test]
    fn empty_unraid_home_is_ignored() {
        assert_eq!(
            data_dir_from_sources(
                Some(OsString::new()),
                false,
                Some(OsString::from("/home/jake")),
            ),
            PathBuf::from("/home/jake/.unraid")
        );
    }

    #[test]
    fn container_uses_data_when_no_override_exists() {
        assert_eq!(
            data_dir_from_sources(None, true, Some(OsString::from("/home/ignored"))),
            PathBuf::from("/data")
        );
    }

    #[test]
    fn local_install_uses_home_and_has_a_tmp_fallback() {
        assert_eq!(
            data_dir_from_sources(None, false, Some(OsString::from("/home/jake"))),
            PathBuf::from("/home/jake/.unraid")
        );
        assert_eq!(
            data_dir_from_sources(None, false, None),
            PathBuf::from("/tmp/.unraid")
        );
    }
}

#[cfg(test)]
mod api_timeout_tests {
    use super::Config;

    #[test]
    fn timeout_defaults_to_30_seconds() {
        assert_eq!(Config::default().unraid.timeout_secs.get(), 30);
        let config: Config = toml::from_str("[unraid]\nskip_tls_verify = false\n").unwrap();
        assert_eq!(config.unraid.timeout_secs.get(), 30);
    }

    #[test]
    fn timeout_is_configurable_and_rejects_zero() {
        let config: Config = toml::from_str("[unraid]\ntimeout_secs = 600\n").unwrap();
        assert_eq!(config.unraid.timeout_secs.get(), 600);
        assert!(toml::from_str::<Config>("[unraid]\ntimeout_secs = 0\n").is_err());
    }
}

#[cfg(test)]
mod mcp_projection_mode_tests {
    use super::{Config, McpProjectionMode, parse_mcp_projection_mode};

    #[test]
    fn projection_mode_defaults_to_legacy() {
        assert_eq!(Config::default().mcp.projection, McpProjectionMode::Legacy);
    }

    #[test]
    fn projection_mode_deserializes_all_supported_values() {
        for (raw, expected) in [
            ("legacy", McpProjectionMode::Legacy),
            ("atomic", McpProjectionMode::Atomic),
            ("both", McpProjectionMode::Both),
        ] {
            let config: Config =
                toml::from_str(&format!("[mcp]\nprojection = \"{raw}\"\n")).unwrap();
            assert_eq!(config.mcp.projection, expected);
        }
    }

    #[test]
    fn projection_mode_env_parser_is_strict() {
        assert_eq!(
            parse_mcp_projection_mode("ATOMIC").unwrap(),
            McpProjectionMode::Atomic
        );
        assert!(parse_mcp_projection_mode("split").is_err());
    }
}
