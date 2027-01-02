# Who can use it

Anyone who can use this server can do to your Unraid server what your API key allows. So decide who gets in.

| How your app connects | What protects it |
|---|---|
| The app starts the server itself (`stdio`), as the Claude Code and Codex plugins do | Nothing to set up. Only programs on your computer can reach it |
| Over the network, with [a token](#use-a-token) | A password that every app sends. This is what you get if you change nothing |
| Over the network, with [Google sign-in](#google-oauth-optional) | You sign in with Google, and only people on your list get in. You need this for claude.ai |
| Over the network, through [your own reverse proxy](#let-a-reverse-proxy-check-people) | The proxy checks people before they reach the server |

You can use a token and Google sign-in together. Your own proxy goes without either.

## Use a token

**1. Make one.**

```bash
openssl rand -hex 32
```

Or leave this out. The first time the server starts on the network without a token, it makes one and saves it in
`~/.unraid-mcp/.env`. The Docker image doesn't do that, so there you have to set one.

**2. Give it to the server** in `~/.unraid-mcp/.env`, then restart:

```bash
UNRAID_MCP_BEARER_TOKEN=your-token
```

**3. Give it to your app.** In Claude Code:

```bash
claude mcp add --transport http unraid http://your-server:6970/mcp \
  --header "Authorization: Bearer your-token"
```

Or in a project's `.mcp.json`:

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

The word `Bearer` and the space after it must be there. [Connect your app](mcp/CONNECT.md) covers other apps.

> Over plain `http://`, anyone who can watch your network can read the token. Use HTTPS beyond your home network.

## Google OAuth (optional)

With this on, people sign in with their Google account and only those on your list get in.

You need it for custom connectors on claude.ai, which can't send a token. Add `https://<your-host>/mcp` there and it
takes you to Google. You don't need to fill in a client ID.

### Set it up

Your server needs a public address with HTTPS, such as `https://unraid-mcp.example.com`. Plain `http://` only works
for `localhost`.

1. In the [Google Cloud Console](https://console.cloud.google.com/apis/credentials), create an **OAuth 2.0 Client ID**
   of type **Web application**.
2. Under **Authorized redirect URIs**, add your address with `/auth/callback` at the end, such as
   `https://unraid-mcp.example.com/auth/callback`. It must match exactly.
3. Put these in `~/.unraid-mcp/.env`:

   ```bash
   UNRAID_MCP_GOOGLE_CLIENT_ID=123456789.apps.googleusercontent.com
   UNRAID_MCP_GOOGLE_CLIENT_SECRET=GOCSPX-...
   UNRAID_MCP_GOOGLE_BASE_URL=https://unraid-mcp.example.com
   UNRAID_MCP_GOOGLE_ALLOWED_EMAILS=you@example.com
   ```

4. Restart the server.

Then point your app at `https://unraid-mcp.example.com/mcp`. It opens the sign-in page in your browser.

### Choose who gets in

Signing in only proves who someone is. Your list decides whether they may use the server:

- `UNRAID_MCP_GOOGLE_ALLOWED_EMAILS` lists people.
- `UNRAID_MCP_GOOGLE_ALLOWED_DOMAINS` lets in everyone at a domain, such as `example.com`.

Put spaces or commas between several. Without a list, the server refuses to start.

> `UNRAID_MCP_GOOGLE_ALLOW_ANY_USER=true` turns the list off and lets in **anyone with a Google account**. Only use it
> where nobody else can reach the server.

### Use a token beside it

If you set `UNRAID_MCP_BEARER_TOKEN` too, it keeps working beside Google sign-in. That way claude.ai can sign in with
Google while scripts and other apps send the token. The server never makes a token by itself in this case.

### Stay signed in after a restart

Sign-ins are forgotten when the server restarts, and apps sign in again. To keep them, set both of these:

```bash
UNRAID_MCP_GOOGLE_JWT_SIGNING_KEY=a-long-random-secret
UNRAID_MCP_GOOGLE_ENCRYPTION_KEY=your-encryption-key
```

`openssl rand -hex 32` makes the first. The second needs its own kind of key:

```bash
uv run --with cryptography python -c "from cryptography.fernet import Fernet; print(Fernet.generate_key().decode())"
```

Sign-ins are then saved, encrypted, in `~/.unraid-mcp/oauth-tokens`. With only one of the two set, the server doesn't
start.

### All Google settings

| Setting | If you leave it out | What it does |
|---|---|---|
| `UNRAID_MCP_GOOGLE_CLIENT_ID` | Google sign-in is off | The client ID from Google. Set it together with the secret |
| `UNRAID_MCP_GOOGLE_CLIENT_SECRET` | Google sign-in is off | The client secret from Google |
| `UNRAID_MCP_GOOGLE_BASE_URL` | You must set it | Your server's public address |
| `UNRAID_MCP_GOOGLE_ALLOWED_EMAILS` | You must set this or the next one | People who may use it |
| `UNRAID_MCP_GOOGLE_ALLOWED_DOMAINS` | You must set this or the one above | Domains whose people may use it |
| `UNRAID_MCP_GOOGLE_ALLOW_ANY_USER` | `false` | Lets in anyone with a Google account |
| `UNRAID_MCP_GOOGLE_REQUIRED_SCOPES` | `openid https://www.googleapis.com/auth/userinfo.email` | What the server asks Google for. Leave it alone unless you know you need more |
| `UNRAID_MCP_GOOGLE_REDIRECT_PATH` | `/auth/callback` | The end of the address you gave Google. Must match it |
| `UNRAID_MCP_GOOGLE_JWT_SIGNING_KEY` | Sign-ins are lost on restart | Keeps sign-ins, together with the next one |
| `UNRAID_MCP_GOOGLE_ENCRYPTION_KEY` | Sign-ins are lost on restart | Encrypts the saved sign-ins |
| `UNRAID_MCP_GOOGLE_STORAGE_DIR` | `~/.unraid-mcp/oauth-tokens` | Where they are saved |

## Let a reverse proxy check people

If your own proxy already asks people to sign in, turn off the server's check:

```bash
UNRAID_MCP_DISABLE_HTTP_AUTH=true
```

If the server listens on more than this computer, it also needs this, or it refuses to start:

```bash
UNRAID_MCP_TRUST_PROXY=true
```

With it you confirm that the proxy checks everyone.

> **Make sure nobody can go around the proxy.** With the check off, anyone who reaches the server directly can run
> everything your API key allows. See [Behind a reverse proxy](mcp/DEPLOY.md#behind-a-reverse-proxy).

You can't combine this with Google sign-in. The server doesn't start with both.

## What stays open

These two addresses never ask for a token, and neither shows anything private:

- `/health` only says whether the server itself runs.
- `/.well-known/oauth-protected-resource` tells apps how to sign in.

`/ready` answers without a token only on the computer the server runs on.

## When it doesn't let you in

### `401 Unauthorized` and "Authentication required"

The app sent no token. Check that its settings have `"Authorization": "Bearer your-token"`, and that no proxy in
between removes that header.

### `401 Unauthorized` and `invalid_token`

The token is wrong. Compare it with `UNRAID_MCP_BEARER_TOKEN` in `~/.unraid-mcp/.env`, and restart the server if you
changed it there.

### `429` and too many failures

After 60 wrong tries from one address in 60 seconds, the server turns it away for a while. Fix the token, then wait a
minute.

### The server doesn't start with Google sign-in on

The message names the setting that is missing or doesn't fit. The usual reasons are a missing address or list, only
one of the two Google keys, or `UNRAID_MCP_DISABLE_HTTP_AUTH=true` beside it.

## More

[Sign-in in detail](mcp/AUTH.md) has the exact headers and answers, for people who write a client.
