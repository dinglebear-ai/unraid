# Sign-in in detail

The exact headers, answers and limits, for people who write a client or look for a problem.
[Who can use it](../AUTHENTICATION.md) explains how to set it up.

There are two separate checks:

1. **Your app to this server.** A token, or Google sign-in. Only over the network: with `stdio` there is no check.
2. **This server to Unraid.** Your Unraid API key.

## Your app to this server, with a token

Every request needs this header, as in RFC 6750:

```text
Authorization: Bearer <token>
```

The check comes before anything else happens with the request. It compares the token in constant time
(`hmac.compare_digest`).

```bash
curl -i -X POST http://localhost:6970/mcp -H "Authorization: Bearer your-token"
```

To make a full request with `curl`, see [Try it without an app](CONNECT.md#try-it-without-an-app).

### The token the server makes

If there is no token when it starts on the network, the server:

1. makes one with `secrets.token_urlsafe(32)`
2. creates `~/.unraid-mcp/` and `.env` in it if needed, readable only by you
3. adds `UNRAID_MCP_BEARER_TOKEN` to that file and leaves the rest of it alone
4. prints where it saved it, but not the token itself
5. removes it from its own environment, so programs it starts can't read it there

It doesn't do this with Google sign-in on or the check turned off. In Docker the container stops first if the token is
missing.

### What it answers

| Status | When | Header |
|---|---|---|
| 401 | There is no `Authorization` header, or it doesn't start with `Bearer` | `WWW-Authenticate: Bearer realm="unraid-mcp"` |
| 401 | The token is wrong | `WWW-Authenticate: Bearer realm="unraid-mcp", error="invalid_token"` |
| 429 | 60 failures from one address in 60 seconds | `Retry-After: 60` |

It keeps track of up to 10,000 addresses and forgets the oldest when there are more. It logs at most one warning about an
address every 30 seconds.

### How clients find out what to send

`GET /.well-known/oauth-protected-resource`, as in RFC 9728, answers without a token:

```json
{
  "resource": "http://localhost:6970",
  "bearer_methods_supported": ["header"]
}
```

There is no `authorization_servers` in it. That tells a client there is nowhere to sign in, so it must already have a token.
`/.well-known/oauth-protected-resource/mcp` gives the same kind of answer.

## Your app to this server, with Google

With `UNRAID_MCP_GOOGLE_CLIENT_ID` and `UNRAID_MCP_GOOGLE_CLIENT_SECRET` set, FastMCP's Google provider takes over. It serves
its own sign-in and discovery addresses, including `/.well-known/oauth-authorization-server`, and clients can register
themselves.

After someone signs in, the server checks that Google has verified their email address and that the address or its domain is on
your list.

If you also set `UNRAID_MCP_BEARER_TOKEN`, that token keeps working beside Google sign-in.

The server doesn't start when:

- only the client ID or only the secret is set
- `UNRAID_MCP_GOOGLE_BASE_URL` is missing, or isn't HTTPS. `http://` is fine for `localhost`
- there is no list of people or domains, and `UNRAID_MCP_GOOGLE_ALLOW_ANY_USER` isn't `true`
- only one of `UNRAID_MCP_GOOGLE_JWT_SIGNING_KEY` and `UNRAID_MCP_GOOGLE_ENCRYPTION_KEY` is set
- `UNRAID_MCP_DISABLE_HTTP_AUTH=true` is set as well

## With the check turned off

`UNRAID_MCP_DISABLE_HTTP_AUTH=true` lets every request through, and the log has a warning. If the server listens on more than
this computer, it refuses to start unless `UNRAID_MCP_TRUST_PROXY=true` is set too.

Only do this behind a proxy that checks everyone. See [Behind a reverse proxy](DEPLOY.md#behind-a-reverse-proxy).

## This server to Unraid

Every request to Unraid carries your API key:

```text
x-api-key: <UNRAID_API_KEY>
```

It comes from the Claude Code plugin's form, which passes it along when it starts the server, or from your
[settings](../CONFIG.md#where-settings-come-from).

The server checks Unraid's certificate unless you turn that off with both `UNRAID_VERIFY_SSL=false` and
`UNRAID_ALLOW_INSECURE_TLS=true`. Then the key can be captured on the way, in normal requests and in live readings. To trust
Unraid's own certificate instead, set `UNRAID_VERIFY_SSL` to its path. See
[A certificate error](../SETUP.md#a-certificate-error).

## What answers without a check

| Address | What for |
|---|---|
| `GET /health` | Whether the server runs |
| `GET /ready` | Whether it can reach Unraid. Without a token only from the same computer |
| `GET /.well-known/oauth-protected-resource` | How to sign in |
| `GET /.well-known/oauth-protected-resource/mcp` | The same |

## More

- [All settings](ENV.md#who-can-use-it)
- [Web addresses](WEBMCP.md)
