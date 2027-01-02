# Component Inventory — unraid-rmcp

Curated reference for MCP actions, CLI commands, environment variables, HTTP
endpoints, and dependencies. The current action catalog and scopes live in
[`schemas.rs`](../src/mcp/schemas.rs); parameter metadata lives in
[`action_params.rs`](../src/mcp/action_params.rs).

## MCP tool projections

`UNRAID_RMCP_PROJECTION` selects the presentation of the enabled action catalog:

| Mode | Exposed tools |
| --- | --- |
| `legacy` (default) | One `unraid` tool with a required `action` argument |
| `atomic` | A focused `unraid_<action>` tool for each enabled action |
| `both` | The legacy tool and the atomic tools together |

Selectors filter canonical actions before projection. All modes retain the same
scope checks, destructive-action confirmation, and dispatcher. No tools are
exposed when no actions are enabled. Actions include read-only queries, local
metadata operations, and admin-scoped mutations.

### Core actions

| Action | Description |
|--------|-------------|
| `array` | Array state, disk health, parity check status, capacity (kilobytes) |
| `disks` | Physical disks: device, type, model, temperature, SMART status, interface, partitions |
| `docker` | Docker containers: names, image, state, status, ports, update availability |
| `health_check` | One report on what's wrong: findings with severity, evidence and likely cause, plus what couldn't be checked |
| `upgrade_check` | What a newer Unraid would break or change — optional `version`. Reads public release notes, the app list and the server. MCP only |
| `metric_history` | Readings over time and disk forecasts — optional `metric`, `hours`. Needs `UNRAID_RMCP_HISTORY`. MCP only |
| `config_changes` | Changes to settings, shares, apps, plugins and disks — optional `days`. Needs `UNRAID_RMCP_HISTORY`. MCP only |
| `app_search` | Search Community Applications — requires `query`, optional `kind`, `limit`, `offset`. Reads the public app list, not the Unraid server. MCP only |
| `docker_logs` | Container logs — requires `id`, optional `tail` (default 100) |
| `vms` | Virtual machine domains: id, name, state |
| `server` | Server identity: name, IPs, local URL, remote URL, status |
| `info` | OS, CPU (brand, cores, threads, speed), memory layout, Unraid/kernel versions |
| `shares` | User shares: name, size, used, free, cache, allocator, LUKS status |
| `notifications` | Active warnings/alerts with overview counts (unread by type) |

Data-disk read/write counters in `array` responses can be zero because of an
upstream API defect. See [API data limitations](../../docs/API_LIMITATIONS.md)
before interpreting these counters as activity or throughput.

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
| `status` | Server observability: version, PID, uptime, request counters (requires `unraid:read`; MCP-only) |
| `help` | Markdown reference for actions enabled by server policy (no auth scope required) |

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
| `action` | string | all | Required — operation to perform |
| `id` | string | `docker_logs` | Container ID |
| `path` | string | `log_file` | Log file path (from `log_files` response) |
| `lines` | integer | `log_file` | Number of lines to read |
| `start_line` | integer | `log_file` | Starting line number (1-indexed) |
| `tail` | integer | `docker_logs` | Log lines to return (default 100) |
| `limit` | integer | list actions | Max items per page (default 50, max 200) — MCP-only |
| `offset` | integer | list actions | Number of items to skip (default 0) — MCP-only |
| `state` | string | `docker` | Filter containers by state — MCP-only |
| `name` | string | `shares`, `plugins` | Filter results by name — MCP-only |

List actions return a paginated envelope: `{items, total, limit, offset, has_more, next_offset}`.

## MCP resources

| URI | MIME type | Description |
|-----|-----------|-------------|
| `unraid://schema/mcp-tool` | `application/json` | Policy-filtered JSON Schema containing only enabled actions and their parameters |

## MCP prompts

| Name | Description |
|------|-------------|
| `server_summary` | Advertised only when at least one summary-data action is enabled; instructs the model to call only the enabled subset of `info`, `array`, `disks`, `vms`, `docker`, and `notifications` |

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

`status`, `app_search`, `upgrade_check`, `metric_history`, `config_changes` and the host helper actions are MCP-only. The CLI additionally provides `setup`, `doctor` and `host add` commands that have no MCP action.

Server/transport commands:

| Command | Description |
|---------|-------------|
| `runraid` or `runraid serve` | Start RMCP Streamable HTTP server |
| `runraid serve mcp` | Same as above (explicit) |
| `runraid mcp` | Start stdio MCP transport |
| `runraid --help` | Print usage |
| `runraid --version` | Print version |

## HTTP endpoints

| Endpoint | Method | Auth | Description |
|----------|--------|------|-------------|
| `/mcp` | POST | yes (when configured) | RMCP Streamable HTTP |
| `/health` | GET | no | Returns `{"status":"ok"}` |
| `/mcp/.well-known/oauth-authorization-server` | GET | no | OAuth metadata (OAuth mode only) |
| `/mcp/.well-known/openid-configuration` | GET | no | OAuth metadata (OAuth mode only) |
| `/mcp/.well-known/oauth-protected-resource` | GET | no | Protected resource metadata (OAuth mode only) |
| `/*` (fallback) | any | — | Returns `{"error":"not_found"}` with 404 |

## Environment variables

| Variable | Required | Default | Description |
|----------|----------|---------|-------------|
| `UNRAID_API_URL` | **yes** | — | Unraid GraphQL endpoint |
| `UNRAID_API_KEY` | **yes** | — | API key sent as `x-api-key` header |
| `UNRAID_API_SKIP_TLS_VERIFY` | no | `false` | Skip TLS certificate verification |
| `UNRAID_API_TIMEOUT_SECS` | no | `30` | Seconds to wait for one Unraid API response |
| `UNRAID_API_NAME` | with `UNRAID_SERVERS` | — | Name of that server |
| `UNRAID_SERVERS` | no | — | Comma-separated names of more servers |
| `UNRAID_SERVER_<NAME>_API_URL`, `_API_KEY` | per named server | — | Its endpoint and key; `_API_SKIP_TLS_VERIFY`, `_API_CA_BUNDLE` and `_API_TIMEOUT_SECS` also work |
| `UNRAID_DEFAULT_SERVER` | no | first server | Server that reads use when none is named; never used for changes |
| `UNRAID_HOME` | no | `/data` in containers, `~/.unraid` locally | Exact data directory for `.env`, auth DB, and JWT key |
| `UNRAID_RMCP_HOST` | no | `0.0.0.0` | Bind host for the MCP HTTP server |
| `UNRAID_RMCP_PORT` | no | `40010` | Bind port |
| `UNRAID_RMCP_PROJECTION` | no | `legacy` | Tool presentation: `legacy`, `atomic`, or `both` |
| `UNRAID_RMCP_ENABLED_TOOLS` | no | — | Comma-separated MCP tool/action allowlist; empty inherits persisted `.env` policy |
| `UNRAID_RMCP_DISABLED_TOOLS` | no | — | Comma-separated MCP tool/action denylist; deny rules win |
| `UNRAID_RMCP_HISTORY` | no | `false` | Keep readings and changes to settings in `history.db` |
| `UNRAID_RMCP_ALLOW_HOST_ACTIONS` | no | `false` | Let this server grant `unraid:host` for host helper actions |
| `UNRAID_HELPER_SOCKET` | no | — | Host helper socket; set by the Unraid plugin |
| `UNRAID_HELPER_SSH`, `UNRAID_SERVER_<NAME>_HELPER_SSH` | no | — | Address and SSH host key of a paired box, for its host helper |
| `UNRAID_RMCP_TOKEN` | no | — | Static bearer token for `/mcp` |
| `UNRAID_RMCP_DISABLE_HTTP_AUTH` | no | `false` | Disable MCP auth (1/true/yes) |
| `UNRAID_RMCP_NO_AUTH` | no | `false` | Alias for disabling auth |
| `UNRAID_RMCP_ALLOWED_HOSTS` | no | — | Extra comma-separated Host header values |
| `UNRAID_RMCP_ALLOWED_ORIGINS` | no | — | Extra comma-separated CORS origins |
| `UNRAID_RMCP_PUBLIC_URL` | no | — | Public URL for OAuth metadata and allowed hosts |
| `UNRAID_RMCP_AUTH_ADMIN_EMAIL` | no | — | Admin email for OAuth mode |
| `UNRAID_RMCP_AUTH_ALLOWED_REDIRECT_URIS` | no | — | Comma-separated HTTPS redirect URI patterns accepted during dynamic client registration |
| `RUST_LOG` | no | `info` (server) / `warn` (stdio/CLI) | Log filter |

## Runtime dependencies

| Crate | Purpose |
|-------|---------|
| `tokio` | Async runtime |
| `axum` | HTTP framework |
| `rmcp` 3.1 | MCP protocol and transports |
| `tower-http` | CORS, body limit, tracing middleware |
| `reqwest` | GraphQL HTTP client (rustls, no OpenSSL) |
| `serde` / `serde_json` | Serialization |
| `chrono` | Timestamp formatting |
| `toml` | config.toml parsing |
| `lab-auth` | Auth layer (bearer + OAuth) |
| `url` | Public URL parsing |
| `tracing` / `tracing-subscriber` | Structured logging |
| `anyhow` | Error handling |

## Development dependencies

| Crate | Purpose |
|-------|---------|
| `tempfile` | Temporary directories for auth state in tests |
| `tower` | HTTP test utilities |
| `rmcp` (client features) | stdio integration test client |
