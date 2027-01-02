# The Server over HTTP

The web addresses the server answers on when it runs over HTTP.

## Addresses

### `/mcp`: the MCP protocol

Apps call the tool and read resources here. It needs your bearer token, unless you turned that off.

- **Transport**: streamable-http (POST with JSON-RPC)
- **Sign-in**: `Authorization: Bearer <token>`
- **Content-Type**: `application/json`

### `/health`: is it running?

Anyone who can reach the server can ask this, without a token.

- **Method**: GET
- **Answer**: `{"status":"ok"}` (200)
- **Sign-in**: none (it is answered before the token check)

Good for Docker Compose, monitoring tools, and load balancers.

### `/ready`: can it reach Unraid?

Also works without a token. It asks Unraid's API, and answers 200 when Unraid answers and 503 when it
doesn't. The Docker image's `HEALTHCHECK` uses this one.

- **Method**: GET
- **Sign-in**: none

### `/.well-known/oauth-protected-resource`: how to sign in

Tells an app how to sign in (RFC 9728). Works without a token.

- **Method**: GET
- **Answer**:
  ```json
  {
    "resource": "http://localhost:6970",
    "bearer_methods_supported": ["header"]
  }
  ```
- **Why**: an app asks here after it gets a 401. The answer names no sign-in server, so the app knows it needs a token that you give it.

`/.well-known/oauth-protected-resource/mcp` gives the same for apps that ask about `/mcp`.

With Google sign-in, FastMCP's Google provider answers these addresses instead, and names a sign-in server.

## ASGI Middleware Stack

A request goes through these layers in this order:

1. **HealthMiddleware** answers `GET /health`
2. **ReadinessMiddleware** answers `GET /ready`
3. **WellKnownMiddleware** answers `GET /.well-known/oauth-protected-resource`
4. **BearerAuthMiddleware** checks the token of every other request
5. **The FastMCP app** handles MCP, with its own layers

With Google sign-in, FastMCP's provider takes the place of layers 3 and 4.

## CORS

The server sends no CORS headers, so a web page on another address can't call it. It is made for apps, not for browsers. If you need a browser, for example for MCP Inspector, add CORS in your reverse proxy.

## WebSocket Support

Apps don't open WebSockets to this server. The server opens its own WebSocket to Unraid for live readings. That is why `BearerAuthMiddleware` lets WebSocket connections (`scope["type"] == "websocket"`) through without checking a token.

## Reverse Proxy Configuration

For SWAG or nginx, send the whole host name to the server:

```nginx
location / {
    proxy_pass http://unraid-mcp:6970;
    proxy_set_header Host $host;
    proxy_set_header X-Real-IP $remote_addr;
    proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
    proxy_set_header X-Forwarded-Proto $scheme;
}
```

Sign-in needs more than `/mcp`, so don't forward only that address. See [DEPLOY.md](DEPLOY.md) for the whole example.

## See Also

- [AUTH.md](AUTH.md): the bearer token and Google sign-in
- [TRANSPORT.md](TRANSPORT.md): HTTP and stdio
- [DEPLOY.md](DEPLOY.md): running it behind a reverse proxy
