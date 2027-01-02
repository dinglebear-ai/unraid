# Connect your app

Your AI app can use the server in two ways:

- **The app starts it.** This is the simplest when both are on the same computer. Nothing stays running in between, and
  there is no token.
- **The app connects to one that is already running**, on this computer, in Docker or somewhere else. Each app needs the
  server's address and [a token](../AUTHENTICATION.md#use-a-token).

You need your Unraid API address, with `/graphql` at the end, and an API key. See
[Before you start](../SETUP.md#before-you-start).

## Claude Code

### With the plugin

```bash
/plugin marketplace add dinglebear-ai/unraid
/plugin install unraid-mcp@unraid-mcp
```

Fill in your address and key when it asks. The plugin also adds a skill that teaches Claude how to use the tool.

### To a server that is already running

```bash
claude mcp add --transport http unraid http://your-server:6970/mcp \
  --header "Authorization: Bearer your-token"
```

Or put this in a project's `.mcp.json`:

```json
{
  "mcpServers": {
    "unraid": {
      "type": "http",
      "url": "http://your-server:6970/mcp",
      "headers": {
        "Authorization": "Bearer your-token"
      }
    }
  }
}
```

## Claude Desktop

### On the same computer

Open **Settings > Developer > Edit Config** and add this to `claude_desktop_config.json`, then restart Claude Desktop:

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

### Claude Desktop (via mcp-remote proxy)

Use this for a server that is already running, such as in Docker. Newer versions of Claude Desktop may not take its
address directly in that file. [`mcp-remote`](https://www.npmjs.com/package/mcp-remote) passes requests along. It needs
Node.js.

On macOS and Linux, add this under `mcpServers`:

```json
"unraid": {
  "command": "npx",
  "args": [
    "-y", "mcp-remote", "http://your-server:6970/mcp", "--allow-http",
    "--header", "Authorization: Bearer your-token"
  ]
}
```

On Windows, with Node.js inside WSL:

```json
"unraid": {
  "command": "wsl",
  "args": [
    "npx", "-y", "mcp-remote", "http://your-server:6970/mcp", "--allow-http",
    "--header", "Authorization: Bearer your-token"
  ]
}
```

`--allow-http` lets it use an address without HTTPS. Leave it out if yours starts with `https://`. Leave out the
`--header` line and the text after it if your server doesn't ask for a token.

## claude.ai

claude.ai can't send a token, so your server needs [Google sign-in](../AUTHENTICATION.md#google-oauth-optional) and a
public address with HTTPS. Then add `https://<your-host>/mcp` as a custom connector.

## Codex

```bash
codex plugin marketplace add dinglebear-ai/unraid
```

Then turn on `unraid-mcp@unraid-mcp` in Codex under `/plugins`.

Codex passes `UNRAID_API_URL` and `UNRAID_API_KEY` along from the terminal you start it in. Or put them in
[`~/.unraid-mcp/.env`](../../README.md#keep-your-settings-in-a-file), where the server finds them itself.

## Gemini CLI

```bash
gemini mcp add -s user \
  -e UNRAID_MCP_TRANSPORT=stdio \
  -e UNRAID_API_URL=https://tower.local/graphql \
  -e UNRAID_API_KEY=your-api-key \
  unraid uvx unraid-mcp
```

For a server that is already running:

```bash
gemini mcp add -s user -t http \
  -H "Authorization: Bearer your-token" \
  unraid http://your-server:6970/mcp
```

`gemini mcp list` shows whether it connects.

## Other apps

| The app asks for | Fill in |
|---|---|
| A command | `uvx unraid-mcp`, with `UNRAID_MCP_TRANSPORT=stdio`, `UNRAID_API_URL` and `UNRAID_API_KEY` as environment variables |
| An address | `http://your-server:6970/mcp`, with the header `Authorization: Bearer your-token` |

In the [MCP Registry](https://registry.modelcontextprotocol.io/) it is `ai.dinglebear/unraid-mcp`. If your app installs
it from there, add `UNRAID_MCP_TRANSPORT=stdio` to its settings.

## Try it without an app

The [MCP Inspector](https://github.com/modelcontextprotocol/inspector) shows the tool in your browser and lets you run
it:

```bash
npx @modelcontextprotocol/inspector
```

Connect it to `http://localhost:6970/mcp` with your token.

With `curl`, you first open a session and then use its ID:

```bash
URL=http://localhost:6970/mcp
HEADERS=(
  -H "Authorization: Bearer your-token"
  -H "Content-Type: application/json"
  -H "Accept: application/json, text/event-stream"
)

SESSION=$(curl -si "$URL" "${HEADERS[@]}" -d '{
  "jsonrpc": "2.0", "id": 1, "method": "initialize",
  "params": {
    "protocolVersion": "2025-06-18",
    "capabilities": {},
    "clientInfo": {"name": "curl", "version": "1"}
  }
}' | tr -d '\r' | awk 'tolower($1) == "mcp-session-id:" {print $2}')

curl -s "$URL" "${HEADERS[@]}" -H "Mcp-Session-Id: $SESSION" \
  -d '{"jsonrpc": "2.0", "method": "notifications/initialized"}'

curl -s "$URL" "${HEADERS[@]}" -H "Mcp-Session-Id: $SESSION" -d '{
  "jsonrpc": "2.0", "id": 2, "method": "tools/call",
  "params": {"name": "unraid", "arguments": {"action": "system", "subaction": "overview"}}
}'
```

## More

- [Ways to connect](TRANSPORT.md)
- [Who can use it](../AUTHENTICATION.md)
- [Run it in Docker](DEPLOY.md)
