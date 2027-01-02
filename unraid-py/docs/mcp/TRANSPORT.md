# Ways to connect

Apps can reach the server in three ways. MCP calls these transports. Choose one with `UNRAID_MCP_TRANSPORT`.

| Value | Use it when | Needs a token |
|---|---|---|
| `stdio` | Your app starts the server itself, on the same computer | No |
| `streamable-http` | Apps connect over the network, or several share one server. This is what you get if you set nothing | Yes |
| `sse` | You have an old app that can't do `streamable-http`. It goes away in v3.0.0 | Yes |

[Connect your app](CONNECT.md) has the settings for each app.

## `stdio`

```bash
UNRAID_MCP_TRANSPORT=stdio
```

The app starts the server and talks to it directly. Nothing listens on the network.

You must set this yourself when an app starts the server. Without it, the server waits for network connections and the
app finds no tools. The Claude Code and Codex plugins set it for you.

## `streamable-http`

```bash
UNRAID_MCP_TRANSPORT=streamable-http
UNRAID_MCP_HOST=127.0.0.1
UNRAID_MCP_PORT=6970
```

Apps connect to `http://127.0.0.1:6970/mcp`. To let other computers in, set `UNRAID_MCP_HOST=0.0.0.0`.

Every request needs a token or a Google sign-in, unless a reverse proxy checks people. See
[Who can use it](../AUTHENTICATION.md).

`GET /health` answers `{"status":"ok"}` without a token.

## `sse`

```bash
UNRAID_MCP_TRANSPORT=sse
```

SSE stands for Server-Sent Events. The server writes a warning to the log when you use it, and v3.0.0 removes it. Move
your apps to `streamable-http` before then. If one can't, put a small proxy that translates in front of the server. Don't
start anything new with `sse`.

## How the server connects to Unraid

This part is the same whichever you choose. Normal requests go to `UNRAID_API_URL`. Live readings use a second,
always-open connection (a WebSocket) to the same address:

- `https://tower.local/graphql` becomes `wss://tower.local/graphql`
- `http://tower.local/graphql` becomes `ws://tower.local/graphql`

It speaks `graphql-transport-ws`, and falls back to the older `graphql-ws`.

## More

- [Connect your app](CONNECT.md)
- [Run it in Docker](DEPLOY.md)
- [Sign-in in detail](AUTH.md)
