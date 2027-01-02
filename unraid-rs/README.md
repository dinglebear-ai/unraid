# unraid-rmcp

Rust MCP server and CLI for Unraid GraphQL operations across NAS, Docker, VM, and storage workflows.

It supports legacy and atomic MCP projections plus the `runraid` CLI. Legacy mode exposes the single `unraid` tool; atomic mode exposes one focused `unraid_<action>` tool per enabled action. Agents can inspect
array health, disks, Docker containers and logs, VMs, shares, notifications,
system metrics, UPS, logs, network settings, plugins, parity history, rclone,
remote access, and Unraid Connect through stdio MCP, Streamable HTTP MCP, or
direct shell commands. The MCP initialize response identifies the Rust server
and explains the active projection, target selection, scopes, and destructive
confirmation requirements.

**30-second path:** install CRGX, set `UNRAID_API_URL` and `UNRAID_API_KEY`,
then run `crgx unraid-rmcp -- server --json` -> start loopback HTTP with
`UNRAID_RMCP_HOST=127.0.0.1 crgx unraid-rmcp -- serve mcp` -> call
`tools/call` with `{"action":"server"}`.

**Status:** operational RMCP upstream-client server with the full Unraid GraphQL
query and mutation surface. Read actions require `unraid:read`; writes require
`unraid:admin`. Destructive operations use MCP form elicitation and fail closed
when the client cannot obtain user approval. HTTP MCP supports loopback dev mode,
static bearer tokens, and Google OAuth through `lab-auth`. Release binaries and
Docker images target linux/amd64 only.

**Not for:** replacing the Unraid web UI, running arbitrary shell commands,
storing API keys for callers, multi-tenant isolation, or passing Unraid API keys
through MCP tool arguments.

## Contents

- [Naming](#naming)
- [Capabilities And Boundaries](#capabilities-and-boundaries)
- [Install](#install)
- [Quickstart](#quickstart)
- [Client Configuration](#client-configuration)
- [Runtime Surfaces](#runtime-surfaces)
- [MCP Tool Reference](#mcp-tool-reference)
- [CLI Reference](#cli-reference)
- [Configuration](#configuration)
- [Several Unraid Servers](#several-unraid-servers)
- [Authentication](#authentication)
- [Safety And Trust Model](#safety-and-trust-model)
- [Architecture](#architecture)
- [Distribution Contract](#distribution-contract)
- [Development](#development)
- [Verification](#verification)
- [Deployment](#deployment)
- [Troubleshooting](#troubleshooting)
- [Related Servers](#related-servers)
- [Documentation](#documentation)
- [License](#license)

## Naming

| Surface | This repo |
|---|---|
| Repository | `unraid` monorepo (`unraid-rs/` component) |
| Rust crate | `unraid-rmcp` |
| Binary / CLI | `runraid` |
| crates.io package | `unraid-rmcp` |
| CRGX command | `crgx unraid-rmcp -- <runraid args>` |
| Legacy npm package | `unraid-rmcp` |
| MCP tools | `unraid` (legacy), `unraid_<action>` (atomic) |
| Config home | `~/.unraid` on hosts, `/data` in containers |
| Env prefixes | `UNRAID_*`, `UNRAID_RMCP_*` |

This repo is a small naming exception in the RMCP family: MCP/server variables
use `UNRAID_RMCP_*` rather than `UNRAID_MCP_*` for compatibility with the
existing deployment config.

## Capabilities And Boundaries

- Read Unraid array state, parity status, disk health, SMART summaries, and
  capacity.
- Manage array, Docker, VM, notification, plugin, API-key, rclone, onboarding,
  settings, remote-access, and Unraid Connect state through GraphQL mutations.
- Require MCP form elicitation for destructive operations while allowing ordinary
  writes to proceed after scope authorization.
- Provide pagination/filtering for MCP list actions and output truncation for
  large MCP responses.
- Expose the `server_summary` prompt and `unraid://schema/mcp-tool` schema
  resource.
- Provide setup and doctor commands for local plugin/runtime checks.

| This repo owns | Unraid owns | Explicitly out of scope |
|---|---|---|
| MCP/CLI projection, GraphQL operation selection, response shaping, pagination, auth policy, elicitation policy, setup checks, and prompt/resource metadata. | NAS state, array/docker/VM behavior, GraphQL schema, Unraid API key issuance, remote access, and Connect state. | Arbitrary shell execution, controller UI replacement, credential brokerage, background monitoring, multi-tenant sandboxing, and direct local filesystem writes. |

## Install

| Path | Command | Best for | Notes |
|---|---|---|---|
| CRGX | `crgx unraid-rmcp -- --help` | Local MCP clients and quick trials. | Resolves the crate from crates.io and downloads the matching GitHub Release binary. |
| Cargo install | `cargo install unraid-rmcp --locked` | Persistent CLI installation. | Builds `runraid` from the crates.io source package. |
| Release installer | `curl -fsSL https://raw.githubusercontent.com/dinglebear-ai/unraid/main/unraid-rs/scripts/install.sh \| bash` | Host installs without CRGX. | Installs `runraid` for Linux x86-64 or native Apple Silicon macOS. |
| Docker / Compose | `docker compose up -d` | Shared HTTP MCP deployments. | Reads `.env` and exposes container port `40010`. |
| Build from source | `cargo build --release` | Development and audits. | Produces `target/release/runraid`. |
| Plugin | `claude --plugin-dir ./agents/unraid-rs` | Claude Code local plugin setup from this checkout. Requires the installed native `runraid` on PATH. | Ships the skill and local runtime metadata. No hooks; configure the server or existing Claude plugin settings first. |

### CRGX / crates.io

Run the stdio MCP server or CLI without installing Node or compiling Rust:

```bash
crgx unraid-rmcp -- --help
crgx unraid-rmcp -- mcp
crgx unraid-rmcp -- server --json
```

CRGX resolves `unraid-rmcp` from crates.io, reads its cargo-binstall metadata,
and downloads the matching `runraid` archive from the component-prefixed GitHub
Release. Exact crate versions can be pinned with `unraid-rmcp@<version>`.

The npm launcher remains available only as a compatibility path for existing
installations; new MCP configurations should use CRGX.

The release workflow builds Linux x86-64 and native Apple Silicon macOS
(aarch64-apple-darwin) archives and publishes their SHA-256 sidecars. On a Mac,
the native artifact can be inspected with `file` and started with
`runraid --version` before configuring the plugin. The release installer and
npm launcher verify the corresponding archive checksum; no Rosetta is needed
for the native arm64 target. Configure the MCP server as usual; installing a CLI
binary does not configure or change a running Unraid system.

### Build From Source

```bash
git clone https://github.com/dinglebear-ai/unraid
cd unraid-mcp/unraid-rs
cargo build --release
./target/release/runraid --help
```

Minimum supported Rust version: 1.99.1 (edition 2024).

## Quickstart

### 1. Configure Unraid

Create an Unraid API key in Settings -> API Management, then set:

```bash
export UNRAID_API_URL="https://10-1-0-2.<hash>.myunraid.net:31337/graphql"
export UNRAID_API_KEY="your-api-key-here"
```

Set `UNRAID_API_SKIP_TLS_VERIFY=true` only when your Unraid GraphQL endpoint uses
a certificate your host does not trust.

### 2. Run A Safe CLI Call

```bash
crgx unraid-rmcp -- server --json
```

### 3. Start Loopback HTTP MCP

```bash
UNRAID_RMCP_HOST=127.0.0.1 crgx unraid-rmcp -- serve mcp
```

In another shell:

```bash
curl -sf http://127.0.0.1:40010/health
```

### 4. Make A First MCP Call

```bash
curl -s -X POST http://127.0.0.1:40010/mcp \
  -H "Content-Type: application/json" \
  -H "Accept: application/json, text/event-stream" \
  -d '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"unraid","arguments":{"action":"server"}}}'
```

## Client Configuration

### Claude Code Stdio

```json
{
  "mcpServers": {
    "unraid": {
      "command": "crgx",
      "args": ["unraid-rmcp", "--", "mcp"],
      "env": {
        "UNRAID_API_URL": "https://10-1-0-2.<hash>.myunraid.net:31337/graphql",
        "UNRAID_API_KEY": "your-api-key-here"
      }
    }
  }
}
```

### Claude Code HTTP

```json
{
  "mcpServers": {
    "unraid": {
      "type": "http",
      "url": "http://127.0.0.1:40010/mcp",
      "headers": {
        "Authorization": "Bearer ${UNRAID_RMCP_TOKEN}"
      }
    }
  }
}
```

### Codex / Labby Gateway

Register Unraid through Labby as an HTTP upstream when sharing one long-running
server, or run it directly as stdio for local-only use.

```toml
[mcp_servers.unraid]
command = "crgx"
args = ["unraid-rmcp", "--", "mcp"]
```

### Generic MCP JSON

```json
{
  "command": "runraid",
  "args": ["mcp"],
  "env": {
    "UNRAID_API_URL": "https://10-1-0-2.<hash>.myunraid.net:31337/graphql",
    "UNRAID_API_KEY": "your-api-key-here"
  }
}
```

Do not put `UNRAID_API_KEY`, OAuth secrets, passwords, SSH keys, or upstream
bearer tokens in MCP tool arguments. Use env, config files, or the MCP client's
secret storage. MCP callers never provide credentials, tokens, keys, or secrets
as action arguments.

## Runtime Surfaces

| Surface | Status | Entry point | Purpose |
|---|---:|---|---|
| MCP stdio | Supported | `runraid mcp`, `crgx unraid-rmcp -- mcp` | Local child-process MCP clients. |
| MCP HTTP | Supported | `runraid serve mcp`, `POST /mcp` | Streamable HTTP MCP for local or shared server deployments. |
| CLI | Supported | `runraid <command>` | Scriptable parity and debugging. |
| Prompt | Supported | `server_summary` | Guides a model to call `info` and summarize server state. |
| Resource | Supported | `unraid://schema/mcp-tool` | JSON schema for the `unraid` tool. |
| Health endpoint | Supported | `GET /health` | Unauthenticated liveness check. |
| REST API | Not shipped | N/A | Unraid owns the GraphQL API. |
| Web UI | Not shipped | N/A | Unraid owns the web UI. |

## MCP Tool Reference

Both MCP projections advertise action-specific output schemas. Successful calls
retain the original JSON text block and provide structured content with
`action`, `truncated`, and `result` (the unchanged JSON payload). The legacy
tool discriminates the schema by the enabled action. The documented root and
selected nested fields describe the supported response fragments; additional
upstream fields remain allowed. When the existing text-size limit is exceeded,
the structured response sets `truncated: true` and `result: null`, with
`original_bytes` and `limit_bytes`; it does not expose the oversized payload.
Error and confirmation handling is unchanged.


MCP projection is configurable with `UNRAID_RMCP_PROJECTION` (or `mcp.projection`):

- `legacy` (default) exposes the compatibility tool `unraid`; pass its required `action` argument.
- `atomic` exposes one focused `unraid_<action>` tool for each enabled action. Atomic schemas contain only that action's parameters and mark dispatcher-required fields as required.
- `both` exposes the legacy tool plus all enabled atomic tools for migration. Generated prompts prefer atomic calls in this mode.

Selectors are applied to canonical actions before projection, so the same `[mcp.tools]` policy controls all three modes. Calls from either surface normalize to the same canonical action before scope checks, destructive confirmation, and dispatch.

### Core Actions

| Action | Description | Required params | Optional params |
|---|---|---|---|
| `health_check` | One report on what's wrong: disks, parity, disk temperatures, space, containers, UPS, alerts and syslog errors. See [Health check](#health-check). | none | none |
| `upgrade_check` | What a newer Unraid would break or change on this server. See [Upgrade check](#upgrade-check). | none | `version` |
| `metric_history` | CPU, memory and disk readings over time, with a forecast of when disks fill up. See [History](#history). | none | `metric`, `hours` |
| `config_changes` | Which settings, shares, apps, plugins and disks changed, and when. See [History](#history). | none | `days` |
| `app_search` | Search Community Applications for Docker apps and plugins. See [App search](#app-search). | `query` | `kind`, `limit`, `offset` |
| `array` | Array state, disk health, parity check status, and capacity. | none | none |
| `disks` | Physical disks with SMART status, temperature, size, interface, and partitions. | none | `limit`, `offset`, `name` |
| `docker` | Docker containers with state, status, ports, and update availability. | none | `limit`, `offset`, `state`, `name` |
| `docker_logs` | Container log lines. | `id` | `tail` |
| `vms` | Virtual machines and state. | none | `limit`, `offset`, `state`, `name` |
| `server` | Server identity, LAN/WAN IP, local/remote URLs, GUID, and online status. | none | none |
| `info` | OS, CPU, memory layout, Unraid version, and kernel version. | none | none |
| `shares` | User shares with size, cache settings, and encryption state. | none | `limit`, `offset`, `name` |
| `notifications` | Active warnings and alerts with overview counts. | none | none |

### Health Check

`health_check` (or `runraid health-check`) answers "is anything wrong with the server?" in
one call. It only reads.

- **Findings** come most serious first: `critical`, `warning` or `info`. Each one lists the
  evidence behind it, and names a likely cause only when the evidence points at one. Read
  errors next to connection resets, for example, suggest the cable before the disk.
- **`not_checked`** lists what it couldn't see and why. The Unraid API doesn't return SMART
  details or errors inside ZFS and Btrfs pools, so "no problems found" is never a full bill
  of health.
- **Sleeping disks** stay asleep. It doesn't ask for SMART status or CPU temperature, because
  Unraid's API runs `smartctl` on every disk to answer, which can wake them. `metrics` and
  `disks` still do that.
- **Turned-off actions** stay off. Data from an action in `UNRAID_RMCP_DISABLED_TOOLS` is left
  out of the report. An allowlist of only `health_check` still runs every check.

The syslog check reads the newest 5,000 lines of `/var/log/syslog`, which Unraid starts
afresh at each boot.

### Upgrade Check

`upgrade_check` compares your server with a newer Unraid release, or with one you name in
`version`. It only reads, and never says that an upgrade is safe.

- **Installed plugins** are sorted by the evidence against them. `certain`: the plugin's own
  file or the new release's start-up script rules it out. `strong`: Community Applications
  marks it. `likely`: release notes mention it, or its installed version decides and isn't
  known. All others are named under `no_information`.
- **Release notes** of every release in between are read for known issues and rolling back,
  each quoted with its link.
- **Before you upgrade** lists disabled disks. With the host helper's **Upgrade check
  details** it also covers each plugin's own version limit, free space on the boot drive, and
  changes to its start-up file and driver settings.
- **`not_checked`** names what it couldn't see. How old your boot drive backup is always
  stays there, because Unraid keeps no record.
- **Internet access:** it reads `releases.unraid.net`, `raw.githubusercontent.com` and the
  app list. Your plugin names are compared on this server and aren't sent anywhere. To turn
  it off, add `upgrade_check` to `UNRAID_RMCP_DISABLED_TOOLS`.

There is no CLI command for it.

### History

Unraid keeps no record of past readings or settings. With **Keep history** on (or
`UNRAID_RMCP_HISTORY=true`), this server does, in `history.db` in its data directory. It is off
by default, starts from the moment you turn it on, and needs the HTTP server, not stdio.

- **`metric_history`** has CPU and memory use, and each disk's temperature, free space and error
  count. Each minute is kept for two days and each hour for 180 days. `metric` picks a series,
  such as `free_bytes:disk1`.
- **Forecasts** say when a disk would be full if it kept filling as it did, and how many days of
  readings that is based on. There is none from fewer than three days.
- **Gaps** are listed. They are times when this server or Unraid's API was down.
- **Another box:** readings are kept under the server's name in this server's settings. Delete
  `history.db` if you point that name, or an unnamed server, at another box.
- **`config_changes`** compares settings, shares, apps, plugins and disks once an hour, and keeps
  the differences for a year. It can't say who made a change.
- **Files:** with the host helper's **Change log of files**, it also covers settings files on the
  boot drive. Values that could be secret are left out. For app templates, passwords and the
  start-up file it only notes that they were edited. Only callers with `unraid:host` see these.
- **Disks:** readings wake no sleeping disk. But the file is written every minute, so keep the
  data directory on a pool, not on an array disk that you want to sleep.
- **Turned-off actions** aren't recorded. `UNRAID_RMCP_DISABLED_TOOLS=docker` leaves out apps.

### App Search

`app_search` finds apps in Community Applications by name or by what they do, such as
`query="recipe manager"`. `kind` narrows it to `docker` or `plugin`. It only searches: nothing
is installed.

- **Publishers:** many apps share a name, so each result names its publisher, and `also_from`
  lists the others. A template can run code as root on your server, so the choice matters.
- **Not listed:** apps that are blacklisted, deprecated or hidden from Community Applications
  are counted, not shown.
- **Pages:** up to 20 results at a time, fewer when they're long. Follow `next_offset`.
- **Several servers:** the list is the same for all of them, so it takes no `server`.
- **Where it looks:** the first search downloads the public app list that Community
  Applications uses (about 25 MB, sent compressed where the host supports it). The server
  keeps a small index of it in memory, writes nothing to disk, and asks for a newer list at
  most every 6 hours. Your search text and your Unraid credentials never leave the server.
- **Internet access:** the server needs to reach `assets.ca.unraid.net` or
  `raw.githubusercontent.com`. To turn the feature off, add `app_search` to
  `UNRAID_RMCP_DISABLED_TOOLS`.

There is no CLI command for it, because each run would download the whole list again.

### System Actions

| Action | Description |
|---|---|
| `services` | Running system services with uptime. |
| `network` | Network access URLs and addresses. |
| `metrics` | Live CPU, memory, and temperature sensor data. |
| `vars` | System configuration variables. |
| `registration` | License type, state, and expiry. |
| `flash` | USB flash drive details. |

### Log And Storage Actions

| Action | Description | Required params | Optional params |
|---|---|---|---|
| `log_files` | Available log files with sizes and modified times. | none | none |
| `log_file` | Read a log file. | `path` | `lines`, `start_line` |
| `parity_history` | Past parity check results. | none | none |
| `rclone` | Backup remote configurations and drive names. | none | none |

### UPS, Remote, Plugin, And Meta Actions

| Action | Description |
|---|---|
| `ups` | UPS devices, charge, runtime, and load. |
| `ups_config` | UPS monitoring configuration. |
| `remote_access` | WAN access and port forwarding configuration. |
| `connect` | Unraid Connect dynamic remote access state. |
| `plugins` | Installed community plugins with versions. |
| `servers_configured` | The Unraid servers this install manages, and which ones answer. |
| `status` | Server observability: version, PID, uptime, and counters. |
| `help` | Markdown reference for the actions enabled by server policy. |

Pagination and filtering are MCP-only. List actions return a paginated envelope
with `items`, `total`, `limit`, `offset`, `has_more`, and `next_offset`.

## CLI Reference

All CLI commands accept `--json` for machine-readable output.

```bash
runraid servers-configured [--json]
runraid --server <name> <command>   # with several servers
runraid health-check [--json]
runraid array [--json]
runraid disks [--json]
runraid docker [--json]
runraid docker logs <id> [--tail N] [--json]
runraid vms [--json]
runraid server [--json]
runraid info [--json]
runraid shares [--json]
runraid notifications [--json]
runraid services [--json]
runraid network [--json]
runraid metrics [--json]
runraid vars [--json]
runraid registration [--json]
runraid flash [--json]
runraid log-files [--json]
runraid log <path> [--lines N] [--start-line N] [--json]
runraid parity-history [--json]
runraid rclone [--json]
runraid ups [--json]
runraid ups-config [--json]
runraid remote-access [--json]
runraid connect [--json]
runraid plugins [--json]
runraid doctor [--json]
runraid setup check [--json]
runraid setup repair [--json]
```

These actions are MCP-only: `status`, `app_search`, `upgrade_check`, `metric_history`,
`config_changes` and everything that needs the [host helper](#host-helper). `setup`, `doctor` and
`runraid host add`, which pairs this server with [another box](#helpers-on-other-boxes), are
CLI-only.

## Configuration

When `UNRAID_HOME` is non-empty, the binary reads `<UNRAID_HOME>/.env`.
Otherwise host installs read `~/.unraid/.env` and containers read `/data/.env`.
Non-empty process environment values override `.env`; empty plugin placeholders
inherit persisted `.env` values instead of clearing them. A present but malformed
`.env` is rejected so parsing cannot silently skip a later deny rule or credential.

| Variable | Default | Purpose |
|---|---|---|
| `UNRAID_API_URL` | unset | Full Unraid GraphQL endpoint URL. |
| `UNRAID_API_KEY` | unset | API key for the `x-api-key` header. |
| `UNRAID_API_SKIP_TLS_VERIFY` | `false` | Skip TLS certificate verification for self-signed endpoints. |
| `UNRAID_API_CA_BUNDLE` | _(unset)_ | Path to a PEM CA bundle to trust. Prefer this over skipping verification for a private CA; startup fails if the file is unreadable or not a PEM bundle. |
| `UNRAID_API_TIMEOUT_SECS` | `30` | Seconds to wait for one Unraid API response. Raise it (and your MCP client's own timeout) to wait out slow Docker updates. |
| `UNRAID_API_NAME` | _(unset)_ | Name of that server. Required once there are more. |
| `UNRAID_SERVERS` | _(unset)_ | Comma-separated names of more servers. See [Several Unraid Servers](#several-unraid-servers). |
| `UNRAID_SERVER_<NAME>_API_*` | _(unset)_ | `URL`, `KEY`, `SKIP_TLS_VERIFY`, `CA_BUNDLE` and `TIMEOUT_SECS` for one of them. |
| `UNRAID_DEFAULT_SERVER` | first server | Server that reads use when none is named. Never used for changes. |
| `UNRAID_HOME` | platform default | Exact data directory for `.env`, auth DB, and JWT key; overrides `/data` or `~/.unraid`. |
| `UNRAID_RMCP_HOST` | `0.0.0.0` | HTTP bind host. |
| `UNRAID_RMCP_PORT` | `40010` | HTTP bind port. |
| `UNRAID_RMCP_PROJECTION` | `legacy` | MCP tool projection: `legacy`, `atomic`, or `both`. |
| `UNRAID_RMCP_ENABLED_TOOLS` | unset | Comma-separated MCP tool/action allowlist; empty means all. |
| `UNRAID_RMCP_DISABLED_TOOLS` | unset | Comma-separated MCP tool/action denylist; deny rules win. |
| `UNRAID_RMCP_HISTORY` | `false` | Keep readings and changes to settings for [history](#history). |
| `UNRAID_RMCP_ALLOW_HOST_ACTIONS` | `false` | Let this server grant `unraid:host`, which the [host helper](#host-helper) actions need. |
| `UNRAID_HELPER_SOCKET` | unset | Local socket of the host helper. The Unraid plugin sets it. |
| `UNRAID_HELPER_SSH` | unset | Address and SSH host key of the first server's box, for [its host helper](#helpers-on-other-boxes). Named servers use `UNRAID_SERVER_<NAME>_HELPER_SSH`. |
| `UNRAID_RMCP_SERVER_NAME` | `unraid-rmcp` | Advertised MCP server name. |
| `UNRAID_RMCP_TOKEN` | unset | Static bearer token for HTTP MCP. |
| `UNRAID_RMCP_NO_AUTH` | `false` | Disable auth only for loopback development. |
| `UNRAID_RMCP_DISABLE_HTTP_AUTH` | `false` | Compatibility alias for disabling auth. |
| `UNRAID_NOAUTH` | `false` | Trust an upstream gateway to enforce auth. |
| `UNRAID_RMCP_ALLOWED_HOSTS` | unset | Extra accepted Host header values. |
| `UNRAID_RMCP_ALLOWED_ORIGINS` | unset | Extra accepted CORS origins. |
| `UNRAID_RMCP_PUBLIC_URL` | unset | Public URL for OAuth metadata. |
| `UNRAID_RMCP_AUTH_MODE` | `bearer` | `bearer` or `oauth`. |
| `UNRAID_RMCP_GOOGLE_CLIENT_ID` | unset | Google OAuth client ID. |
| `UNRAID_RMCP_GOOGLE_CLIENT_SECRET` | unset | Google OAuth client secret. |
| `UNRAID_RMCP_AUTH_ADMIN_EMAIL` | unset | Admin email for OAuth bootstrap. |
| `UNRAID_RMCP_AUTH_ALLOWED_REDIRECT_URIS` | unset | Comma-separated HTTPS redirect URI patterns allowed during OAuth dynamic client registration. Loopback HTTP callbacks are allowed automatically. |

Tool selectors may target the entire surface (`*`, `unraid`, or `unraid.*`) or a single canonical action (`docker_logs` or `unraid.vm_reset`). Selectors do not change between projection modes. Tool discovery and `unraid://schema/mcp-tool` reflect the active projection and expose only enabled actions and their parameters; disabled calls are still rejected when a client uses a stale cached schema. Atomic tool annotations derive read-only and destructive hints from the same canonical scope and elicitation metadata. Invalid selectors, projection values, and unknown TOML fields fail configuration loading.

A set, non-empty `UNRAID_RMCP_ENABLED_TOOLS` / `UNRAID_RMCP_DISABLED_TOOLS`
**replaces** the corresponding `[mcp.tools]` list from `config.toml` — env and
toml are never merged, so the env var is the complete policy for that list.
An env var set to the empty string is treated as a placeholder: a matching
value from `<UNRAID_HOME>/.env`, `~/.unraid/.env`, or `/data/.env` is loaded when
present, otherwise it behaves as unset. A non-empty value that parses to zero selectors (for example
`","`) fails startup. This policy governs the MCP surface only; the `runraid`
CLI is not filtered by `[mcp.tools]`.

## Several Unraid Servers

One install can manage several Unraid servers. With one server you don't need
any of this, and your settings stay as they are.

Give your first server a name and list the others:

```bash
UNRAID_API_NAME=tootie
UNRAID_API_URL=https://tootie.example/graphql
UNRAID_API_KEY=...

UNRAID_SERVERS=shart,backup-box
UNRAID_SERVER_SHART_API_URL=https://shart.example/graphql
UNRAID_SERVER_SHART_API_KEY=...
UNRAID_SERVER_BACKUP_BOX_API_URL=https://backup-box.example/graphql
UNRAID_SERVER_BACKUP_BOX_API_KEY=...
```

Names use lowercase letters, digits and hyphens. A hyphen becomes `_` in the variable
names. An address or key for a name that isn't listed stops the server from starting. `config.toml` takes the same settings as `[servers.shart]`, and
`config.example.toml` shows them.

- **Every change names its server.** Without `server`, or with a name that isn't
  configured, nothing is sent. There is no default for changes.
- **Reads can leave it out.** They use the first server, or `UNRAID_DEFAULT_SERVER`.
  With only `UNRAID_SERVERS` and no default, reads need a name too.
- **Results say where they came from**, in `_server`. Errors name the server as well.
- **A confirmation names the server**, and approves the change on that server only.
- **Each key only goes to its own server.** A redirect to anywhere else isn't followed,
  and two servers with the same address are refused at startup.
- **A server that is down only fails its own calls.** `servers_configured` lists the
  servers and which ones answer. `/health` says how many don't, without names.

```json
{"action": "docker_restart", "id": "<container_id>", "server": "shart"}
```

```bash
runraid servers-configured
runraid --server shart docker
```

IDs belong to one server, so look them up on the server you're changing. The tool
selectors apply to every server. `servers` is a different action: it returns what
Unraid Connect knows.

## Authentication

Stdio MCP runs as a local trusted child process and does not use HTTP auth.

HTTP MCP auth policy:

| State | Condition | Behavior |
|---|---|---|
| Loopback dev | `UNRAID_RMCP_HOST` starts with `127.` or auth is explicitly disabled on loopback | Local unauthenticated development is allowed. |
| Mounted bearer | Non-loopback with `UNRAID_RMCP_TOKEN` | Requires `Authorization: Bearer <token>` and action scopes. |
| Mounted OAuth | `UNRAID_RMCP_AUTH_MODE=oauth` | Uses Google OAuth/JWT through `lab-auth`. |
| Trusted gateway | `UNRAID_NOAUTH=true` | Assumes a reverse proxy or gateway already enforced auth. |

Read actions require `unraid:read`; mutating actions require `unraid:admin`. Host
helper actions require `unraid:host`, which neither of the others includes.
Configured static bearer tokens are operator credentials and receive admin scope.
They also receive `unraid:host` once `UNRAID_RMCP_ALLOW_HOST_ACTIONS` is on, and only
then can an OAuth client ask for it.
OAuth clients receive the scopes granted by the authorization flow. Hosted clients that use dynamic client registration must register an HTTPS callback present in `UNRAID_RMCP_AUTH_ALLOWED_REDIRECT_URIS`; loopback HTTP callbacks are accepted automatically. Prefer exact callback URLs, for example `https://grok.com/connectors/oauth/callback`, and use wildcard patterns only when the client requires them.

## Host Helper

A few things can't be done through the Unraid API. On installs from the Unraid
plugin, a small root process called the host helper does them. It listens on a
local socket, never on the network, and answers only the MCP server's own user.

It is off until you switch it on in **Settings > Unraid MCP**, under **Host
helper**. Three switches have to be on:

1. **Run the host helper** starts the process.
2. One switch for each group of actions below, such as **Disk usage** or **App backups**.
   **Upgrade check details** adds to `upgrade_check`, and **Change log of files** adds to
   `config_changes`. The MCP server can't change these or the first switch. Each switch also
   gives the helper only the root rights that its group needs.
3. **Let MCP clients use it** lets this server grant the `unraid:host` scope.

Host actions also need sign-in, so they are unavailable over stdio, with HTTP auth
disabled, and on a loopback bind. While they can't be used they are left out of the
tool list, and `status` says why. With a [paired box](#helpers-on-other-boxes) they stay in
the list, and a call that can't run says why. Everything else works the same without the helper.

The helper works only for the box it runs on. With [several servers](#several-unraid-servers),
name that box's server: a call for any other is refused, unless that box is
[paired](#helpers-on-other-boxes). The helper compares its own
GUIDs with the ones that server's Unraid API reports, so it doesn't matter which
address you use, and host actions need that API to answer.

### Helpers on other boxes

A helper on another Unraid box answers this server over SSH once that box's owner lets
it in. This is also how a server that doesn't run on Unraid, such as the container or
the npm package, gets host actions. The box needs the Unraid MCP plugin, whose own
server can stay off, and SSH switched on.

1. Add the box as [a server](#several-unraid-servers) if it isn't one yet, then run
   `runraid --server shart host add`. It makes an SSH key for this server the first time
   and prints a link to the box's settings page. Leave `--server` out if you only have one.
2. Open the link and sign in. Under **Other servers**, compare the fingerprint, give this
   server a name and choose **Allow this server**. Under **Host helper**, switch on what it
   may use.
3. Copy the line the page shows into this server's settings and restart it:

   ```bash
   UNRAID_SERVER_SHART_HELPER_SSH='shart.lan:22 ssh-ed25519 AAAA...'
   UNRAID_RMCP_ALLOW_HOST_ACTIONS=true
   ```

   For the first server the variable is `UNRAID_HELPER_SSH`. In `config.toml` it is
   `ssh` in `[unraid.helper]` or `[servers.shart.helper]`.

- The key can do one thing on the box: pass a request to the helper. It opens no shell
  and forwards nothing, and the helper makes the same checks as for a local request.
- The line holds the box's own SSH host key, so a machine that takes over its address is
  refused, from the first connection.
- The key is `host-helper-ssh-key` in the data directory. Keep it private. In a container,
  that directory has to be a volume, or the key is gone with the container.
- To stop, choose **Remove** on the box's settings page. The key gets no new connection from
  then on. One that is already open ends by itself; to cut it at once, switch the host helper off.
  Then take the line out of this server's settings.
- No MCP client can add, allow or remove a box.

### Disk usage

| Action | What it does | Optional arguments |
|---|---|---|
| `disk_usage` | Starts a background scan and says which disks it reads and skips | `shares`, `disks`, `wake_disks`, `max_minutes` (1 to 240, default 30), `dry_run` |
| `disk_usage_result` | Progress, or totals by disk, share and folder once the scan ends | `id`, `share`, `depth` (1 to 3, default 2), `limit` (1 to 100, default 20) |
| `disk_usage_cancel` | Stops the scan and keeps what it has counted | `id` |

- A scan reads the array disks and pools themselves and never `/mnt/user`, so a file
  counts once. It doesn't follow symlinks or leave the disk it is on.
- Sleeping disks are skipped and named. `wake_disks: true` reads them, which wakes them.
- One scan runs at a time. The last three results stay in memory until the helper
  restarts.
- Results name shares and the top two folder levels in each, never files.
- `stuck_files` lists files on a disk where the share's setting means the mover will
  leave them.
- Snapshots and copies that share blocks aren't told apart, so a disk's own used figure
  can differ. The result shows both.

### Security check

`security_check` reports what the box's settings leave open. It takes no arguments and only
reads.

- Settings: shares and the boot drive that guests can open over SMB or NFS, a missing root
  password, Telnet, UPnP, a web page without encryption, and Unraid Connect's remote access.
- Apps: which ones are privileged or were given Docker's socket, and which listen on your
  network, also through another app's network.
- It can't see your router's port forwards and doesn't look for known bugs inside apps. It also
  doesn't look at SSH, VM screens, or other folders and devices that apps were given.
  `not_checked` says so, along with anything it couldn't read.
- It asks Docker and reads Unraid's files, and never returns a password or its hash.

### Maintenance

| Action | What it does | Arguments |
|---|---|---|
| `mover_status` | Whether the mover runs, and how far it is | none |
| `mover_start`, `mover_stop` | Start or stop it, after you confirm | none |
| `smart_report` | A disk's SMART health, error log and self-tests | `disk`, `wake_disk` |
| `smart_test` | Have a disk test itself: about two minutes, or hours with `long`, which you confirm | `disk`, `long`, `wake_disk` |
| `smart_test_stop` | End a self-test | `disk` |
| `snapshot_list` | Snapshots, and the shares that can have them | none |
| `snapshot_take` | Take a snapshot of one share on one ZFS or Btrfs disk or pool | `disk`, `share` |
| `snapshot_delete` | Delete a snapshot this server took, after you confirm | `disk`, `share`, `snapshot` |
| `share_create` | Make a share with Unraid's default settings, after you confirm | `new_share` |

- The mover isn't started during a parity check, or while a disk is marked to be emptied.
- Sleeping disks aren't woken for SMART unless `wake_disk` says so, and `snapshot_list` skips them.
- `test_running` says whether the disk really started its test. Some can't.
- A snapshot is refused on a disk that is 90% full, and past 50 per share. Nothing here goes
  back to a snapshot. It is on the same disk as its share, so it isn't a backup.
- A share needs its own ZFS dataset or Btrfs subvolume for this. Unraid gives every new share on
  ZFS a dataset, but on Btrfs it makes a plain folder, so those have no snapshots.
- A new share gets a free name only. Unraid chooses its disk or pool, which the answer names, and
  its settings are changed on Unraid's own page.

These, and the groups below, only make changes on Unraid 7.

### App backups

| Action | What it does | Arguments |
|---|---|---|
| `app_backup` | Back up one app's appdata folders and template to a share, after you confirm | `app`, `share`, `dry_run` |
| `app_backups` | List backups, also those of the Appdata Backup plugin | none |
| `app_backup_check` | Unpack a backup and test it | `backup` |
| `app_restore` | Put a backup in place of the app's folders, after you confirm | `backup` |
| `task_status`, `task_cancel` | Progress and result of the last long job, or stop it | none |

- The app is stopped while its data is packed, and is started again even if the backup fails.
- Only folders in the appdata share are included. The plan names what isn't, such as volumes.
- An app that was made with `--rm` is refused while it runs, because Docker deletes it on stopping.
- Backups are in `runraid-backups` in the share you choose. They can hold
  passwords. Other users can't open them, but an app that runs as root and was given that share
  can, and could also change them. The plan names such apps. Nothing here deletes backups.
- A check compares checksums, reads the whole archive and runs SQLite's own check on each
  database. It can't check PostgreSQL or MariaDB, or whether the app starts.
- A restore keeps the folders it replaces beside the new ones. It can't replace a folder that is a
  ZFS dataset or has one in it; the plan of a backup names those. Backups of the Appdata Backup
  plugin can be checked here but are restored on that plugin's page.
- A job that writes doesn't start, and stops, when there is less than 5% or 5 GiB of space left.

### Cleaning up after removed apps

`cleanup_find` looks for appdata folders that nothing uses, and lists unused images and volumes.
`task_status` has the result. A folder can then be set aside with `cleanup_set_aside`, put back
with `cleanup_put_back`, and deleted a day later with `cleanup_delete`. You confirm each of
those three.

- A folder counts as used if a container, app template, Compose stack, VM, user script or
  plugin setting mentions it. In doubt it is listed under `not_sure` and can't be touched.
- Unraid keeps an app's template after the app is removed. Delete the template on the Docker
  page first if the app won't come back.
- This server's own `unraid-mcp` folder and its backups are never listed.
- ZFS datasets and folders on several disks are only reported, and so are images and volumes.

### User scripts

`script_list`, `script_run` and `script_log` work with the User Scripts plugin. The owner allows
scripts one by one in **Settings > Unraid MCP**. After an edit, a script has to be allowed again.
Each run is confirmed, and a script's own rules, such as `noParity`, hold. Scripts run as root.
They can't be created, edited, scheduled or given arguments from here.

## Safety And Trust Model

- Unraid API keys are loaded from config/env only.
- MCP callers select actions and arguments, not upstream credentials.
- Listing, reading, or updating Unraid API keys never returns their secrets. Creating
  a key asks for confirmation and returns the new key's secret once.
- Destructive actions ask the user to confirm through MCP form elicitation before
  dispatch. The form names the container, VM, disk, or API key an ID
  points at, and lists every argument that will be sent, with secrets hidden.
  A decline, cancellation, malformed response, or client without elicitation
  support stops the operation before the GraphQL request is sent.
- Over HTTP, confirmation needs a client on MCP protocol `2026-07-28` or later that
  supports form elicitation: the server answers with `input_required` and runs the
  action when the client retries with the user's approval. An approval covers that
  exact call, works once, and expires after 15 minutes. Older clients that support
  form elicitation can confirm over stdio.
- The client shows the form and returns the answer, so a confirmation is only as
  trustworthy as the client. It stops an agent working through a client that asks
  you. It does not stop a program that holds an `unraid:admin` or `unraid:host` token
  and answers its own form. Keep such tokens out of an agent's reach, or disable actions with
  the tool policy.
- Ordinary mutations remain directly available after `unraid:admin` authorization;
  the server does not add a second confirmation parameter or disable writes.
- The host helper takes a fixed set of typed requests. None carries a command or a
  path, and names are checked against lists from Unraid, Docker and the owner.
- The helper limits what an agent can do, not what a stolen Unraid API key can. An
  admin key can install a plugin through the Unraid API, and plugins run as root.
- `log_file` reads through the Unraid GraphQL API, not arbitrary local files.
- Non-loopback HTTP deployments must use bearer auth, OAuth, or a trusted
  authenticated gateway.
- This bridge does not sandbox Unraid itself. Unraid remains responsible for API
  permissions and GraphQL response semantics.

## Architecture

```text
GraphQL operations (src/graphql.rs)  queries + mutations
        |
UnraidService (src/app.rs)           action behavior and response shaping
        |
MCP scope + elicitation              authorization and destructive approval
        |
MCP shim      (src/mcp/tools.rs)     JSON args -> service -> Value
CLI shim      (src/cli.rs)           argv -> service -> stdout
```

## Distribution Contract

- `Cargo.toml`, `Cargo.lock`, both `version` and `binaryVersion` in
  `packages/unraid-rmcp/package.json`, `.release-please-manifest.json`, agent
  manifests, and `server.json` must agree on the released version.
- crates.io publishes `lab-auth` first and `unraid-rmcp` second through
  `.github/workflows/crates-publish.yml`; automatic publication stays disabled
  until `CRATES_IO_PUBLISHING_ENABLED=true` and the `crates-io` environment holds
  `CARGO_REGISTRY_TOKEN`.
- GitHub Releases publish Linux x86-64 and native Apple Silicon `runraid` archives consumed by CRGX and
  cargo-binstall through the manifest metadata in `Cargo.toml`.
- The npm package remains a compatibility surface only. Automatic npm publishing
  is enabled only when `NPM_TRUSTED_PUBLISHING_ENABLED=true`.
- Docker/OCI metadata uses `ghcr.io/dinglebear-ai/unraid-rmcp:<version>`.
- `agents/unraid-rs/.mcp.json` must launch `npx -y @dinglebear/unraid mcp` so
  stdio clients resolve the published npm package.
- The root README is curated. `docs/INVENTORY.md` is the curated inventory for
  actions, CLI commands, env vars, HTTP endpoints, and dependencies.

## Development

```bash
cargo fmt --check
cargo test
cargo clippy -- -D warnings
cargo build --release
npm --prefix packages/unraid-rmcp run check
```

## Verification

Run from `unraid-rs/`. The shared checker lives in this repository; no personal
checkout or external documentation script is required. The npm `check` command
also performs a packed-install smoke test and requires a supported Linux x64 or macOS arm64
platform; `npm --prefix packages/unraid-rmcp test` runs the portable wrapper tests.

```bash
python3 ../.github/scripts/check_documentation.py
npm --prefix packages/unraid-rmcp run check
cargo check
cargo test
git diff --check
```

Runtime smoke requires an explicitly selected disposable test server and
privately supplied credentials. It is not part of the offline documentation gate.

```bash
UNRAID_API_URL=https://your-test-server.example/graphql \
UNRAID_API_KEY=... \
runraid server --json
```

HTTP smoke:

```bash
UNRAID_RMCP_HOST=127.0.0.1 runraid serve mcp
curl -sf http://127.0.0.1:40010/health
```

## Deployment

Use loopback for local development:

```bash
UNRAID_RMCP_HOST=127.0.0.1 runraid serve mcp
```

Use Docker Compose for shared HTTP deployment:

```bash
cp .env.example .env
docker compose up -d
```

When binding to a non-loopback address, configure `UNRAID_RMCP_TOKEN`,
`UNRAID_RMCP_AUTH_MODE=oauth`, or `UNRAID_NOAUTH=true` behind an authenticated
gateway.

## Troubleshooting

| Symptom | Check |
|---|---|
| `UNRAID_API_URL` or `UNRAID_API_KEY` is missing | Set it in env or `~/.unraid/.env`. |
| TLS errors against Unraid | Point `UNRAID_API_CA_BUNDLE` at your CA's PEM bundle to keep verification on. Use `UNRAID_API_SKIP_TLS_VERIFY=true` only when you have no bundle. |
| An action "timed out — outcome unknown" | Unraid accepted the request but did not finish within `UNRAID_API_TIMEOUT_SECS`. Large image pulls can take minutes. Check the container before retrying, because a retry can start the update again. |
| HTTP `/mcp` returns unauthorized | Set `UNRAID_RMCP_TOKEN` and send `Authorization: Bearer <token>`. |
| Stdio client hangs or logs JSON errors | Ensure client config runs `unraid-rmcp mcp`, not the default HTTP server mode. |
| Large list response is truncated | Use `limit`, `offset`, `name`, or `state` filters on MCP list actions. |
| `docker_logs` fails | Pass a valid container `id` and optional `tail`. |

## Related Servers

- [soma](https://github.com/jmagar/soma) - RMCP runtime for provider-backed MCP servers.
- [unifi-rmcp](https://github.com/jmagar/runifi) - UniFi controller REST API bridge.
- [tailscale-rmcp](https://github.com/jmagar/rtailscale) - Tailscale API bridge for devices, users, and tailnet operations.
- [apprise-rmcp](https://github.com/jmagar/rapprise) - Apprise notification fan-out bridge for many delivery backends.
- [gotify-rmcp](https://github.com/jmagar/rgotify) - Gotify push notification bridge for sends, messages, apps, and clients.
- [arcane-rmcp](https://github.com/jmagar/rarcane) - Arcane Docker management bridge for containers and related resources.
- [yarr](https://github.com/jmagar/yarr) - Media-stack bridge for Sonarr, Radarr, Prowlarr, Plex, and related services.
- [ytdl-rmcp](https://github.com/jmagar/rytdl) - Media download and metadata workflow server.
- [synapse-rmcp](https://github.com/jmagar/synapse) - Local Synapse workflow server for scout and flux actions.
- [cortex](https://github.com/jmagar/cortex) - Syslog and homelab log aggregation MCP server.
- [axon](https://github.com/jmagar/axon) - RAG, crawl, scrape, extract, and semantic search project.
- [labby](https://github.com/jmagar/labby) - Homelab control plane and MCP gateway project.
- [lumen](https://github.com/jmagar/lumen) - Local semantic code search MCP server.

## Documentation

- `CLAUDE.md` is the curated local operating guide for contributors and agents.
- `docs/INVENTORY.md` is the curated/generated inventory for actions, CLI
  commands, env vars, HTTP endpoints, and dependencies.
- `docs/stack/ARCH.md` is the curated architecture guide.
- `agents/unraid-rs/skills/unraid/SKILL.md` is the agent usage guide.
- `src/` is the source of truth for current GraphQL queries, config defaults,
  auth behavior, and CLI parsing.

## License

MIT. See [LICENSE](LICENSE).
