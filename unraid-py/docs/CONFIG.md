# Configuration

Where the server finds its settings, which ones matter most, and the limits built into it.
[All settings](mcp/ENV.md) has the full list.

## Where settings come from

The server uses a value set in your terminal, app or container first. For anything missing there, it reads **one**
file, the first of these that exists:

1. `~/.unraid-mcp/.env`. Use this one.
2. `~/.unraid-mcp/.env.local`
3. `/app/.env.local`, for a container
4. `.env.local` in `unraid-py/`, when you run from source
5. `.env` in `unraid-py/`, when you run from source
6. `.env` inside the installed package

It doesn't combine them. If `~/.unraid-mcp/.env` exists, the others are ignored.

- To keep the file in another folder, set `UNRAID_CREDENTIALS_DIR`.
- The server skips a file that is a symbolic link, because someone could point it at a file of theirs.
- To go back to what a setting does by default, remove its line. Some settings stop the server from starting when
  they are blank.
- Restart the server after a change.

## The settings that matter most

**To reach Unraid**, you need `UNRAID_API_URL`, with `/graphql` at the end and nothing after it, and
`UNRAID_API_KEY`.

**To choose how apps connect**, set `UNRAID_MCP_TRANSPORT`. Use `stdio` when your app starts the server and
`streamable-http` when it connects over the network. `UNRAID_MCP_HOST` and `UNRAID_MCP_PORT` say where it listens.

**To choose who gets in** over the network, use one of these:

- A token, `UNRAID_MCP_BEARER_TOKEN`. The server makes one if you don't.
- Google sign-in, with the `UNRAID_MCP_GOOGLE_*` settings. A token you set yourself keeps working beside it.
- Your own reverse proxy, with `UNRAID_MCP_DISABLE_HTTP_AUTH=true`. If the server listens on more than this
  computer, it also needs `UNRAID_MCP_TRUST_PROXY=true`.

[Who can use it](AUTHENTICATION.md) explains all three. The server refuses to start when the Google settings are
only half filled in, when nobody is on the list of allowed people, when Google sign-in is combined with
`UNRAID_MCP_DISABLE_HTTP_AUTH=true`, or when only one of the two keys for saving sign-ins is set.

**To trust Unraid's own certificate**, set `UNRAID_VERIFY_SSL` to the path of the certificate file. See
[A certificate error](SETUP.md#a-certificate-error) before you turn the check off.

**For live readings**, leave `UNRAID_AUTO_START_SUBSCRIPTIONS` on. The connections to Unraid open on first access,
not when the server starts, so the first answer can be `connecting`.

Keep `UNRAID_MCP_ENABLE_RAW_SUBSCRIPTION_PROBE` off unless you are looking for a problem. It puts Unraid's
unfiltered answer in `subscriptions/test_query`, and that can hold private data. Never turn it on for a server you
share.

## An example file

```bash
# Your Unraid server
UNRAID_API_URL=https://tower.local/graphql
UNRAID_API_KEY=your-api-key

# How apps reach this server
UNRAID_MCP_TRANSPORT=streamable-http
UNRAID_MCP_HOST=127.0.0.1
UNRAID_MCP_PORT=6970

# Make your own with: openssl rand -hex 32
UNRAID_MCP_BEARER_TOKEN=your-token
```

[`.env.example`](../.env.example) has every setting with a comment. If you copy it, replace the example token and
check `UNRAID_MCP_HOST`, which is `0.0.0.0` there and lets other computers connect.

Keep the file private:

```bash
chmod 700 ~/.unraid-mcp
chmod 600 ~/.unraid-mcp/.env
```

## Built-in limits

You can't change these with a setting, except where it says so.

### How long it waits

| For | Time |
|---|---|
| A normal request to Unraid | 30 seconds |
| Disk requests, which can wake a sleeping disk | 90 seconds |
| A whole `unraid` request | 120 seconds |
| Collecting live readings | 5 seconds, or `collect_for` in the request |

### How many requests

Unraid's API takes at most 100 requests in 10 seconds. The server stays under that: it sends up to 90 at once, then
about 9 each second. If Unraid still says it is too much, the server waits and tries again up to 3 times.

It also takes at most 540 requests in 60 seconds from your apps, so one that runs wild can't swamp it.

### How long an answer can be

An answer can be 40,000 bytes, which is about 10,000 tokens of your AI app's memory. A longer one is replaced with
a short message that starts with `{"error":"response_truncated","truncated":true`. Change the limit with
`UNRAID_MCP_MAX_RESPONSE_BYTES`, or ask for less.

### How big the log gets

The log file is cleared when it reaches 10 MB. See [Logs](mcp/LOGS.md).
