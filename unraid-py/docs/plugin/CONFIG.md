# Plugin settings

What each app's plugin or extension asks for, and how it reaches the server.

## Claude Code

`agents/unraid-py/.claude-plugin/plugin.json` defines the form that people fill in:

| Key | Shown as | Secret | What happens with it |
|-----|------|-----------|-------------|
| `unraid_api_url` | Unraid GraphQL API URL | Yes | Passed to the server as `UNRAID_API_URL` |
| `unraid_api_key` | Unraid API Key | Yes | Passed to the server as `UNRAID_API_KEY` |
| `unraid_verify_ssl` | Verify TLS certificate | No | Passed as `UNRAID_PLUGIN_VERIFY_SSL`. See below |
| `unraid_allow_insecure_tls` | Allow insecure TLS | No | Passed as `UNRAID_PLUGIN_ALLOW_INSECURE_TLS`. See below |

`agents/unraid-py/.mcp.json` passes them on:

```json
"env": {
  "UNRAID_MCP_TRANSPORT": "stdio",
  "UNRAID_API_URL": "${user_config.unraid_api_url}",
  "UNRAID_API_KEY": "${user_config.unraid_api_key}",
  "UNRAID_PLUGIN_VERIFY_SSL": "${user_config.unraid_verify_ssl}",
  "UNRAID_PLUGIN_ALLOW_INSECURE_TLS": "${user_config.unraid_allow_insecure_tls}"
}
```

Use `${user_config.*}` here. Claude Code fills those in, while `${CLAUDE_PLUGIN_OPTION_*}` only exists for the programs a
plugin starts, not inside `.mcp.json`. `tests/test_plugin_setup.py` checks this.

### The two certificate fields

These have names of their own, because the form always sends something. An untouched field arrives as an empty text or
`false`, and under its real name it would hide the value in people's own `~/.unraid-mcp/.env`. `config/settings.py` copies
a field to `UNRAID_VERIFY_SSL` or `UNRAID_ALLOW_INSECURE_TLS` only when somebody filled it in or ticked it. Then it wins
over the file.

To turn the check off, people still need both fields. With only the first one, the server refuses to start. See
[A certificate error](../SETUP.md#a-certificate-error).

`uvx unraid-mcp setup plugin-hook` belonged to a hook that the plugin no longer has. It saves the fields from `CLAUDE_PLUGIN_OPTION_*` variables, so it does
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

Gemini can't install this extension from the repo's GitHub address, because it looks for the file in the repo's top folder. Use
[`gemini mcp add`](../mcp/CONNECT.md#gemini-cli) instead.

## More

- [The plugin's files](PLUGINS.md)
- [All settings](../mcp/ENV.md)
