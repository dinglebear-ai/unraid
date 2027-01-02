![Unraid](https://raw.githubusercontent.com/dinglebear-ai/unraid/main/assets/brand/banner.png)

# unraid-rmcp

Ask Claude, Codex or another AI app about your Unraid server, and let it help you run it. It can
check disks, read logs, find out why an app is down, restart containers and start VMs.

This is an MCP server, a program that gives your AI app new tools. It is also a command line tool,
`runraid`, that answers the same questions in a terminal.

**Try it in a minute.** With [Node.js](https://nodejs.org) 18 or newer and your
[API address and key](#1-get-your-api-address-and-key) set, this shows your server's name, address
and status:

```bash
npx -y @dinglebear/unraid server --json
```

**Good to know before you start**

- It can change things, not only read them. Each change needs the `unraid:admin` permission, and
  risky ones also ask you to confirm first in your AI app. Commands you type in a terminal
  [don't ask](#in-a-terminal).
- It doesn't replace Unraid's web page, run commands that an AI app makes up, or keep different
  people's servers apart.
- Ready-made programs exist for Linux on x86-64 and Macs with Apple silicon. The container is for
  Linux on x86-64 (`linux/amd64`).

## Contents

- [Install](#install)
- [Set it up](#set-it-up)
- [Connect your AI app](#connect-your-ai-app)
- [What it can do](#what-it-can-do)
- [In a terminal](#in-a-terminal)
- [Settings](#settings)
- [Several Unraid servers](#several-unraid-servers)
- [Who can use it](#who-can-use-it)
- [Host helper](#host-helper)
- [How it keeps you safe](#how-it-keeps-you-safe)
- [Keep it running](#keep-it-running)
- [When something goes wrong](#when-something-goes-wrong)
- [Names](#names)
- [Work on it](#work-on-it)
- [Other servers like this](#other-servers-like-this)
- [More docs](#more-docs)
- [License](#license)

## Install

On an Unraid box, the easiest way is the [Unraid MCP plugin](https://github.com/dinglebear-ai/unraid/tree/main/plugins/mcp#readme).
It brings this server with it, sets it up and adds a settings page. On any other computer, pick one:

| How | Command | Good for |
|---|---|---|
| npx | `npx -y @dinglebear/unraid --help` | Trying it, and AI apps on your own computer. It needs Node.js 18 or newer. |
| Installer | `curl -fsSL https://raw.githubusercontent.com/dinglebear-ai/unraid/main/unraid-rs/scripts/install.sh \| bash` | Keeping `runraid` on Linux x86-64 or an Apple silicon Mac. It goes in `~/.local/bin`. |
| Docker | See [Keep it running](#keep-it-running) | One server that several apps share |
| From source | `cargo build --release` | Working on the code. The program ends up in `target/release/runraid`. |
| Claude Code plugin | `claude --plugin-dir ./agents/unraid-rs` | Trying the plugin from a copy of this repo, run from its top folder. It needs `runraid` on your `PATH`. |

Installing the program changes nothing on your Unraid server.

### With npx

npx downloads the program the first time and runs it:

```bash
npx -y @dinglebear/unraid --help
npx -y @dinglebear/unraid mcp
npx -y @dinglebear/unraid server --json
```

To stay on one version, write `@dinglebear/unraid@<version>`.

The installer and the npm package both get `runraid` from GitHub Releases and check its SHA-256
checksum for you. On a Mac the program runs natively, without Rosetta. Run `runraid --version` to
see that it works.

`unraid-rmcp` isn't on crates.io yet, so `cargo install unraid-rmcp` and `crgx unraid-rmcp` don't
work for now.

### From source

```bash
git clone https://github.com/dinglebear-ai/unraid
cd unraid/unraid-rs
cargo build --release
./target/release/runraid --help
```

You need Rust 1.99.1 or newer (edition 2024).

## Set it up

### 1. Get your API address and key

In the Unraid web page, open **Settings > Management Access > API Keys** and create a key. Then tell
the server where your Unraid is and what the key is:

```bash
export UNRAID_API_URL="https://10-1-0-2.<hash>.myunraid.net:31337/graphql"
export UNRAID_API_KEY="your-api-key-here"
```

If you see a certificate error, read [When something goes wrong](#when-something-goes-wrong) before
you turn the check off.

### 2. Check that it can reach Unraid

```bash
npx -y @dinglebear/unraid server --json
```

This only reads. If it prints your server's name, you can [connect your AI app](#connect-your-ai-app).
Most people can stop here: the app starts the server by itself when it needs it.

### 3. Or start it as a server of its own

Do this when several apps should share it, or when your app connects over HTTP:

```bash
UNRAID_RMCP_HOST=127.0.0.1 npx -y @dinglebear/unraid serve mcp
```

`127.0.0.1` means that only this computer can reach it, and it then asks for no password. In another
terminal, check that it is up:

```bash
curl -sf http://127.0.0.1:40010/health
```

Then call a tool:

```bash
curl -s -X POST http://127.0.0.1:40010/mcp \
  -H "Content-Type: application/json" \
  -H "Accept: application/json, text/event-stream" \
  -d '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"unraid","arguments":{"action":"server"}}}'
```

## Connect your AI app

There are two ways. With **stdio** the app starts the server itself, on the same computer. With
**HTTP** the app connects to a server that is already running.

### Claude Code

Stdio:

```json
{
  "mcpServers": {
    "unraid": {
      "command": "npx",
      "args": ["-y", "@dinglebear/unraid", "mcp"],
      "env": {
        "UNRAID_API_URL": "https://10-1-0-2.<hash>.myunraid.net:31337/graphql",
        "UNRAID_API_KEY": "your-api-key-here"
      }
    }
  }
}
```

HTTP:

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

### Codex

```toml
[mcp_servers.unraid]
command = "npx"
args = ["-y", "@dinglebear/unraid", "mcp"]
```

Keep your API address and key in `~/.unraid/.env`, where the server finds them by itself.

To share one server between apps through [Labby](https://github.com/dinglebear-ai/labby), start it
over HTTP and add its address to Labby.

### Any other app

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

Never type your Unraid API key, or any password, SSH key or token for another service, into a chat.
Keep them in the settings, a settings file or your app's own place for secrets. Apps never need to
send the Unraid API key.

## What it can do

Each thing it can do is called an action, such as `array` or `docker_restart`. This guide lists the
ones for looking around. The `help` action lists every one that is turned on, also those that
change something, and so does the
[full list for AI apps](https://github.com/dinglebear-ai/unraid/blob/main/agents/unraid-rs/skills/unraid/references/actions.md).

`UNRAID_RMCP_PROJECTION` (or `mcp.projection` in `config.toml`) decides how your app sees them:

- `legacy` (default): one tool, `unraid`. The app says which `action` it wants.
- `atomic`: a separate tool for each action, named `unraid_<action>`, with only that action's own
  settings.
- `both`: all of them, for while you switch over. The ready-made prompts then use the separate tools.

[Turning actions off](#turn-actions-off), permissions and confirmations work the same in all three.

The server also offers a prompt, `server_summary`, that has your app sum up how the server is doing,
and a resource, `unraid://schema/mcp-tool`, that describes the tools in JSON.

### The basics

| Action | What you get | You must give | You can add |
|---|---|---|---|
| `health_check` | One report on what's wrong: disks, parity, disk temperatures, space, containers, UPS, alerts and syslog errors. See [Health check](#health-check). | nothing | nothing |
| `upgrade_check` | What is known that a newer Unraid would break on this server. See [Upgrade check](#upgrade-check). | nothing | `version` |
| `metric_history` | CPU, memory and disk readings over time, with a forecast of when disks fill up. See [History](#history). | nothing | `metric`, `hours` |
| `config_changes` | Which settings, shares, apps, plugins and disks changed, and when. See [History](#history). | nothing | `days` |
| `app_search` | Docker apps and plugins in Community Applications. See [App search](#app-search). | `query` | `kind`, `limit`, `offset` |
| `array` | Whether the array is started, disk health, parity check and space | nothing | nothing |
| `disks` | The physical disks, with SMART status, temperature, size, connection and partitions | nothing | `limit`, `offset`, `name` |
| `docker` | Containers, whether they run, their ports and whether an update is waiting | nothing | `limit`, `offset`, `state`, `name` |
| `docker_logs` | Log lines of one container | `id` | `tail` |
| `vms` | Virtual machines and whether they run | nothing | `limit`, `offset`, `state`, `name` |
| `server` | The server's name, addresses at home and on the internet, GUID and whether it is online | nothing | nothing |
| `info` | Operating system, CPU, memory, Unraid version and kernel version | nothing | nothing |
| `shares` | User shares with their size, cache settings and encryption | nothing | `limit`, `offset`, `name` |
| `notifications` | Current warnings and alerts, with counts | nothing | nothing |

Long lists come in pages. An answer then has `items`, `total`, `limit`, `offset`, `has_more` and
`next_offset`. An answer over about 40 KB is cut short and says so.

### Health check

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

### Upgrade check

`upgrade_check` compares your server with a newer Unraid release, or with one you name in
`version`. It only reads, and never says that an upgrade is safe.

- **Installed plugins** are sorted by the evidence against them. `certain`: the plugin's own
  file or the new release's start-up script rules it out. `strong`: Community Applications
  marks it. `likely`: release notes mention it, or its installed version decides and isn't
  known. All others are named under `no_information`.
- **Release notes** of every release in between are read for known issues and rolling back,
  each quoted with its link.
- **Before you upgrade** lists disks that are disabled, missing or being rebuilt, and disks that use
  ReiserFS, which Unraid dropped in 7.3. With the host helper's **Upgrade check
  details** it also covers each plugin's own version limit, free space on the boot drive, and
  changes to its start-up file and driver settings.
- **`not_checked`** names what it couldn't see. Other changes in the release notes aren't shown, so
  read those too. How old your boot drive backup is always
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

### App search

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
  most every 6 hours. Your search text and your Unraid address and key never leave the server.
- **Internet access:** the server needs to reach `assets.ca.unraid.net` or
  `raw.githubusercontent.com`. To turn the feature off, add `app_search` to
  `UNRAID_RMCP_DISABLED_TOOLS`.

There is no CLI command for it, because each run would download the whole list again.

### System

| Action | What you get |
|---|---|
| `services` | Running system services and how long they have been up |
| `network` | The addresses your server can be reached at |
| `metrics` | CPU, memory and temperatures right now |
| `vars` | Unraid's system settings |
| `registration` | License type, state and end date |
| `flash` | Details of the USB flash drive |

### Logs and storage

| Action | What you get | You must give | You can add |
|---|---|---|---|
| `log_files` | The log files you can read, with size and date | nothing | nothing |
| `log_file` | The text of a log file | `path` | `lines`, `start_line` |
| `parity_history` | Results of past parity checks | nothing | nothing |
| `rclone` | Your rclone backup locations and drive names | nothing | nothing |

### UPS, remote access, plugins and the server itself

| Action | What you get |
|---|---|
| `ups` | UPS devices with charge, time left and load |
| `ups_config` | How Unraid watches the UPS |
| `remote_access` | How your server can be reached from the internet |
| `connect` | The state of remote access through Unraid Connect |
| `plugins` | Installed plugins and their versions |
| `servers_configured` | The Unraid servers this install manages, and which ones answer |
| `status` | This MCP server's version, process number, time running and counters |
| `help` | A list of the actions that are turned on |

## In a terminal

Every command accepts `--json` if you want the answer as data. These only read:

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
```

`runraid setup repair [--json]` creates the data folder and settings file if they are missing.

> **Commands that change something run at once.** `runraid vm-force-stop <id>` or
> `runraid docker-remove-container <id>`, for example, don't ask you to confirm. They also ignore
> the lists of actions you turned on or off, which are for AI apps only.

A few things work only in an AI app: `status`, `app_search`, `upgrade_check`, `metric_history`,
`config_changes` and everything that needs the [host helper](#host-helper). Others work only in a
terminal: `setup`, `doctor` and `runraid host add`, which pairs this server with
[another box](#helpers-on-other-boxes).

## Settings

Set these in the environment or in a file named `.env`. The file is `~/.unraid/.env` on a computer
and `/data/.env` in a container. If you set `UNRAID_HOME`, it is `<UNRAID_HOME>/.env` instead.

- A value in the environment wins over the same one in the file. An empty value doesn't count, so
  the file's value is used.
- If the file has a mistake in it, the server doesn't start. That way it can't skip a rule or a key
  without telling you.

### Your Unraid server

| Setting | Default | What it does |
|---|---|---|
| `UNRAID_API_URL` | not set | The full address of the Unraid API. Required. |
| `UNRAID_API_KEY` | not set | Your Unraid API key. Required. |
| `UNRAID_API_SKIP_TLS_VERIFY` | `false` | `true` accepts any certificate, such as one Unraid made itself. Someone on your network could then pretend to be your server. |
| `UNRAID_API_CA_BUNDLE` | not set | Path to a PEM file with the certificates to trust. Better than skipping the check. The server doesn't start if it can't read the file. |
| `UNRAID_API_TIMEOUT_SECS` | `30` | How many seconds to wait for an answer from Unraid. Raise it, and your AI app's own limit, for slow Docker updates. |
| `UNRAID_API_NAME` | not set | A name for this server. Required once you have more than one. |
| `UNRAID_SERVERS` | not set | Names of more servers, with commas between them. See [Several Unraid servers](#several-unraid-servers). |
| `UNRAID_SERVER_<NAME>_API_*` | not set | `URL`, `KEY`, `SKIP_TLS_VERIFY`, `CA_BUNDLE` and `TIMEOUT_SECS` for one of those servers |
| `UNRAID_DEFAULT_SERVER` | first server | The server to read from when none is named. Never used for changes. |

### The MCP server

| Setting | Default | What it does |
|---|---|---|
| `UNRAID_HOME` | `~/.unraid`, or `/data` in a container | The folder for `.env`, the sign-in database and its signing key |
| `UNRAID_RMCP_HOST` | `0.0.0.0` | The address it listens on. `0.0.0.0` is every network this computer is on, and `127.0.0.1` is this computer only. |
| `UNRAID_RMCP_PORT` | `40010` | The port it listens on |
| `UNRAID_RMCP_PROJECTION` | `legacy` | How your app sees the tools: `legacy`, `atomic` or `both`. See [What it can do](#what-it-can-do). |
| `UNRAID_RMCP_ENABLED_TOOLS` | not set | The only actions to allow, with commas between them. Empty allows all. |
| `UNRAID_RMCP_DISABLED_TOOLS` | not set | Actions to turn off, with commas between them. This list wins. |
| `UNRAID_RMCP_HISTORY` | `false` | `true` keeps readings and changes to settings for [history](#history) |

### Sign-in

[Who can use it](#who-can-use-it) explains when you need these.

| Setting | Default | What it does |
|---|---|---|
| `UNRAID_RMCP_TOKEN` | not set | The password apps send, called a bearer token. Make one with `openssl rand -hex 32`. |
| `UNRAID_RMCP_AUTH_MODE` | `bearer` | `bearer` uses that token. `oauth` lets people sign in with Google. |
| `UNRAID_RMCP_PUBLIC_URL` | not set | The address people reach this server at, for signing in with Google |
| `UNRAID_RMCP_GOOGLE_CLIENT_ID` | not set | Google OAuth client ID |
| `UNRAID_RMCP_GOOGLE_CLIENT_SECRET` | not set | Google OAuth client secret |
| `UNRAID_RMCP_AUTH_ADMIN_EMAIL` | not set | The Google account that may sign in as the admin |
| `UNRAID_RMCP_AUTH_ALLOWED_REDIRECT_URIS` | not set | HTTPS addresses that an app may send people back to after signing in, with commas between them. Addresses on your own computer are always allowed. |
| `UNRAID_RMCP_ALLOWED_HOSTS` | not set | Extra host names the server answers to |
| `UNRAID_RMCP_ALLOWED_ORIGINS` | not set | Extra web pages that may call it (CORS origins) |
| `UNRAID_RMCP_NO_AUTH` | `false` | `true` turns the sign-in off |
| `UNRAID_RMCP_DISABLE_HTTP_AUTH` | `false` | An older name for the same thing |
| `UNRAID_NOAUTH` | `false` | `true` allows the sign-in to be off while other computers can reach the server. Only for behind a gateway that checks who is calling. |

### The host helper

| Setting | Default | What it does |
|---|---|---|
| `UNRAID_RMCP_ALLOW_HOST_ACTIONS` | `false` | `true` lets this server give out `unraid:host`, the permission that [host helper](#host-helper) actions need |
| `UNRAID_HELPER_SOCKET` | not set | Where the host helper listens on this box. The Unraid plugin sets it. |
| `UNRAID_HELPER_SSH` | not set | Address and SSH host key of the first server's box, for [its host helper](#helpers-on-other-boxes). Named servers use `UNRAID_SERVER_<NAME>_HELPER_SSH`. |

### Turn actions off

`UNRAID_RMCP_ENABLED_TOOLS` and `UNRAID_RMCP_DISABLED_TOOLS` take action names, such as
`docker_logs` or `unraid.vm_reset`. `*`, `unraid` and `unraid.*` all mean every action.

- Your app only sees the actions that are left. If it remembers one you turned off, the call is
  refused.
- The same names work whichever way `UNRAID_RMCP_PROJECTION` shows the tools. An app is also told
  which tools only read and which are risky.
- You can also set them as `[mcp.tools]` in `config.toml`. If you set one here, it **replaces** that
  list. The two are never added together.
- An empty value counts as not set. A value with no names in it, such as `","`, stops the server
  from starting. So does a name it doesn't know, a wrong `UNRAID_RMCP_PROJECTION` or a setting in
  `config.toml` that doesn't exist.
- These lists are for AI apps. They don't limit `runraid` in a terminal.

## Several Unraid servers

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

## Who can use it

When an app starts the server itself (stdio), only that app can talk to it, and there is no sign-in.

Over HTTP, it depends on where the server listens:

| Setup | Settings | Who gets in |
|---|---|---|
| This computer only | `UNRAID_RMCP_HOST` is `127.0.0.1`, `::1` or `localhost` | Anyone on this computer, without a password |
| A token | Any other address, with `UNRAID_RMCP_TOKEN` | Apps that send `Authorization: Bearer <token>` |
| Google sign-in | `UNRAID_RMCP_AUTH_MODE=oauth` | People who sign in with an allowed Google account |
| Behind a gateway | `UNRAID_RMCP_NO_AUTH=true` and `UNRAID_NOAUTH=true` | Everyone who can reach the server. Only do this behind a reverse proxy or gateway that already checks who is calling. |

There are three permissions, called scopes:

- `unraid:read` is for actions that only read.
- `unraid:admin` is for actions that change something.
- `unraid:host` is for [host helper](#host-helper) actions. Neither of the others includes it.

The token is for you as the admin, so it has `unraid:admin`. It also gets `unraid:host` once
`UNRAID_RMCP_ALLOW_HOST_ACTIONS` is on, and only then can an app ask for it through Google sign-in.
An app that signs in with Google gets the permissions that were granted when it did.

Some hosted apps register themselves. Add the HTTPS address they send you back to after signing in to
`UNRAID_RMCP_AUTH_ALLOWED_REDIRECT_URIS`. Write the exact address, for example
`https://grok.com/connectors/oauth/callback`, and use a wildcard only when the app needs one.

## Host helper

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
  doesn't look at SSH, FTP, VM screens, or other folders and devices that apps were given.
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
| `task_status` | Progress and result of the last long job | none |
| `task_cancel` | Stop it. With `id`, only if it is still that job | `id` |

- The app is stopped while its data is packed, and is started again even if the backup fails.
- Only folders in the appdata share are included. The plan names what isn't, such as volumes.
- An app that was made with `--rm` is refused while it runs, because Docker deletes it on stopping.
- Backups are in `runraid-backups` in the share you choose. They can hold
  passwords. Other users can't open them, but an app that runs as root and was given that share
  can, and could also change them. The plan names such apps. Nothing here deletes backups.
- A check compares checksums, reads the whole archive and runs SQLite's own check on each
  database. It can't check PostgreSQL or MariaDB, or whether the app starts.
- A restore keeps the folders it replaces beside the new ones. A folder that is a ZFS dataset stays
  the same dataset, with its settings and snapshots, and only its contents are replaced. What was in
  it is kept inside it, in `.before-restore-` and the time, which later backups leave out. The app
  stays stopped while such a backup is unpacked, so that it can't interfere.
- If somebody starts the app while it is being packed or restored, the job ends with an error and
  changes nothing.
- A folder with another dataset or file system inside it can't be restored from here. The plan of a
  backup names those. Backups of the Appdata Backup plugin can be checked here but are restored on
  that plugin's page.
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
- Nothing is set aside while the mover runs, or while something on the server can't be read, such as
  Docker being off. `cleanup_find` says what.

### User scripts

`script_list`, `script_run` and `script_log` work with the User Scripts plugin. The owner allows
scripts one by one in **Settings > Unraid MCP**. After an edit, a script has to be allowed again.
Each run is confirmed, and a script's own rules, such as `noParity`, hold. Scripts run as root.
They can't be created, edited, scheduled or given arguments from here.

## How it keeps you safe

**Your keys**

- Unraid API keys come from your settings only. Apps choose an action and its values, never a key.
- Looking at or changing an Unraid API key never shows its secret. Creating one asks you to confirm
  and shows the new secret once.

**Asking you first**

- Before a risky action, such as removing a container or stopping the array, your app shows a form.
  It names the container, VM, disk or API key, and lists everything that will be sent, with secrets
  hidden.
- If you say no, close the form or your app can't show one, nothing is sent to Unraid.
- Over HTTP, your app has to support MCP `2026-07-28` or newer and its forms. The server answers
  `input_required`, and runs the action when the app calls again with your yes. A yes covers that
  exact call, works once and ends after 15 minutes. Older apps that support forms can ask over stdio.
- Your app shows the form and sends back the answer, so you can trust it only as much as you trust
  the app. It stops an AI that works through an app that asks you. It doesn't stop a program that
  has an `unraid:admin` or `unraid:host` token and answers its own form. Keep such tokens away from
  AI agents, or [turn actions off](#turn-actions-off).
- Other changes, such as restarting a container, need `unraid:admin` but don't ask.

**What it can reach**

- `log_file` reads through the Unraid API, not any file on this computer.
- If other computers can reach the server, give it a token, use Google sign-in or put it behind a
  gateway that checks who is calling.
- The host helper does a fixed set of things. No request can hold a command or a path, and names
  are checked against lists from Unraid, Docker and your settings.
- The helper limits what an AI agent can do, not what a stolen Unraid API key can. An admin key can
  install a plugin through the Unraid API, and plugins run as root.
- Unraid itself decides what an API key may do. This server doesn't add a wall around Unraid.

## Keep it running

For this computer only:

```bash
UNRAID_RMCP_HOST=127.0.0.1 runraid serve mcp
```

With Docker. Put in your own address, key and a token you made with `openssl rand -hex 32`:

```bash
docker run -d --name runraid --restart unless-stopped \
  -p 40010:40010 -v ~/.unraid:/data \
  -e UNRAID_API_URL="https://your-unraid-server/graphql" \
  -e UNRAID_API_KEY="your-api-key-here" \
  -e UNRAID_RMCP_TOKEN="your-token-here" \
  ghcr.io/dinglebear-ai/unraid-rmcp:latest
```

With Docker Compose, from a copy of this repo, in `unraid-rs/`. This builds the container itself:

```bash
cp .env.example .env
docker compose up -d
```

Before you start it that way, look at three things:

- **Addresses.** `docker-compose.prod.yml` opens the port on two example addresses, `198.51.100.1`
  and `192.0.2.6`. Change them to addresses your computer has.
- **Network.** It joins a Docker network that has to exist already. Put its name in `.env` as
  `DOCKER_NETWORK` (`unrust` if you don't), and create it with `docker network create unrust`.
- **Sign-in.** Set `UNRAID_RMCP_TOKEN` in `.env`, or use one of the other ways in
  [Who can use it](#who-can-use-it).

To stay on one release, write `ghcr.io/dinglebear-ai/unraid-rmcp:<version>` in place of `latest`.

The container used to be called `ghcr.io/dinglebear-ai/runraid`, and `docker-compose.prod.yml` still has that
name. New releases only go to `ghcr.io/dinglebear-ai/unraid-rmcp`, so put that name there to get them.

The server answers at these addresses:

| Address | Sign-in | What it is |
|---|---|---|
| `POST /mcp` | Yes, once it is on | Where AI apps connect |
| `GET /health` | No | Says whether the server is up and can reach Unraid |
| `GET /status` | Yes, once it is on | Version, time running and counters |

It has no web page and no REST API. Unraid has its own of both.

## When something goes wrong

Start with `runraid doctor`, which checks your settings.

| You see | Do this |
|---|---|
| `UNRAID_API_URL` or `UNRAID_API_KEY` is missing | Set it in the environment or in `~/.unraid/.env`. |
| A certificate (TLS) error | Point `UNRAID_API_CA_BUNDLE` at a PEM file with the certificate to trust, so it is still checked. Use `UNRAID_API_SKIP_TLS_VERIFY=true` only if you have no such file. |
| An action "timed out — outcome unknown" | Unraid took the request but didn't finish within `UNRAID_API_TIMEOUT_SECS`. Downloading a large image can take minutes. Look at the container before you try again, because trying again can start the update twice. |
| `/mcp` says you aren't authorized | Set `UNRAID_RMCP_TOKEN` and have your app send `Authorization: Bearer <token>`. |
| Your app hangs or shows JSON errors | Make sure it starts `runraid mcp`. Without `mcp`, it starts the HTTP server. |
| A long list is cut short | Ask for less with `limit`, `offset`, `name` or `state`. |
| `docker_logs` fails | Give it the `id` of a container, and `tail` for the number of lines if you like. |
| Disk reads and writes are always 0 | That is a known gap in Unraid's API. See [what the API leaves out](https://github.com/dinglebear-ai/unraid/blob/main/docs/API_LIMITATIONS.md). |

## Names

| What | Name |
|---|---|
| Repository | `unraid`, folder `unraid-rs/` |
| Rust crate | `unraid-rmcp` |
| Program | `runraid` |
| npm package | `@dinglebear/unraid`. Run it with `npx -y @dinglebear/unraid <runraid args>`. |
| Container | `ghcr.io/dinglebear-ai/unraid-rmcp` |
| Tools in your AI app | `unraid` (`legacy`), `unraid_<action>` (`atomic`) |
| Settings folder | `~/.unraid`, or `/data` in a container |
| Settings start with | `UNRAID_*`, `UNRAID_RMCP_*` |

The MCP server's own settings start with `UNRAID_RMCP_`, not `UNRAID_MCP_`, so that existing setups
keep working.

## Work on it

How a request travels:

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

Build and check it:

```bash
cargo fmt --check
cargo test
cargo clippy -- -D warnings
cargo build --release
npm --prefix packages/unraid-rmcp run check
```

Before a pull request, run these in `unraid-rs/`:

```bash
python3 ../.github/scripts/check_documentation.py
npm --prefix packages/unraid-rmcp run check
cargo check
cargo test
git diff --check
```

The npm `check` also packs and installs the package, so it needs Linux x64 or macOS arm64.
`npm --prefix packages/unraid-rmcp test` tests only the launcher and runs anywhere.

Trying it against a real server isn't part of these checks. Use a test server you picked for it, with
its own key:

```bash
UNRAID_API_URL=https://your-test-server.example/graphql \
UNRAID_API_KEY=... \
runraid server --json
```

And over HTTP:

```bash
UNRAID_RMCP_HOST=127.0.0.1 runraid serve mcp
curl -sf http://127.0.0.1:40010/health
```

### What a release has to match

- These must all have the released version: `Cargo.toml`, `Cargo.lock`, `version` and
  `binaryVersion` in `packages/unraid-rmcp/package.json`, `.release-please-manifest.json`, the
  agent plugin files and `server.json`.
- `.github/workflows/crates-publish.yml` will publish `lab-auth` to crates.io first and `unraid-rmcp`
  second. Neither is there yet, and it doesn't run by itself until `CRATES_IO_PUBLISHING_ENABLED=true` and the `crates-io`
  environment has `CARGO_REGISTRY_TOKEN`.
- GitHub Releases hold the `runraid` archives for Linux x86-64 and Apple silicon. The installer,
  the npm package and the Unraid plugin use them. `Cargo.toml` tells CRGX and cargo-binstall where they
  are, for when the crate is on crates.io.
- The npm package is published by itself only when
  `NPM_TRUSTED_PUBLISHING_ENABLED=true`.
- The container is `ghcr.io/dinglebear-ai/unraid-rmcp:<version>`.
- `agents/unraid-rs/.mcp.json` must start `runraid mcp` from the `PATH`.
- This README and `docs/INVENTORY.md`, the full list of actions, commands, settings, addresses and
  dependencies, are written by hand. The README in the npm package is a copy of this one.

## Other servers like this

- [runifi](https://github.com/dinglebear-ai/runifi): UniFi network gear
- [rtailscale](https://github.com/dinglebear-ai/rtailscale): Tailscale devices, users and networks
- [rapprise](https://github.com/dinglebear-ai/rapprise): notifications to many services through Apprise
- [rgotify](https://github.com/dinglebear-ai/rgotify): Gotify push notifications, apps and clients
- [rarcane](https://github.com/dinglebear-ai/rarcane): Docker containers through Arcane
- [yarr](https://github.com/dinglebear-ai/yarr): Sonarr, Radarr, Prowlarr, Plex and other media apps
- [rytdl](https://github.com/jmagar/rytdl): downloads media and its details
- [synapse](https://github.com/dinglebear-ai/synapse): files, commands and Docker on your servers
- [cortex](https://github.com/dinglebear-ai/cortex): collects syslog and other logs at home
- [axon](https://github.com/dinglebear-ai/axon): reads websites and searches them by meaning
- [labby](https://github.com/dinglebear-ai/labby): one place for all your MCP servers
- [lumen](https://github.com/jmagar/lumen): searches code on your computer by meaning
- [soma](https://github.com/jmagar/soma): the base that servers like these are built on

## More docs

- `docs/QUICKSTART.md` builds the server from source and makes a first call.
- `docs/INVENTORY.md` lists every action, command, setting, address and dependency.
- `docs/stack/ARCH.md` explains how the code is laid out.
- `CLAUDE.md` is the guide for people and agents who change the code.
- `agents/unraid-rs/skills/unraid/SKILL.md`, at the top of the repo, teaches AI agents to use it.
- `src/` has the last word on queries, defaults, sign-in and commands.

## License

MIT. See [LICENSE](LICENSE).
