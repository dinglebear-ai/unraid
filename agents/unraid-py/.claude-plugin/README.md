# Unraid MCP for Claude Code

Ask Claude about your Unraid server, and let it help you run it: disks, containers, virtual machines,
logs, notifications, backups and more.

This plugin adds one tool, `unraid`, and a skill that teaches Claude how to use it. The tool comes from
the [Python MCP server](../../../unraid-py/README.md) in this repo, which the plugin downloads and starts
for you.

## Install it

You need [`uv`](https://docs.astral.sh/uv/) on your computer. Then, in Claude Code:

```bash
/plugin marketplace add dinglebear-ai/unraid
/plugin install unraid-mcp@unraid-mcp
```

Claude Code asks for two things:

- **Unraid GraphQL API URL**, such as `https://tower.local/graphql`
- **Unraid API Key**, which you create in the Unraid web page under **Settings > Management Access >
  API Keys**

The plugin passes both to the server. There is nothing else to set up.

To check that it works, ask Claude "How is my Unraid server doing?", or have it run:

```python
unraid(action="health", subaction="setup")
```

If you also want to use the server outside Claude Code, save your address and key to
`~/.unraid-mcp/.env`:

```bash
UNRAID_API_URL=https://tower.local/graphql
UNRAID_API_KEY=your-api-key
```

That file is also the place for the certificate settings, if your server made its own certificate. See
[Certificate errors](../../../unraid-py/README.md#certificate-errors).

## What it can do

Every request names an `action`, which is a topic, and a `subaction`, which is what to do:

```python
unraid(action="docker", subaction="restart", container_id="plex")
```

| Topic | What it covers |
|---|---|
| `system` | The server itself: version, CPU, memory, network, license, flash drive, UPS and time |
| `health` | Whether everything is fine, and what is wrong if it isn't |
| `array` | The array and its disks, and parity checks |
| `disk` | Shares, physical disks, log files and flash backups |
| `docker` | Containers, their logs and updates, folders and networks |
| `vm` | Virtual machines |
| `notification` | Unraid's notifications |
| `key` | Unraid API keys and what they may do |
| `plugin` | Unraid plugins |
| `rclone` | Backup locations in the cloud |
| `setting` | System settings, UPS, SSH, time and the server's name |
| `connect` | Unraid Connect and remote access |
| `customization` | Theme and language |
| `oidc` | Sign-in through other services |
| `onboarding` | The first setup of a new server |
| `user` | Who the API key belongs to |
| `live` | Live readings, such as CPU, memory, temperatures and logs |
| `subscriptions` | What is wrong when live readings don't come in |
| `help` | The full list |

[The tool guide](../../../unraid-py/docs/mcp/TOOLS.md) explains every subaction. `unraid(action="help")`
shows the same list for the version you have.

- Name a container by its name, its ID or the start of either. To change a container, give its exact name or full ID.
- The first live reading can answer `{"status": "connecting"}`. Ask again a moment later.
- Secrets such as API keys and activation codes are left out of what it reads about the server.

## It asks before risky things

Deleting, removing, force-stopping and the like need `confirm=True`. Without it, nothing is sent to your
server. Claude Code asks you first if it can show a question. `unraid(action="help")` marks these with `*`, and
the [list of risky actions](../../../unraid-py/docs/DESTRUCTIVE_ACTIONS.md) says what each can do.

## Help

- Problems and questions: https://github.com/dinglebear-ai/unraid/issues
- Source: https://github.com/dinglebear-ai/unraid
- The skill: `skills/unraid/SKILL.md`, with more in `skills/unraid/references/`
