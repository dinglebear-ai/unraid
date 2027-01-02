# Project Memory: unraid-mcp

## Overview

This project keeps what was learned in `bd` (beads), not in MEMORY.md files. Run `bd prime` to read it.

## What to know

### Architecture

- FastMCP server with one `unraid` tool (19 actions, 179 subactions)
- 4 layers around every tool call: logging, error handling, rate limit, response limit
- 4 layers around every HTTP request: health, readiness, how to sign in, token check
- Live readings come over WebSockets, 14 kinds as resources
- The address and key come from the plugin's form or `.env`, and risky actions ask for a yes first

### Traps

- Mutations MUST return before the lookup in the query dict (otherwise a `KeyError`)
- In tests, patch the request function in the core module, not in the tool modules
- There is no response cache (`ResponseCachingMiddleware` was removed), because the one tool both reads and changes things
- Bearer tokens are removed from `os.environ` after startup
- `arraySubscription` has a known problem in Unraid's API (it can say "connecting" forever)

### Version files

release-please keeps these at the same version: `pyproject.toml`, `.claude-plugin/plugin.json`, `.codex-plugin/plugin.json`, `gemini-extension.json`, `server.json`.

### Where the address and key are

In `~/.unraid-mcp/.env` (mode 600, in a folder with mode 700). `UNRAID_CREDENTIALS_DIR` changes the folder.

## See Also

- [Component instructions](../../AGENTS.md): everything for developers
- [RULES.md](RULES.md): how to write the code
