# Unraid MCP (Python)

<!-- mcp-name: ai.dinglebear/unraid-mcp -->

[![PyPI](https://img.shields.io/pypi/v/unraid-mcp)](https://pypi.org/project/unraid-mcp/) [![ghcr.io](https://img.shields.io/badge/ghcr.io-dinglebear--ai%2Funraid--mcp-blue?logo=docker)](https://github.com/dinglebear-ai/unraid/pkgs/container/unraid-mcp)

Ask an AI app about your Unraid server, and let it help you run it. Check disks and parity, restart a
container, read a log, start a VM or clear old notifications by asking in plain words.

The server gives your app one tool, called `unraid`. It talks to Unraid's own API with a key you create,
and it asks before it does anything risky. Your app connects to it over MCP (Model Context Protocol), the
way AI apps connect to outside tools.

## What you need

- An Unraid server with its API turned on, and an API key. See [Get your API key](#get-your-api-key).
- [`uv`](https://docs.astral.sh/uv/), which downloads and starts the server for you. It needs Python 3.12 or
  newer, and `uv` gets that too if you don't have it.

## Get your API key

1. Open your Unraid web page.
2. Go to **Settings > Management Access > API Keys**.
3. Create a key, or copy one you already have.

You also need your server's API address. It is the address of your Unraid web page with `/graphql` at the
end, such as `https://tower.local/graphql`. Without `/graphql` the server can't reach the API.

Give the key only the permissions you want your app to have. A key that can only read can't change anything.

## Connect your AI app

### Claude Code

```text
/plugin marketplace add dinglebear-ai/unraid
/plugin install unraid-mcp@unraid-mcp
```

Claude Code asks for your **Unraid GraphQL API URL** and **Unraid API Key**. Nothing else needs setting up.

### Codex

```bash
codex plugin marketplace add dinglebear-ai/unraid
```

Then turn on `unraid-mcp@unraid-mcp` in Codex under `/plugins`.

Codex doesn't ask for your address and key. Put them in [`~/.unraid-mcp/.env`](#keep-your-settings-in-a-file),
or set them in the terminal you start Codex from:

```bash
export UNRAID_API_URL="https://tower.local/graphql"
export UNRAID_API_KEY="your-api-key"
```

### Gemini CLI

```bash
gemini mcp add -s user \
  -e UNRAID_MCP_TRANSPORT=stdio \
  -e UNRAID_API_URL=https://tower.local/graphql \
  -e UNRAID_API_KEY=your-api-key \
  unraid uvx unraid-mcp
```

### Claude Desktop and other apps

Any app that can start an MCP server itself can use this:

```json
{
  "mcpServers": {
    "unraid": {
      "command": "uvx",
      "args": ["unraid-mcp"],
      "env": {
        "UNRAID_MCP_TRANSPORT": "stdio",
        "UNRAID_API_URL": "https://tower.local/graphql",
        "UNRAID_API_KEY": "your-api-key"
      }
    }
  }
}
```

Keep the `UNRAID_MCP_TRANSPORT` line. Without it, the server waits for network connections and the app can't
talk to it.

To connect an app to a server that runs somewhere else, such as in Docker, see
[Connect your app](docs/mcp/CONNECT.md).

## Check that it works

Ask your app "How is my Unraid server doing?", or have it run:

```python
unraid(action="health", subaction="test_connection")
```

If your address or key is missing, this says what to do:

```python
unraid(action="health", subaction="setup")
```

## What it can do

Every request names an `action`, which is a topic, and a `subaction`, which is what to do. There are
19 actions with 179 subactions between them.

| Topic | Subactions | What it covers |
|---|---|---|
| `system` | 25 | The server itself: version, CPU, memory, network, license, flash drive, UPS and time |
| `health` | 4 | Whether everything is fine, and what is wrong if it isn't |
| `array` | 14 | The array and its disks, and parity checks |
| `disk` | 6 | Shares, physical disks, log files and flash backups |
| `docker` | 27 | Containers, their logs and updates, folders and networks |
| `vm` | 9 | Virtual machines |
| `notification` | 13 | Unraid's notifications |
| `key` | 13 | Unraid API keys and what they may do |
| `plugin` | 8 | Unraid plugins |
| `rclone` | 4 | Backup locations in the cloud |
| `setting` | 6 | System settings, UPS, SSH, time and the server's name |
| `connect` | 8 | Unraid Connect and remote access |
| `customization` | 6 | Theme and language |
| `oidc` | 5 | Sign-in through other services |
| `onboarding` | 11 | The first setup of a new server |
| `user` | 1 | Who the API key belongs to |
| `live` | 17 | Live readings, such as CPU, memory, temperatures and logs |
| `subscriptions` | 2 | What is wrong when live readings don't come in |
| `help` | none | The full list, as text |

[The tool guide](docs/mcp/TOOLS.md) explains every subaction and what it needs. `unraid(action="help")`
lists them for the version you have.

### Examples

```python
# How is the server doing?
unraid(action="system", subaction="overview")
unraid(action="health", subaction="check")

# Containers
unraid(action="docker", subaction="list")
unraid(action="docker", subaction="restart", container_id="plex")
unraid(action="docker", subaction="logs", container_id="plex", tail_lines=200)

# Virtual machines
unraid(action="vm", subaction="start", vm_id="windows11")

# A parity check that reports errors without fixing them
unraid(action="array", subaction="parity_start", correct=False)
unraid(action="array", subaction="parity_status")

# Live readings, and five seconds of the system log
unraid(action="live", subaction="cpu")
unraid(action="live", subaction="log_tail", path="/var/log/syslog", collect_for=5.0)

# Unread alerts
unraid(action="notification", subaction="list", list_type="UNREAD", importance="ALERT")
```

## It asks before risky things

26 subactions can delete something, stop something or cut off access, such as stopping the array or removing
a container. They need `confirm=True`.

Without it, the server sends nothing to Unraid. It first asks you through your app. If your app can't show the
question, the request stops with an error and nothing happens.

`confirm=True` skips that question, and your AI app can add it on its own. If you want to be asked every time,
have your app ask before it uses this tool.

Other changes, such as restarting a container or updating all containers, run right away. The
[list of risky actions](docs/DESTRUCTIVE_ACTIONS.md) says what each one can do.

> **Installing a plugin is the riskiest of all.** `plugin/install` and `plugin/install_language` make your
> Unraid server download a file from the web and run it with full control of the server. Only use addresses you
> trust.

## Keep your settings in a file

The plugin and the examples above pass your address and key along, so you may not need a file. If you start the
server yourself, or use Codex, make `~/.unraid-mcp/.env`. If you already have this file, leave it in place and
change the values in it, because it can also hold your token and the keys for Google sign-in. This makes the file only
if there is none:

```bash
mkdir -p ~/.unraid-mcp
chmod 700 ~/.unraid-mcp
[ -e ~/.unraid-mcp/.env ] || cat > ~/.unraid-mcp/.env <<'ENV'
UNRAID_API_URL=https://tower.local/graphql
UNRAID_API_KEY=your-api-key
ENV
chmod 600 ~/.unraid-mcp/.env
```

A value you set in your terminal or app wins over the same one in the file. The server reads the file once,
when it starts, so restart it after a change.

These are the settings most people need:

| Setting | If you leave it out | What it does |
|---|---|---|
| `UNRAID_API_URL` | You must set it | Your Unraid API address, such as `https://tower.local/graphql` |
| `UNRAID_API_KEY` | You must set it | Your Unraid API key |
| `UNRAID_VERIFY_SSL` | `true` | Whether to check Unraid's certificate. Can also be the path to a certificate file. See [Certificate errors](#certificate-errors) |
| `UNRAID_MCP_TRANSPORT` | `streamable-http` | How apps reach the server. `stdio` when the app starts it, `streamable-http` over the network. `sse` is an older way that goes away in v3.0.0 |
| `UNRAID_MCP_HOST` | `127.0.0.1`, or `0.0.0.0` in the container | Who can reach it over the network. `127.0.0.1` means only this computer |
| `UNRAID_MCP_PORT` | `6970` | The port it uses |
| `UNRAID_MCP_BEARER_TOKEN` | The server makes one | The password apps must send over the network |
| `UNRAID_AUTO_START_SUBSCRIPTIONS` | `true` | Whether to keep live readings coming in. They start on first access, so the first answer can be `connecting` |
| `UNRAID_MCP_ENABLE_RAW_SUBSCRIPTION_PROBE` | `false` | For finding problems only. Shows Unraid's unfiltered answer in `subscriptions/test_query`, which can hold private data. Never turn it on for a server you share |

[All settings](docs/mcp/ENV.md) lists the rest, and [Configuration](docs/CONFIG.md) explains where the server
looks for them and its built-in limits.

## Certificate errors

If Unraid uses a certificate it made itself, the server doesn't trust it and refuses to connect.

The safe fix is to tell it which certificate to trust. Save the certificate as a `.pem` file and add its full
path to `~/.unraid-mcp/.env`:

```bash
UNRAID_VERIFY_SSL=/home/you/.unraid-mcp/unraid.pem
```

You can also turn the check off:

```bash
UNRAID_VERIFY_SSL=false
UNRAID_ALLOW_INSECURE_TLS=true
```

> **Only do this on a network you fully trust.** With the check off, someone on your network could pretend to be
> your Unraid server and read your API key. That is why it takes two settings: with only the first one, the
> server refuses to start.

The Claude Code plugin's form has a field for each of these two settings. What you fill in there wins over the
file. If you leave them alone, the file counts.

Version 2.11.0 and older read the path in lowercase and ignored the two fields.

## Run it on your network

Start it once and let several apps or computers use it:

```bash
uvx unraid-mcp
```

It listens at `http://127.0.0.1:6970/mcp`. The first time, it makes a password (a bearer token), saves it in
`~/.unraid-mcp/.env` and tells you so. Every app must send it with each request:

```text
Authorization: Bearer your-token
```

To make your own, run `openssl rand -hex 32` and save the result as `UNRAID_MCP_BEARER_TOKEN`.

Don't mix up the two secrets:

- `UNRAID_API_KEY` lets this server into Unraid. You create it in Unraid.
- `UNRAID_MCP_BEARER_TOKEN` lets your apps into this server.

Set `UNRAID_MCP_HOST=0.0.0.0` to let other computers reach it. Use HTTPS in front of it if you go beyond your
home network, because plain `http://` sends the password unprotected.

You have two other choices for who gets in:

- **Sign in with Google.** You need this for claude.ai. See
  [Google sign-in](docs/AUTHENTICATION.md#google-oauth-optional).
- **Let a reverse proxy check people.** Set `UNRAID_MCP_DISABLE_HTTP_AUTH=true`. If other computers can reach
  the server directly, it only starts when you also set `UNRAID_MCP_TRUST_PROXY=true`, which says your proxy
  checks everyone. See [Behind a reverse proxy](docs/mcp/DEPLOY.md#behind-a-reverse-proxy).

> **Never leave the server open without one of these.** Anyone who can reach it could stop your array or delete
> containers.

## Run it in Docker

See [Run it in Docker](docs/mcp/DEPLOY.md#docker-compose).

## When something goes wrong

| What you see | What to do |
|---|---|
| The address or key is missing | Run `unraid(action="health", subaction="setup")`. It names the file it reads |
| `Unraid API returned HTTP 405`, or another HTTP error right away | Check that `UNRAID_API_URL` ends in `/graphql` |
| A certificate error | See [Certificate errors](#certificate-errors) |
| `401` from this server | The app sends no token, or the wrong one. It must start with `Bearer ` and a space |
| Your app starts the server, but sees no tools | Set `UNRAID_MCP_TRANSPORT=stdio` |
| A live reading says `connecting` | Ask again a moment later. If it stays that way, run `unraid(action="subscriptions", subaction="diagnose")` |
| `response_truncated` | The answer was too long. Ask for less, for example with `limit` |
| A risky action stops with `was not confirmed`, and you saw no question | Your app can't show the question. Nothing was changed. Run it again with `confirm=True` if you are sure. Version 2.11.0 and older said `Elicitation not supported` or `Method not found` |

[Setup](docs/SETUP.md) has more.

## Work on it

Everything here lives in the `unraid-py/` folder of the repo:

```bash
git clone https://github.com/dinglebear-ai/unraid.git
cd unraid/unraid-py
uv sync --locked --group dev
uv run unraid-mcp-server
```

`uv run unraid-mcp` and `uv run python -m unraid_mcp` do the same. Tests run on Python 3.12 and 3.13. Use
`--locked`, so you get the exact versions that were tested together.

| Command | What it does |
|---|---|
| `just dev` | Starts the server |
| `just test` | Runs the tests |
| `just lint` | Checks the code style |
| `just fmt` | Formats the code |
| `just typecheck` | Checks types |
| `just test-live` | Runs the tests that need a real Unraid server |
| `just up` | Starts it with Docker Compose |
| `just down` | Stops it |
| `just logs` | Follows the container's logs |
| `just health` | Asks the running server whether it is up |
| `just gen-token` | Makes a token for `UNRAID_MCP_BEARER_TOKEN` |
| `just check-contract` | Checks that versions match, that no secrets file is committed and that the plugin is complete |
| `just setup` | Copies `.env.example` to `.env` if there is none |
| `just clean` | Removes build files and caches |

Before you open a pull request, run:

```bash
just lint
just typecheck
just test
```

The tests in `tests/safety/` check that every risky action stops without `confirm=True`, and that nothing
reaches Unraid when it does.

| Folder | What is in it |
|---|---|
| `src/unraid_mcp/` | The server |
| `docs/` | The guides. Start at [docs/README.md](docs/README.md) |
| `scripts/` | Checks and helpers for working on the repo |
| `tests/` | The tests |
| [`../agents/unraid-py/`](../agents/unraid-py/.claude-plugin/README.md) | The Claude Code and Codex plugin |
| `../.claude-plugin/`, `../.agents/plugins/` | The lists that Claude Code and Codex install it from |

Live readings use a WebSocket connection to Unraid. Its address comes from `UNRAID_API_URL`, with `http`
changed to `ws` and `https` to `wss`. [Schema](docs/mcp/SCHEMA.md) covers the parts of Unraid's API it uses.

## License

MIT
