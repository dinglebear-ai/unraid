# The Skill: unraid-mcp

## Overview

The plugin has one skill. A skill is a page that teaches an AI app how to do something, here how to use the `unraid` tool.

## Skill: `unraid`

**Where**: `agents/unraid-py/skills/unraid/SKILL.md`

### Name and description

```yaml
---
name: unraid
description: "This skill should be used when the user mentions Unraid, asks to check server health, ..."
---
```

The description lists the kinds of questions the skill is for. The app uses it to decide when to open the skill.

### Sections

1. **Mode Detection**: use the MCP tool when it is there, or plain HTTP when it isn't
2. **Setup**: setting the address and key, and checking them
3. **Calling Convention**: `unraid(action="<domain>", subaction="<operation>")`
4. **All Domains and Subactions**: a table for each action, with what it does and what it needs
5. **Destructive Actions**: the risky ones, and what can go wrong
6. **Common Workflows**: steps for setup, monitoring, containers, logs, and virtual machines
7. **Notes**: limits, allowed log paths, and known problems in Unraid's API
8. **HTTP Fallback Mode**: how to ask Unraid directly with `curl`

### Without the MCP tool

When the app has no `unraid` tool, the skill asks Unraid's API directly. `load-env.sh`, beside the skill, reads
the address and key from `~/.unraid-mcp/.env`, so that file must exist:

```bash
curl -s "$UNRAID_API_URL" \
  -H "x-api-key: $UNRAID_API_KEY" \
  -H "Content-Type: application/json" \
  -d '{"query":"{ info { os { hostname uptime } } }"}'
```

The values from the plugin's form don't reach commands that the app runs, only the MCP server.

## See Also

- [PLUGINS.md](PLUGINS.md): the plugin's files
- [../mcp/TOOLS.md](../mcp/TOOLS.md): the tool that the skill describes
- [../mcp/ELICITATION.md](../mcp/ELICITATION.md): the question before risky actions
