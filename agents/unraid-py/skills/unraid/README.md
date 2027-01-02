# The Unraid skill

Teaches an AI agent to look after an Unraid server with the `unraid` tool. When the tool isn't there, it
falls back on small scripts that use `curl`.

An agent picks it up by itself when you ask about your Unraid server: whether it is healthy, the array and
parity, disk temperatures, containers, VMs, logs, notifications, the UPS, CPU and memory, API keys or rclone.

## Install it

It comes with the Unraid MCP plugin for Claude Code:

```bash
/plugin marketplace add dinglebear-ai/unraid
/plugin install unraid-mcp@unraid-mcp
```

You need an Unraid server with its API turned on, and an API key from **Settings > Management Access > API
Keys**. The fallback scripts also need `curl` and `jq`.

## Your address and key

Claude Code asks for them when you install the plugin and passes them to the `unraid` tool.

The fallback scripts can't see those, so they read `~/.unraid-mcp/.env`. Make that file yourself:

```bash
UNRAID_API_URL=https://your-unraid-server/graphql
UNRAID_API_KEY=your-api-key
```

The server reads them once, when it starts. Restart it after you change them. To see whether they are set:

```python
unraid(action="health", subaction="setup")
```

## Try it

With the tool:

```python
unraid(action="system", subaction="overview")
unraid(action="health", subaction="check")
unraid(action="docker", subaction="list")
```

With the scripts:

```bash
"$CLAUDE_PLUGIN_ROOT/skills/unraid/scripts/unraid-query.sh" -q "{ online }"
"$CLAUDE_PLUGIN_ROOT/skills/unraid/examples/disk-health.sh"
```

## Good to know

- Array and disk sizes are in **kilobytes**, memory is in **bytes** and temperatures are in **Celsius**.
- Container logs come from `unraid(action="docker", subaction="logs", container_id=...)`.
- Risky subactions need `confirm=True`. `SKILL.md` lists them.
- Unraid's API takes at most 100 requests in 10 seconds.

## What's in this folder

```text
skills/unraid/
├── SKILL.md                       # What the agent reads first: topics, subactions, examples
├── README.md                      # This file
├── load-env.sh                    # Reads ~/.unraid-mcp/.env for the scripts
├── scripts/
│   ├── unraid-query.sh            # Sends one GraphQL query
│   └── dashboard.sh               # An overview of one server or several
├── examples/
│   ├── disk-health.sh             # Disk temperatures and health
│   └── read-logs.sh               # Reads a log file
└── references/
    ├── quick-reference.md         # Common tasks
    ├── troubleshooting.md         # Errors and what to do
    ├── api-reference.md           # The GraphQL API
    ├── endpoints.md               # List of GraphQL queries
    ├── introspection-schema.md    # Notes on the schema
    └── schema.graphql             # The GraphQL schema itself
```
