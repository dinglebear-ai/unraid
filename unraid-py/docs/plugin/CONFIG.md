# Plugin settings

What each app's plugin or extension asks for, and how it reaches the server.

## Claude Code

`agents/unraid-py/.claude-plugin/plugin.json` defines the form that people fill in:

| Key | Shown as | Secret | What happens with it |
|-----|------|-----------|-------------|
| `unraid_api_url` | Unraid GraphQL API URL | Yes | Passed to the server as `UNRAID_API_URL` |
| `unraid_api_key` | Unraid API Key | Yes | Passed to the server as `UNRAID_API_KEY` |
| `unraid_verify_ssl` | Verify TLS certificate | No | Nothing. See below |
| `unraid_allow_insecure_tls` | Allow insecure TLS | No | Nothing. See below |

`agents/unraid-py/.mcp.json` passes the first two:

```json
"env": {
  "UNRAID_MCP_TRANSPORT": "stdio",
  "UNRAID_API_URL": "${user_config.unraid_api_url}",
  "UNRAID_API_KEY": "${user_config.unraid_api_key}"
}
```

Use `${user_config.*}` here. Claude Code fills those in, while `${CLAUDE_PLUGIN_OPTION_*}` only exists for the programs a
plugin starts, not inside `.mcp.json`. `tests/test_plugin_setup.py` checks this.

### The two certificate fields

They don't reach the server. A hook used to save them to `~/.unraid-mcp/.env`, and the plugin no longer has hooks. They
can't go in `.mcp.json` either: an empty field would then hide the value from people's own settings file.

Until that changes, people put `UNRAID_VERIFY_SSL` and `UNRAID_ALLOW_INSECURE_TLS` in `~/.unraid-mcp/.env` themselves. See
[A certificate error](../SETUP.md#a-certificate-error).

`uvx unraid-mcp setup plugin-hook` is what the hook ran. It saves the fields from `CLAUDE_PLUGIN_OPTION_*` variables, so it does
nothing in a normal terminal.

## Codex

`agents/unraid-py/.codex-plugin/plugin.json` has no form. It names the variables Codex passes along from the terminal it was
started in: `UNRAID_API_URL`, `UNRAID_API_KEY`, `UNRAID_VERIFY_SSL` and `UNRAID_ALLOW_INSECURE_TLS`. The server also reads
`~/.unraid-mcp/.env`.

## Gemini CLI

`unraid-py/gemini-extension.json` asks for two settings:

| Name | Variable | Secret |
|------|--------|-----------|
| Unraid API URL | `UNRAID_API_URL` | No |
| Unraid API Key | `UNRAID_API_KEY` | Yes |

Gemini can't install this extension from the repo's GitHub address, because it looks for the file in the repo's top folder. The
file also doesn't set `UNRAID_MCP_TRANSPORT=stdio`, which the server needs when Gemini starts it. Use
[`gemini mcp add`](../mcp/CONNECT.md#gemini-cli) instead.

## More

- [The plugin's files](PLUGINS.md)
- [All settings](../mcp/ENV.md)
