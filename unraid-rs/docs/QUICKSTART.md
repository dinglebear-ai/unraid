# Quickstart: build it and make a first call

This is for working on the code. To only use the server, follow [Install](../README.md#install) in the
README. There is nothing to build there.

## What you need

- Rust 1.99.1. The repo picks it by itself, and `rustup show` tells you which one you have.
- An Unraid server with its API turned on
- The address of that API, and a key from **Settings > Management Access > API Keys** in the Unraid web page

## 1. Get the code and build it

```bash
git clone https://github.com/dinglebear-ai/unraid
cd unraid/unraid-rs
cargo build --release
# The program is now target/release/runraid
```

## 2. Tell it about your Unraid

Copy `.env.example` to `~/.unraid/.env` and edit it, or set these in your terminal:

```bash
export UNRAID_API_URL="https://10-1-0-2.<hash>.myunraid.net:31337/graphql"
export UNRAID_API_KEY="your-api-key-here"
export UNRAID_RMCP_HOST=127.0.0.1
export UNRAID_RMCP_PORT=40010
# Optional: allow only some actions, then take some away.
# export UNRAID_RMCP_ENABLED_TOOLS="array,docker,status,help"
# export UNRAID_RMCP_DISABLED_TOOLS="unraid.vm_reset"
```

`UNRAID_RMCP_HOST=127.0.0.1` means that only this computer can reach the server, without a password.
Without it, the server listens on every network and turns away every call until you set a token. See
[Who can use it](../README.md#who-can-use-it).

If your Unraid made its own certificate, the server can't check it. This turns the check off, so only do
it on a network you trust. [Settings](../README.md#your-unraid-server) has a safer way.

```bash
export UNRAID_API_SKIP_TLS_VERIFY=true
```

## 3. Start the server

```bash
# With cargo, while you work on it
cargo run -- serve mcp

# With the program you built
./target/release/runraid serve mcp

# This does the same
./target/release/runraid
```

You should see lines like these:

```
INFO  unraid-rmcp starting  auth=AuthPolicy::LoopbackDev  bind=127.0.0.1:40010
INFO  MCP HTTP server listening  bind=127.0.0.1:40010
```

## 4. Check that it works

```bash
curl -sf http://localhost:40010/health | jq .
```

You want `"status": "ok"` and `"reachable": true`. With `"status": "degraded"`, the server runs but can't
reach Unraid, so check the address and the key.

## 5. Make a first call

```bash
# Ask for the server's name and addresses
curl -s -X POST http://localhost:40010/mcp \
  -H "Content-Type: application/json" \
  -H "Accept: application/json, text/event-stream" \
  -d '{
    "jsonrpc": "2.0",
    "id": 1,
    "method": "tools/call",
    "params": {
      "name": "unraid",
      "arguments": {"action": "server"}
    }
  }' | jq -r '.result.content[0].text' | jq .
```

You get something like this, with a few more lines:

```json
{
  "server": {
    "name": "Tower",
    "status": "ONLINE",
    "lanip": "192.0.2.2",
    "localurl": "http://tower/"
  }
}
```

## Use it in Claude Code

Add this to a file named `.mcp.json` in your project. Claude Code then starts the server by itself:

```json
{
  "mcpServers": {
    "unraid": {
      "command": "/path/to/runraid",
      "args": ["mcp"],
      "env": {
        "UNRAID_API_URL": "https://10-1-0-2.<hash>.myunraid.net:31337/graphql",
        "UNRAID_API_KEY": "your-api-key",
        "RUST_LOG": "warn"
      }
    }
  }
}
```

Then ask Claude: "Use the unraid tool to show me the array status."

## Try it in a terminal

```bash
./target/release/runraid array
./target/release/runraid docker
./target/release/runraid metrics
./target/release/runraid notifications
./target/release/runraid server --json | jq .server.name
```

## Get help

```bash
./target/release/runraid --help
```

Or ask the server for a list of its actions:

```bash
curl -s -X POST http://localhost:40010/mcp \
  -H "Content-Type: application/json" \
  -H "Accept: application/json, text/event-stream" \
  -d '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"unraid","arguments":{"action":"help"}}}' \
  | jq -r '.result.content[0].text' | jq -r .help
```

## Read on

- [README](../README.md): every setting, sign-in, and what it can do
- [Inventory](INVENTORY.md): the full list of actions, commands and settings
- [Architecture](stack/ARCH.md): how the code is laid out
