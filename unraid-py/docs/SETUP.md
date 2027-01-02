# Set up the Python server

Pick one way, then [check that it works](#check-that-it-works).

| If you want | Use |
|---|---|
| Claude Code or Codex on your computer | [The plugin](#the-plugin). This is the easiest |
| Another app on your computer, or a quick try | [`uvx`](#start-it-with-uvx) |
| One server that stays on, for several apps | [Docker](#run-it-in-docker) |
| To change the code | [From source](#from-source) |

## Before you start

- **Your server's API address.** It is the address of your Unraid web page with `/graphql` at the end, such as
  `https://tower.local/graphql`. Keep the port if there is one, such as
  `https://10-1-0-2.xxx.myunraid.net:31337/graphql`.
- **An API key.** Create one in the Unraid web page under **Settings > Management Access > API Keys**.
- **[`uv`](https://docs.astral.sh/uv/)**, unless you use Docker. The server needs Python 3.12 or newer, and `uv`
  gets that for you.

## The plugin

In Claude Code:

```bash
/plugin marketplace add dinglebear-ai/unraid
/plugin install unraid-mcp@unraid-mcp
```

Fill in the form:

- **Unraid GraphQL API URL**: your API address, with `/graphql`
- **Unraid API Key**: your key

Leave the two certificate fields alone unless you get [a certificate error](#a-certificate-error).

The plugin passes the form to the server each time it starts. It doesn't save it to a file.

For Codex, see the [README](../README.md#codex).

## Start it with `uvx`

Save your address and key [in a file](../README.md#keep-your-settings-in-a-file), then:

```bash
uvx unraid-mcp
```

This starts it on `http://127.0.0.1:6970/mcp` for apps that connect over the network. Most apps on your computer
start the server themselves instead. [Connect your app](mcp/CONNECT.md) shows both.

You can also install it with `pip install unraid-mcp` and start it with `unraid-mcp-server`.

## From source

```bash
git clone https://github.com/dinglebear-ai/unraid.git
cd unraid/unraid-py
mkdir -p ~/.unraid-mcp
[ -e ~/.unraid-mcp/.env ] || cp .env.example ~/.unraid-mcp/.env   # keeps a file you already have
chmod 700 ~/.unraid-mcp
chmod 600 ~/.unraid-mcp/.env
```

Edit `~/.unraid-mcp/.env`:

- Set `UNRAID_API_URL`, with `/graphql` at the end, and `UNRAID_API_KEY`.
- Replace `your_bearer_token` with a token of your own, from `openssl rand -hex 32`. Everyone who reads this repo
  knows the example.
- `UNRAID_MCP_HOST=0.0.0.0` in that file lets other computers on your network connect. Change it to `127.0.0.1` if
  only this computer should.

Then install and start it:

```bash
uv sync
uv run unraid-mcp-server
```

## Run it in Docker

See [Run it in Docker](mcp/DEPLOY.md).

## Check that it works

Ask your app to run these:

```python
# Can it reach Unraid with your key?
unraid(action="health", subaction="test_connection")

# Is everything fine?
unraid(action="health", subaction="check")

# What is this server?
unraid(action="system", subaction="overview")
```

If the server runs on its own, this shows that it is up:

```bash
curl http://localhost:6970/health
```

It answers `{"status":"ok"}`. That only means the server itself runs. `curl http://localhost:6970/ready`, from the
same computer, also checks that Unraid answers.

## When it doesn't work

### The address or key is missing

Run `unraid(action="health", subaction="setup")`. It says what is set and names the file it reads.

- With the Claude Code plugin, fill in the two fields in the plugin's form.
- Otherwise, put `UNRAID_API_URL` and `UNRAID_API_KEY` in `~/.unraid-mcp/.env`.

Then restart the server.

### It can't connect to Unraid

- Open the address from `UNRAID_API_URL` in a browser on the computer that runs the server. If that fails, the
  address is wrong or the network blocks it.
- Check that Unraid's API is turned on under **Settings > Management Access**.

### `Unraid API returned HTTP 405`

Or another HTTP error, right away. Check that `UNRAID_API_URL` ends in `/graphql`. The server uses the address
exactly as you give it.

### A certificate error

Unraid may use a certificate it made itself. Save it as a `.pem` file and tell the server to trust it, in
`~/.unraid-mcp/.env`, or put the path in the Claude Code plugin's **Verify TLS certificate** field:

```bash
UNRAID_VERIFY_SSL=/home/you/.unraid-mcp/unraid.pem
```

Up to version 2.11.0 this only worked with a path in lowercase letters.

You can also turn the check off, with `UNRAID_VERIFY_SSL=false` and `UNRAID_ALLOW_INSECURE_TLS=true`. In the
plugin's form, those are `false` in the first field and a tick at **Allow insecure TLS**. It takes both,
because this is a real risk: your API key then goes to a server nobody has checked, both for normal requests and
for live readings, and someone on your network could capture it. Only do this on a network you fully trust.

### `401 Unauthorized`

The app sent no token, or the wrong one. The server makes a token the first time it starts on the network and
saves it as `UNRAID_MCP_BEARER_TOKEN` in `~/.unraid-mcp/.env`. Put that in your app as
`Authorization: Bearer your-token`.

### The app starts the server but shows no tools

Set `UNRAID_MCP_TRANSPORT=stdio` in the app's settings for this server.

## More

- [All settings](mcp/ENV.md)
- [Who can use it](AUTHENTICATION.md)
