# Hooks: unraid-mcp

## Status: no hooks

**The `unraid-mcp` plugin has no Claude Code hooks.** A hook is a command that Claude Code runs by
itself at certain moments. They were removed on
2026-07-27, together with the `agents/unraid-py/hooks/` folder. Neither
`agents/unraid-py/.claude-plugin/plugin.json` nor `.codex-plugin/plugin.json`
has a `"hooks"` key, and there is no `hooks/hooks.json`.

Do not add them again.

## What was here

2 hooks, `SessionStart` and `ConfigChange` (matcher `user_settings`), ran
`${CLAUDE_PLUGIN_ROOT}/scripts/plugin-setup.sh`. That ran
`uvx unraid-mcp setup plugin-hook`, which copied the address and key from the plugin's form
into `~/.unraid-mcp/.env`. They always ended with `0`, so they could never
stop a session.

## Why they aren't needed

The plugin's `.mcp.json` gives the address and key straight to the server when Claude Code starts it:

```json
"env": {
  "UNRAID_MCP_TRANSPORT": "stdio",
  "UNRAID_API_URL": "${user_config.unraid_api_url}",
  "UNRAID_API_KEY": "${user_config.unraid_api_key}"
}
```

So the hooks only made a second copy of something the server already had.

When you run the server **without** Claude Code, it still reads `~/.unraid-mcp/.env`. Write that file
yourself, as described in [../SETUP.md](../SETUP.md). To see whether your address and key are set, ask your
app for `unraid(action="health", subaction="setup")`. It only tells you. It asks no questions and writes no file.

`scripts/plugin-setup.sh` is still there, but nothing runs it. It only saves values that it gets as
`CLAUDE_PLUGIN_OPTION_*` variables, and Claude Code only gives those to hooks.

> **The Rust plugin** (`agents/unraid-rs`) works the same way: its `.mcp.json` gives the values of the form
> to the server.

## See Also

- [../GUARDRAILS.md](../GUARDRAILS.md): how the code guards risky actions and keys
- [CONFIG.md](CONFIG.md): the fields of the plugin's form
- [PLUGINS.md](PLUGINS.md): the plugin's files
