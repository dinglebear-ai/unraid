# Component Inventory: unraid-rmcp

What the Rust server has: MCP actions, commands, settings, HTTP addresses, and
libraries. The tables describe the actions people use most. The complete list of
actions, with the permission each one needs, is in
[`schemas.rs`](../src/mcp/schemas.rs), and their parameters are in
[`action_params.rs`](../src/mcp/action_params.rs).

## MCP tool projections

`UNRAID_RMCP_PROJECTION` decides how an AI app sees the actions that are turned on:

| Mode | Tools the app sees |
| --- | --- |
| `legacy` (default) | One `unraid` tool with a required `action` argument |
| `atomic` | One `unraid_<action>` tool for each action that is turned on |
| `both` | The `legacy` tool and the `atomic` tools together |

Your on and off lists apply to the actions first, and the layout comes after. Every
mode checks the same permissions, asks the same questions before risky actions,
and runs the same code. With every action turned off, an app sees no tools. Some
actions only read, some tell you about this server itself, and some change things
and need admin permission.

### Core actions

| Action | Description |
|--------|-------------|
| `array` | Array state, disk health, parity check status, capacity (kilobytes) |
| `disks` | Physical disks: device, type, model, temperature, SMART status, interface, partitions |
| `docker` | Docker containers: names, image, state, status, ports, update availability |
| `health_check` | One report on what's wrong: findings with severity, evidence and likely cause, plus what couldn't be checked |
| `upgrade_check` | What a newer Unraid would break or change. Takes optional `version`. Reads public release notes, the app list and the server. MCP only |
| `metric_history` | Readings over time and disk forecasts. Takes optional `metric`, `hours`. Needs `UNRAID_RMCP_HISTORY`. MCP only |
| `config_changes` | Changes to settings, shares, apps, plugins and disks. Takes optional `days`. Needs `UNRAID_RMCP_HISTORY`. MCP only |
| `app_search` | Search Community Applications. Requires `query`, optional `kind`, `limit`, `offset`. Reads the public app list, not the Unraid server. MCP only |
| `docker_logs` | Container logs. Requires `id`, optional `tail` (default 100) |
| `vms` | Virtual machine domains: id, name, state |
| `server` | Server identity: name, IPs, local URL, remote URL, status |
| `info` | OS, CPU (brand, cores, threads, speed), memory layout, Unraid/kernel versions |
| `shares` | User shares: name, size, used, free, cache, allocator, LUKS status |
| `notifications` | Active warnings/alerts with overview counts (unread by type) |

The read and write counters of data disks in `array` can be zero because of a
mistake in Unraid's API. Read [API data limitations](../../docs/API_LIMITATIONS.md)
before you take them for activity or speed.

### System actions

| Action | Description |
|--------|-------------|
| `services` | System services: id, name, online, version, uptime timestamp |
| `network` | Network access URLs: type, name, IPv4, IPv6 |
| `metrics` | Live CPU % per core, memory (total/used/free/swap), temperature sensors |
| `vars` | System variables: hostname, version, timezone, sharing flags, SSL/SSH config |
| `registration` | License: id, type, state, expiration, update expiration |
| `flash` | USB flash drive: vendor, product |

### Log actions

| Action | Required args | Optional args | Description |
|--------|--------------|---------------|-------------|
| `log_files` | — | — | Available log files: name, path, size, modifiedAt |
| `log_file` | `path` | `lines`, `start_line` | Read a log file; returns path, content, totalLines, startLine |

### Storage actions

| Action | Description |
|--------|-------------|
| `parity_history` | Past parity checks: date, duration, speed, status, errors, correcting, paused, running |
| `rclone` | Backup remotes (name, type) and drives (name) |

### UPS actions

| Action | Description |
|--------|-------------|
| `ups` | UPS devices: name, model, status, battery (charge, runtime, health), power (voltage, load) |
| `ups_config` | UPS configuration: service, cable, type, device, thresholds, NIS settings |

### Remote access actions

| Action | Description |
|--------|-------------|
| `remote_access` | WAN access type, forward type, port |
| `connect` | Unraid Connect: dynamic remote access enabled/running/error, settings |

### Plugin actions

| Action | Description |
|--------|-------------|
| `plugins` | Installed community plugins: name, version, hasApiModule, hasCliModule |

### Meta

| Action | Description |
|--------|-------------|
| `servers_configured` | The Unraid servers this install manages and which ones answer (requires `unraid:read`; CLI: `servers-configured`) |
| `status` | How this server is running: version, PID, uptime, request counters (requires `unraid:read`; MCP-only) |
| `help` | Help text in Markdown for the actions that are turned on (needs no permission) |

### Host helper actions

These need the plugin's host helper, its switch for the feature, and the `unraid:host` scope.
All are MCP only. The [README](../README.md#host-helper) has their arguments.

| Group | Actions |
|-------|---------|
| Disk usage | `disk_usage`, `disk_usage_result`, `disk_usage_cancel` |
| Security check | `security_check` |
| Mover | `mover_status`, `mover_start`, `mover_stop` |
| SMART | `smart_report`, `smart_test`, `smart_test_stop` |
| Snapshots | `snapshot_list`, `snapshot_take`, `snapshot_delete` |
| Shares | `share_create` |
| App backups | `app_backups`, `app_backup`, `app_backup_check`, `app_restore` |
| Long jobs | `task_status`, `task_cancel` |
| Cleaning up | `cleanup_find`, `cleanup_set_aside`, `cleanup_put_back`, `cleanup_delete` |
| User scripts | `script_list`, `script_run`, `script_log` |

### Action parameters

| Parameter | Type | Used by | Description |
|-----------|------|---------|-------------|
| `action` | string | all | Required. What to do. |
| `id` | string | `docker_logs` | Container ID |
| `path` | string | `log_file` | Log file path (from `log_files` response) |
| `lines` | integer | `log_file` | Number of lines to read |
| `start_line` | integer | `log_file` | Starting line number (1-indexed) |
| `tail` | integer | `docker_logs` | Log lines to return (default 100) |
| `limit` | integer | list actions | Max items per page (default 50, max 200). MCP only. |
| `offset` | integer | list actions | Number of items to skip (default 0). MCP only. |
| `state` | string | `docker` | Filter containers by state. MCP only. |
| `name` | string | `shares`, `plugins` | Filter results by name. MCP only. |

This table has the parameters of the most used read actions. The others are in
[`action_params.rs`](../src/mcp/action_params.rs). List actions answer one page at
a time: `{items, total, limit, offset, has_more, next_offset}`.

## MCP resources

| URI | MIME type | Description |
|-----|-----------|-------------|
| `unraid://schema/mcp-tool` | `application/json` | JSON Schema with only the actions that are turned on, and their parameters |

## MCP prompts

| Name | Description |
|------|-------------|
| `server_summary` | Asks the model for a summary of your server. Offered only when at least one action it needs is turned on. It names only those of `info`, `array`, `disks`, `vms`, `docker`, and `notifications` that are on |

## CLI commands

All commands accept `--json` for machine-readable output.

| Command | MCP action | Notes |
|---------|-----------|-------|
| `runraid health-check` | `health_check` | also: `runraid health` |
| `runraid array` | `array` | |
| `runraid disks` | `disks` | |
| `runraid docker` | `docker` | |
| `runraid docker logs <id> [--tail N]` | `docker_logs` | |
| `runraid vms` | `vms` | |
| `runraid server` | `server` | |
| `runraid info` | `info` | |
| `runraid shares` | `shares` | |
| `runraid notifications` | `notifications` | |
| `runraid services` | `services` | |
| `runraid network` | `network` | |
| `runraid metrics` | `metrics` | |
| `runraid vars` | `vars` | |
| `runraid registration` | `registration` | |
| `runraid flash` | `flash` | |
| `runraid log-files` | `log_files` | also: `runraid log files` |
| `runraid log <path> [--lines N] [--start-line N]` | `log_file` | also: `runraid log-file <path>` |
| `runraid parity-history` | `parity_history` | also: `runraid parity history` |
| `runraid rclone` | `rclone` | |
| `runraid ups` | `ups` | |
| `runraid ups-config` | `ups_config` | also: `runraid ups config` |
| `runraid remote-access` | `remote_access` | also: `runraid remote access` |
| `runraid connect` | `connect` | |
| `runraid plugins` | `plugins` | |

Every other read action has a command too, with dashes for underscores: `runraid api-keys` is
`api_keys`, and `runraid disk <id>` is `disk`. So do most actions that change something, such as
`runraid docker-restart <id>`, `runraid vm-start <id>` and `runraid parity-check-start`. These
commands don't ask before they act, and they need `--server <name>` once you have several servers.
[`parse.rs`](../src/cli/parse.rs) has every command and its arguments.

`status`, `app_search`, `upgrade_check`, `metric_history`, `config_changes` and the host helper actions are MCP-only. So are changes that need a structured input, such as `update_settings`. The command line also has `setup`, `doctor` and `host add`, which have no MCP action.

Server/transport commands:

| Command | Description |
|---------|-------------|
| `runraid` or `runraid serve` | Start the MCP server over Streamable HTTP |
| `runraid serve mcp` | Same as above (explicit) |
| `runraid mcp` | Start the MCP server over stdio, for an app that runs it itself |
| `runraid --help` | Print usage |
| `runraid --version` | Print version |

## HTTP endpoints

| Address | Method | Sign-in | Description |
|----------|--------|------|-------------|
| `/mcp` | POST | yes (when set up) | The MCP server, over Streamable HTTP |
| `/status` | GET | yes (when set up) | Version, PID, uptime, and request counters |
| `/health` | GET | no | Returns `status`, `version`, `upstream`, and `latency_ms`. `status` is `ok`, or `degraded` when an Unraid server doesn't answer. |
| `/mcp/.well-known/oauth-authorization-server` | GET | no | OAuth metadata (OAuth mode only) |
| `/mcp/.well-known/openid-configuration` | GET | no | OAuth metadata (OAuth mode only) |
| `/mcp/.well-known/oauth-protected-resource` | GET | no | Protected resource metadata (OAuth mode only) |
| `/.well-known/*`, `/jwks`, `/register`, `/authorize`, `/auth/login`, `/auth/google/callback`, `/token` | GET or POST | no | Signing in with Google (OAuth mode only) |
| `/*` (anything else) | any | — | Returns `{"error":"not_found"}` with 404 |

## Environment variables

| Variable | Required | Default | Description |
|----------|----------|---------|-------------|
| `UNRAID_API_URL` | **yes** | — | Full address of the Unraid API |
| `UNRAID_API_KEY` | **yes** | — | API key sent as `x-api-key` header |
| `UNRAID_API_SKIP_TLS_VERIFY` | no | `false` | Accept any TLS certificate. Someone on your network could then pretend to be your server. |
| `UNRAID_API_CA_BUNDLE` | no | — | PEM file with certificates to trust. Better than skipping the check. |
| `UNRAID_API_TIMEOUT_SECS` | no | `30` | Seconds to wait for one Unraid API response |
| `UNRAID_API_NAME` | with `UNRAID_SERVERS` | — | Name of that server |
| `UNRAID_SERVERS` | no | — | Comma-separated names of more servers |
| `UNRAID_SERVER_<NAME>_API_URL`, `_API_KEY` | per named server | — | Its address and key; `_API_SKIP_TLS_VERIFY`, `_API_CA_BUNDLE` and `_API_TIMEOUT_SECS` also work |
| `UNRAID_DEFAULT_SERVER` | no | first server | Server that reads use when none is named; never used for changes |
| `UNRAID_HOME` | no | `/data` in containers, `~/.unraid` locally | Folder for `.env`, the sign-in database, and its signing key |
| `UNRAID_RMCP_HOST` | no | `0.0.0.0` | Address the MCP server listens on |
| `UNRAID_RMCP_PORT` | no | `40010` | Port it listens on |
| `UNRAID_RMCP_PROJECTION` | no | `legacy` | How an app sees the tools: `legacy`, `atomic`, or `both` |
| `UNRAID_RMCP_ENABLED_TOOLS` | no | — | Comma-separated tools or actions to allow. Empty uses what `.env` says. |
| `UNRAID_RMCP_DISABLED_TOOLS` | no | — | Comma-separated tools or actions to turn off. This list wins. |
| `UNRAID_RMCP_HISTORY` | no | `false` | Keep readings and changes to settings in `history.db` |
| `UNRAID_RMCP_ALLOW_HOST_ACTIONS` | no | `false` | Let this server grant `unraid:host` for host helper actions |
| `UNRAID_HELPER_SOCKET` | no | — | Host helper socket; set by the Unraid plugin |
| `UNRAID_HELPER_SSH`, `UNRAID_SERVER_<NAME>_HELPER_SSH` | no | — | Address and SSH host key of a paired box, for its host helper |
| `UNRAID_RMCP_TOKEN` | no | — | Bearer token that apps send to `/mcp` |
| `UNRAID_RMCP_AUTH_MODE` | no | `bearer` | `bearer`, or `oauth` to sign in with Google |
| `UNRAID_RMCP_DISABLE_HTTP_AUTH` | no | `false` | Older name for `UNRAID_RMCP_NO_AUTH` |
| `UNRAID_RMCP_NO_AUTH` | no | `false` | Turn the sign-in off (1/true/yes) |
| `UNRAID_NOAUTH` | no | `false` | Allow that while other computers can reach the server. Only behind a gateway that checks who is calling. |
| `UNRAID_RMCP_ALLOWED_HOSTS` | no | — | Extra comma-separated host names the server answers to |
| `UNRAID_RMCP_ALLOWED_ORIGINS` | no | — | Extra comma-separated web pages (CORS origins) that may call it |
| `UNRAID_RMCP_PUBLIC_URL` | no | — | Address people reach the server at, for OAuth and allowed hosts |
| `UNRAID_RMCP_GOOGLE_CLIENT_ID` | in OAuth mode | — | Google OAuth client ID |
| `UNRAID_RMCP_GOOGLE_CLIENT_SECRET` | in OAuth mode | — | Google OAuth client secret |
| `UNRAID_RMCP_AUTH_ADMIN_EMAIL` | in OAuth mode | — | Google account that may sign in as the admin |
| `UNRAID_RMCP_AUTH_ALLOWED_REDIRECT_URIS` | no | — | Comma-separated HTTPS redirect addresses an app may register |
| `UNRAID_RMCP_AUTH_SQLITE_PATH` | no | `auth.db` in the data folder | Sign-in database |
| `UNRAID_RMCP_AUTH_KEY_PATH` | no | `auth-jwt.pem` in the data folder | Key that signs access tokens |
| `UNRAID_RMCP_AUTH_ACCESS_TOKEN_TTL_SECS` | no | `3600` | How long an access token lasts |
| `UNRAID_RMCP_AUTH_REFRESH_TOKEN_TTL_SECS` | no | `2592000` (30 days) | How long a refresh token lasts |
| `UNRAID_RMCP_AUTH_CODE_TTL_SECS` | no | `300` | How long a sign-in code lasts |
| `UNRAID_RMCP_AUTH_REGISTER_REQUESTS_PER_MINUTE` | no | `10` | App registrations allowed per minute |
| `UNRAID_RMCP_AUTH_AUTHORIZE_REQUESTS_PER_MINUTE` | no | `60` | Sign-in requests allowed per minute |
| `RUST_LOG` | no | `info` (server) / `warn` (stdio/CLI) | Which log lines to show |

## Runtime dependencies

| Crate | Purpose |
|-------|---------|
| `tokio` | Async runtime |
| `axum` | HTTP framework |
| `rmcp` | MCP protocol, HTTP and stdio |
| `tower-http` | CORS, body limit, tracing middleware |
| `reqwest` | HTTP client for GraphQL (rustls, no OpenSSL) |
| `cynic` | GraphQL operations checked against Unraid's schema |
| `rusqlite` | History database |
| `russh` | SSH to a host helper on another box |
| `serde` / `serde_json` | Serialization |
| `chrono` | Timestamp formatting |
| `toml` | config.toml parsing |
| `lab-auth` | Sign-in with a bearer token or OAuth |
| `url` | Public URL parsing |
| `tracing` / `tracing-subscriber` | Structured logging |
| `anyhow`, `thiserror` | Error handling |

## Development dependencies

| Crate | Purpose |
|-------|---------|
| `tempfile` | Temporary directories for auth state in tests |
| `tower` | HTTP test utilities |
| `wiremock` | Stand-in for Unraid's API |
| `rmcp` (client features) | stdio integration test client |
