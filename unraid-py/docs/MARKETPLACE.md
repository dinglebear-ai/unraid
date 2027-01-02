# Claude Code Marketplace Setup

This page explains the files that let people install this server as a plugin in Claude Code, and how to
check them.

> **Where things are:** `src/unraid_mcp/` and the `scripts/` named here are inside `unraid-py/`. Only
> `agents/`, `plugins/`, and the marketplace files are at the top of the repo.

## The files

### 1. Marketplace Manifest (`.claude-plugin/marketplace.json`)
The list of plugins that this repo offers.

**It has:**
- The marketplace's name, description, and owner
- The 2 plugins: `unraid-mcp` (this Python server) and `runraid` (the Rust one)
- A category and keywords for each, so people can find them

### 2. Plugin Manifest (`agents/unraid-py/.claude-plugin/plugin.json`)
Describes the `unraid-mcp` plugin.

**It has:**
- The plugin's name (`unraid-mcp`), its version (release-please changes that), and its author
- Links to the repo and homepage
- `mcpServers`, which points to `agents/unraid-py/.mcp.json`. That file runs the published server with `uvx unraid-mcp`, over stdio
- `userConfig`, the form people fill in: the Unraid address, the API key, and 2 certificate fields

## MCP Tools Exposed

The plugin gives the AI app **one MCP tool**:

| Tool | Purpose |
|------|---------|
| `unraid` | The only tool. You name an `action` (the area) and a `subaction` (what to do): 19 actions, 179 subactions. Its `help` action gives the full reference, and `subscriptions` helps when live readings don't work. |

### How it is called

Everything goes through the `unraid` tool:

```
unraid(action="docker", subaction="list")
unraid(action="system", subaction="overview")
unraid(action="array", subaction="parity_status")
unraid(action="vm", subaction="list")
unraid(action="live", subaction="cpu")
```

### Actions

| `action` | Some of its subactions |
|--------|--------------------|
| `system` | overview, array, network, metrics, services, ups_devices |
| `health` | check, test_connection, diagnose, setup |
| `array` | parity_status, parity_start, start_array, add_disk |
| `disk` | shares, disks, disk_details, logs |
| `docker` | list, details, start, stop, restart |
| `vm` | list, details, start, stop, pause, resume |
| `notification` | overview, list, create, archive, archive_all |
| `key` | list, get, create, update, delete |
| `plugin` | list, install, add, remove |
| `rclone` | list_remotes, config_form, create_remote |
| `setting` | update, configure_ups |
| `connect` | status, cloud, remote_access |
| `onboarding` | internal_boot_context, complete, reset |
| `customization` | public_theme, set_theme, sso_enabled |
| `oidc` | providers, configuration, validate_session |
| `user` | me |
| `live` | cpu, memory, array_state, log_tail, notification_feed |
| `subscriptions` | diagnose, test_query |
| `help` | (none) |

Subactions that can lose data or stop things, such as `stop_array`, `force_stop`, and `delete`, only
run with a yes: you tick a box in the app, or the call has `confirm=True`. See
[DESTRUCTIVE_ACTIONS.md](DESTRUCTIVE_ACTIONS.md).

## Ways to install it

### From GitHub (best for most people)

Run these in Claude Code:

```bash
# Add the marketplace
/plugin marketplace add dinglebear-ai/unraid

# Install the plugin
/plugin install unraid-mcp@unraid-mcp
```

### From your own copy (for development)

To try a change before you publish it:

```bash
# Use your own path. This prints it: git rev-parse --show-toplevel
/plugin marketplace add /absolute/path/to/unraid

# Install the plugin
/plugin install unraid-mcp@unraid-mcp
```

### From a branch or commit

Add the branch or commit after a `#`:

```bash
# From specific branch
/plugin marketplace add dinglebear-ai/unraid#main

# From specific commit
/plugin marketplace add dinglebear-ai/unraid#abc123
```

## Check the files

Before you publish, run this in `unraid-py/`:

```bash
bash scripts/validate-marketplace.sh   # or: just validate-marketplace
```

It checks that:
- The marketplace and plugin files are there and are valid JSON
- The skill has its files (`SKILL.md`, `README.md`, `scripts/`, `examples/`, `references/`)
- The marketplace lists the plugin, and its folder exists
- `pyproject.toml` and `.claude-plugin/plugin.json` have the same version

It ends with 0 when all is well and 1 when a check fails.

## Where the files are

```text
unraid/
├── .claude-plugin/
│   └── marketplace.json     # The list for Claude Code
├── .agents/plugins/
│   └── marketplace.json     # The list for Codex
├── agents/unraid-py/
│   ├── .claude-plugin/
│   │   ├── plugin.json      # The plugin for Claude Code
│   │   └── README.md
│   ├── .codex-plugin/
│   │   └── plugin.json      # The plugin for Codex
│   ├── .mcp.json            # How to start the server
│   └── skills/unraid/       # The skill that teaches an AI app the tool
└── unraid-py/
    ├── src/unraid_mcp/      # The server itself
    │   ├── main.py          # Where it starts
    │   ├── server.py        # Sets up FastMCP
    │   ├── tools/unraid.py  # The `unraid` tool
    │   ├── config/          # Settings
    │   ├── core/            # Talks to Unraid's API, errors, shared types
    │   └── subscriptions/   # Live readings over a WebSocket
    └── scripts/
        ├── validate-marketplace.sh           # Checks the marketplace and plugin files
        ├── check-version-sync.sh             # Checks that all files have the same version
        ├── block-env-commits.sh              # Stops you from committing a .env file
        └── generate_unraid_api_reference.py  # Writes the GraphQL API reference
```

## Category and keywords

- Category: `infrastructure`
- Keywords of `unraid-mcp`: `unraid`, `homelab`, `mcp`, `graphql`, `docker`, `nas`, `monitoring`

## Before you publish

1. **Leave the versions alone.** release-please keeps `pyproject.toml`, the plugin files,
   `gemini-extension.json`, `server.json`, and `CHANGELOG.md` at the same version.

2. **Try it in Claude Code** from your own copy, as described under "From your own copy".

3. **Open a pull request** with your change, and give the commit a Conventional Commit title:
   ```bash
   git add .claude-plugin/ .agents/plugins/ agents/unraid-py/ unraid-py/gemini-extension.json
   git commit -m "docs: update marketplace documentation"
   ```

4. **Merge release-please's pull request** when you want a release. Publishing to PyPI, GHCR, and
   the MCP Registry then starts on its own. See [mcp/PUBLISH.md](mcp/PUBLISH.md).

## What people can do after installing

1. **Ask about their server**
   ```
   unraid(action="system", subaction="overview")
   unraid(action="docker", subaction="list")
   unraid(action="health", subaction="check")
   ```

2. **Check that the address and key are set**

   ```text
   unraid(action="health", subaction="setup")
   ```

   It says whether they are set, and how to set them if not. In the plugin's form, they are the
   *Unraid GraphQL API URL* and *Unraid API Key* fields. Claude Code gives them to the server when it
   starts it, and nothing is written to `~/.unraid-mcp/.env`.

3. **Watch live readings**
   ```
   unraid(action="live", subaction="cpu")
   unraid(action="live", subaction="log_tail", path="/var/log/syslog")
   ```

## Updates

Once a release is out, people who have the plugin can update it in Claude Code:

```bash
/plugin update unraid-mcp@unraid-mcp
```

## Help

- **Repository:** https://github.com/dinglebear-ai/unraid
- **Issues:** https://github.com/dinglebear-ai/unraid/issues
- **Actions that can lose data:** [DESTRUCTIVE_ACTIONS.md](DESTRUCTIVE_ACTIONS.md)
