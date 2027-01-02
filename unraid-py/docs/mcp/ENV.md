# All settings

Put settings in `~/.unraid-mcp/.env`, or pass them as environment variables. [Configuration](../CONFIG.md) explains where
the server looks and which ones matter most. Restart it after a change.

**Secret** marks values that let someone in. Keep them out of chats, screenshots and Git.

## Your Unraid server

| Setting | If you leave it out | What it does |
|---|---|---|
| `UNRAID_API_URL` | You must set it | Your Unraid API address, with `/graphql` at the end and nothing after it, such as `https://tower.local/graphql` |
| `UNRAID_API_KEY` | You must set it | Your Unraid API key. **Secret** |
| `UNRAID_VERIFY_SSL` | `true` | Whether to check Unraid's certificate. To trust one that Unraid made itself, give the path of the certificate file, in lowercase letters. `false` turns the check off, which is risky |
| `UNRAID_ALLOW_INSECURE_TLS` | `false` | Must be `true` as well before the server starts with the check off. Your API key can then be captured by someone on your network. Trust the certificate instead if you can |

## How apps connect

| Setting | If you leave it out | What it does |
|---|---|---|
| `UNRAID_MCP_TRANSPORT` | `streamable-http` | `stdio` when your app starts the server, `streamable-http` over the network. `sse` is an older way that goes away in v3.0.0 |
| `UNRAID_MCP_HOST` | `127.0.0.1`, or `0.0.0.0` in the container | Where it listens. `127.0.0.1` is only this computer, `0.0.0.0` lets others connect |
| `UNRAID_MCP_PORT` | `6970` | The port, from 1 to 65535 |
| `UNRAID_MCP_MAX_RESPONSE_BYTES` | `40000` | The longest answer it sends, in bytes. A longer one is replaced with a short message that says so |

## Who can use it

These only matter over the network. See [Who can use it](../AUTHENTICATION.md).

| Setting | If you leave it out | What it does |
|---|---|---|
| `UNRAID_MCP_BEARER_TOKEN` | The server makes one and saves it. In Docker you must set it | The password apps send. **Secret** |
| `UNRAID_MCP_DISABLE_HTTP_AUTH` | `false` | `true` turns the check off. Only for use behind a reverse proxy that checks everyone |
| `UNRAID_MCP_TRUST_PROXY` | `false` | Must be `true` as well if the check is off and the server listens on more than this computer. With it you confirm that the proxy checks everyone |

### Sign-in with Google

Setting both the ID and the secret turns it on. See [Google sign-in](../AUTHENTICATION.md#google-oauth-optional).

| Setting | If you leave it out | What it does |
|---|---|---|
| `UNRAID_MCP_GOOGLE_CLIENT_ID` | Google sign-in is off | The client ID from Google |
| `UNRAID_MCP_GOOGLE_CLIENT_SECRET` | Google sign-in is off | The client secret from Google. **Secret** |
| `UNRAID_MCP_GOOGLE_BASE_URL` | You must set it | Your server's public address, with HTTPS |
| `UNRAID_MCP_GOOGLE_ALLOWED_EMAILS` | You must set this or the next one | People who may use it, with spaces or commas between them |
| `UNRAID_MCP_GOOGLE_ALLOWED_DOMAINS` | You must set this or the one above | Domains whose people may use it |
| `UNRAID_MCP_GOOGLE_ALLOW_ANY_USER` | `false` | `true` lets in **anyone with a Google account** |
| `UNRAID_MCP_GOOGLE_REQUIRED_SCOPES` | `openid https://www.googleapis.com/auth/userinfo.email` | What the server asks Google for |
| `UNRAID_MCP_GOOGLE_REDIRECT_PATH` | `/auth/callback` | The end of the address you gave Google |
| `UNRAID_MCP_GOOGLE_JWT_SIGNING_KEY` | Sign-ins are lost on restart | Keeps sign-ins after a restart. Set it together with the next one. **Secret** |
| `UNRAID_MCP_GOOGLE_ENCRYPTION_KEY` | Sign-ins are lost on restart | Encrypts the saved sign-ins. [How to make one](../AUTHENTICATION.md#stay-signed-in-after-a-restart). **Secret** |
| `UNRAID_MCP_GOOGLE_STORAGE_DIR` | `~/.unraid-mcp/oauth-tokens` | Where sign-ins are saved |

## The log

| Setting | If you leave it out | What it does |
|---|---|---|
| `UNRAID_MCP_LOG_LEVEL` | `INFO` | How much it writes: `DEBUG`, `INFO`, `WARNING`, `ERROR` or `CRITICAL`. `DEBUG` can write private data |
| `UNRAID_MCP_LOG_FILE` | `unraid-mcp.log` | The name of the log file |

## Live readings

The server keeps connections to Unraid open for [live readings](RESOURCES.md). You rarely need to change these.

| Setting | If you leave it out | What it does |
|---|---|---|
| `UNRAID_AUTO_START_SUBSCRIPTIONS` | `true` | Opens the connections on first access, so the first answer can be `connecting`. With `false`, each reading opens its own short connection |
| `UNRAID_SUBSCRIPTION_AUTO_START_ACTIONS` | All except `network_metrics` | Which readings to keep open, such as `cpu,memory` |
| `UNRAID_AUTOSTART_LOG_PATH` | `/var/log/syslog`, if the server's own computer has that file | The log file on Unraid to follow |
| `UNRAID_MAX_RECONNECT_ATTEMPTS` | `10` | How often to try again when a connection drops, from 0 to 100 |
| `UNRAID_SUBSCRIPTION_MAX_CONNECTIONS` | `3` | How many connections to open at the same time when starting, from 1 to 32 |
| `UNRAID_SUBSCRIPTION_STARTUP_STAGGER_SECONDS` | `0.05` | The pause between opening them, from 0 to 10 seconds |
| `UNRAID_SUBSCRIPTION_CACHE_MAX_AGE_SECONDS` | `300` | How old a saved reading may be before it no longer counts, up to 86400 seconds |
| `UNRAID_SUBSCRIPTION_TIMEOUT_MAX_SECONDS` | `60` | The longest `timeout` a request may ask for, up to 300 seconds |

### Collecting

These limits apply while readings are still in-flight, before the size of the whole response is checked:

| Setting | If you leave it out | What it does |
|---|---|---|
| `UNRAID_SUBSCRIPTION_COLLECT_MAX_EVENTS` | `100` | The most events to keep, from 1 to 10000. `limit` in a request can lower it |
| `UNRAID_SUBSCRIPTION_COLLECT_MAX_BYTES` | `1048576` | The most bytes to keep. Half of `UNRAID_MCP_MAX_RESPONSE_BYTES` applies if that is lower |
| `UNRAID_SUBSCRIPTION_COLLECT_MAX_SECONDS` | `30` | The longest `collect_for` a request may ask for, up to 300 seconds |

### Finding problems

| Setting | If you leave it out | What it does |
|---|---|---|
| `UNRAID_MCP_ENABLE_RAW_SUBSCRIPTION_PROBE` | `false` | `true` adds Unraid's unfiltered answer to `subscriptions/test_query`. It can hold private data. Never use it on a server you share |

## Files

| Setting | If you leave it out | What it does |
|---|---|---|
| `UNRAID_CREDENTIALS_DIR` | `~/.unraid-mcp` | The folder with your settings file |

## Docker Compose

Docker Compose reads these itself, from your terminal or from `.env` in `unraid-py/`, not from `~/.unraid-mcp/.env`.

| Setting | If you leave it out | What it does |
|---|---|---|
| `DOCKER_NETWORK` | `jakenet` | The Docker network to join. It must exist before you start |
| `PUID` | `1000` | The user the container runs as. Keep it, because the saved settings belong to that user |
| `PGID` | `1000` | The group it runs as |
| `UNRAID_MCP_PORT` | `6970` | The port to open. Set the same one in `~/.unraid-mcp/.env` |
