# Tests against a Real Unraid Server

2 scripts test the MCP server against a real Unraid server. One only reads. The other tests actions that lose
data, and only runs them when you say so.

---

## The list of requests

Before you add or change a test, print the list of every GraphQL request the server can send. It
comes from the same queries and mutations that the schema tests use, so it has **all** of them, also the
server's own helper queries and the live readings:

```bash
scripts/list_graphql_operations.py
scripts/list_graphql_operations.py --json
```

To compare that list with Unraid's schema:

```bash
scripts/report_api_parity.py
scripts/report_api_parity.py --json
```

Use this list in tests, or check them against it. Don't keep a list of actions by hand.

---

## The one that only reads: `tests/test_live.sh`

[`tests/test_live.sh`](../test_live.sh) tests the server over HTTP, in Docker, or over stdio. It took the place of
the older `test-http.sh` and `test-tools.sh`. It needs `curl` and `jq`, and no mcporter.

```bash
# All 3 ways (the default)
./tests/test_live.sh

# HTTP, against a server that is running (finds the token in ~/.unraid-mcp/.env)
./tests/test_live.sh --mode http

# HTTP, when a proxy asks people to sign in
./tests/test_live.sh --mode http --skip-auth

# HTTP, with a token you give
./tests/test_live.sh --mode http --url http://localhost:6970/mcp --token <tok>

# HTTP, a server on another address
./tests/test_live.sh --mode http --url https://unraid.example.internal/mcp --skip-auth

# Docker (builds the image, starts a container, tests it, removes the container)
./tests/test_live.sh --mode docker

# stdio (starts the server itself)
./tests/test_live.sh --mode stdio

# Without the calls that need Unraid, and with the answers printed
./tests/test_live.sh --mode http --skip-tools --verbose
```

There are short commands for some of them: `just test-http` is `--mode http`,
`just test-http-no-auth` is `--mode http --skip-auth`, and
`just test-http-remote <url>` is `--mode http --url <url> --skip-auth`.

### Options

| Option | What it does |
|---|---|
| `--mode http\|docker\|stdio\|all` | How to connect (default: `all`) |
| `--url URL` | The server's MCP address for `http` mode (default: `http://localhost:6970/mcp`) |
| `--token TOK` | The bearer token (found in `~/.unraid-mcp/.env` if you leave it out) |
| `--skip-auth` | Skip the token tests, when something in front of the server handles sign-in |
| `--skip-tools` | Skip the tool calls, so you need no Unraid server |
| `--verbose` | Print what the server answers |

### What it tests

| Part | Tests |
|---|---|
| **1. No token needed** | `/health`, `/.well-known/oauth-protected-resource`, and `/.well-known/oauth-protected-resource/mcp` |
| **2. Token** | No token and a wrong token are refused, the right one is accepted |
| **3. MCP** | `initialize`, `tools/list` (with the `unraid` tool), and `ping` |
| **4. Tool calls** | Subactions that only read, in every area |
| **4b. Guard** | `confirm=True` counts as a yes for `notification/delete` and `vm/force_stop` |

`stdio` mode only checks `initialize` and `tools/list`.

[TEST_COVERAGE.md](../TEST_COVERAGE.md) has the details.

---

## The one for risky actions: `test-destructive.sh`

`tests/test_live.sh` never deletes or stops anything. [`test-destructive.sh`](./test-destructive.sh) is for the actions
that do. It calls the server over stdio, and starts `uv run unraid-mcp-server` for each
call, so no server has to be running.

```bash
# Only show what it would do (the default)
./tests/mcporter/test-destructive.sh

# Really run the tests
./tests/mcporter/test-destructive.sh --confirm
```

It only runs something with `--confirm`. Then it runs 2 tests, `notifications: delete` and
`keys: delete`. Each makes its own notification or key first and deletes that one. It always skips every other
risky action, because they affect the whole server or need something set up first. You need
`mcporter`, `uv`, and `python3`.

Every risky action needs `confirm=True` in the call. No setting can turn that off.

### How to test them safely

| Way | When |
|----------|-------------|
| **Make one, then delete it** | You can make the thing yourself (keys, notifications, rclone remotes, docker folders) |
| **Save the same values again** | The action changes settings, and the same values change nothing (`update_ssh`) |
| **A remote only for tests** | The action needs a place to copy to (`flash_backup`) |
| **A virtual machine only for tests** | The action stops one (`force_stop`, `reset`) |
| **Only with a mock** | It affects the whole server (`update_all`, `reset_template_mappings`, `setup_remote_access`, `configure_ups`) |
| **Only on a spare server** | Use a second Unraid server, never the one you depend on |

The exact commands are in [`docs/DESTRUCTIVE_ACTIONS.md`](../../docs/DESTRUCTIVE_ACTIONS.md).

---

## What you need

```bash
# mcporter, for test-destructive.sh
npm install -g mcporter

# uv, for stdio mode and test-destructive.sh
curl -LsSf https://astral.sh/uv/install.sh | sh

# Python 3.12 or newer, for test-destructive.sh
python3 --version
```

---

## Cleaning up

There is nothing to clean up. The servers that `test-destructive.sh` starts stop after each call, and Docker mode
removes its container. The image `unraid-mcp-test` stays.
