# What `tests/test_live.sh` Checks

This script tests the Python server against a real Unraid server. It starts the server in up to 3 ways,
asks it a lot of questions that only read, and prints what passed. This page says what each part checks.

---

## 1. Overview

| | |
|---|---|
| Script | `tests/test_live.sh` |
| What it tests | `unraid-mcp`, the Python MCP server |
| Ways it connects | HTTP, a Docker container it builds itself, and stdio |
| How | JSON-RPC 2.0 with `curl`. It doesn't need mcporter |
| Tool calls | 52: 50 that only ask for data, and 2 that check the guard on risky actions |
| Does it change Unraid? | It starts, stops, and deletes nothing. `notification/recalculate` makes Unraid count its notifications again |

### What it doesn't do

- It isn't a unit test. It needs a real Unraid server, unless you skip that part with `--skip-tools`.
- It doesn't check the values in an answer. It only checks that the call worked: HTTP 200, and no
  `isError`.
- It doesn't start or stop containers, virtual machines, or the array, because that could
  lose data or stop something you use.

In CI, another check runs first: it compares every request the server can send, also the ones that change
things, with the real server's schema. That way, those are checked without running them.

Some fields are only in newer versions of Unraid, and some parts may be turned off on your server. Those
calls say `SKIP` instead of `FAIL`, and the summary lists them.

---

## 2. What you need

- `curl` and `jq`. Without them, the script stops with code `2`.
- `docker` for Docker mode, and `uv` for stdio mode. Without them, that mode is skipped.

---

## 3. How to run it

### 3.1 Options

```bash
# All 3 ways, one after the other (the default)
./tests/test_live.sh

# Only HTTP. The fastest, but the server must be running already
./tests/test_live.sh --mode http

# Only Docker. Builds the image, starts a container, tests it, and removes the container
./tests/test_live.sh --mode docker

# Only stdio. Starts the server itself
./tests/test_live.sh --mode stdio

# The same as the default
./tests/test_live.sh --mode all

# Another address and token
./tests/test_live.sh --url http://myhost:6970/mcp --token mytoken

# Skip the token tests, when a proxy in front asks people to sign in
./tests/test_live.sh --skip-auth

# Skip the tool calls, when you have no Unraid server at hand
./tests/test_live.sh --skip-tools

# Also print what the server answered
./tests/test_live.sh --verbose
```

### 3.2 Settings

| Variable | Used for | If not set | What it is |
|---|---|---|---|
| `UNRAID_API_URL` | docker, stdio | `http://127.0.0.1:1` (nothing there) | Your server's GraphQL address |
| `UNRAID_API_KEY` | docker, stdio | `ci-fake-key` (not a real key) | Your API key |
| `UNRAID_VERIFY_SSL` | docker | the normal check | Path to a certificate file to trust |
| `UNRAID_MCP_BEARER_TOKEN` or `TOKEN` | http | read from `~/.unraid-mcp/.env` | The server's bearer token |
| `PORT` | http, docker | `6970` | The port |

### 3.3 The token

If you don't give a token, the script looks for `UNRAID_MCP_BEARER_TOKEN=...` in `~/.unraid-mcp/.env`.
If it isn't there either, the token tests are skipped.

### 3.4 How it ends

| Code | Meaning |
|---|---|
| `0` | Everything passed or was skipped |
| `1` | At least one test failed |
| `2` | `curl` or `jq` is missing, or an option isn't right |

---

## 4. The parts

| Part | HTTP | Docker | stdio |
|---|---|---|---|
| Phase 1: addresses that need no token | yes | yes | no |
| Phase 2: the token | yes | yes | no |
| Phase 3: the MCP protocol | yes | yes | a shorter version |
| Phase 4: tool calls | yes | yes | no |
| Phase 4b: the guard on risky actions | yes | yes | no |

---

## 5. Phase 1: addresses that need no token

| Address | Passes when |
|---|---|
| `GET /health` | HTTP 200, and the answer has `"status": "ok"` |
| `GET /.well-known/oauth-protected-resource` | HTTP 200, and `bearer_methods_supported` and `resource` aren't empty |
| `GET /.well-known/oauth-protected-resource/mcp` | HTTP 200 |

The script takes the address from `--url` and leaves out `/mcp` at the end. If the second address fails, its
2 smaller checks are skipped.

---

## 6. Phase 2: the token

Skipped with `--skip-auth`, or when there is no token.

| Request | Passes when |
|---|---|
| `ping` without a token | HTTP 401 |
| `ping` with a wrong token | HTTP 401. The line also shows the error, normally `invalid_token` |
| `initialize` with the right token | Anything but HTTP 401 or 403 |

---

## 7. Phase 3: the MCP protocol

| Request | Passes when |
|---|---|
| `initialize` | HTTP 200, and `serverInfo.name` and `protocolVersion` aren't empty |
| `tools/list` | HTTP 200, and there is a tool called `unraid`. The line shows how many tools there are |
| `ping` | HTTP 200. Anything else counts as skipped, because servers don't have to support it |

When the server sends an `Mcp-Session-Id`, the script sends it back with the next requests. When an answer
comes as a stream, the script reads its first `data:` line.

---

## 8. Phase 4: tool calls

Each test calls the `unraid` tool like this:

```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "method": "tools/call",
  "params": {
    "name": "unraid",
    "arguments": { "action": "docker", "subaction": "list" }
  }
}
```

It passes with HTTP 200 and no `isError`. If it fails, the line shows the start of the error.

| Action | Subactions | Calls |
|---|---|---|
| `health` | check, test_connection, diagnose | 3 |
| `system` | overview, network, array, registration, variables, metrics, network_metrics*, services, display, config, online, owner, settings, server, servers, flash, ups_devices*, network_interfaces* | 18 |
| `array` | parity_status, parity_history | 2 |
| `disk` | shares, disks, log_files | 3 |
| `docker` | list, networks | 2 |
| `vm` | list* | 1 |
| `notification` | overview, list, recalculate | 3 |
| `user` | me | 1 |
| `key` | list | 1 |
| `rclone` | list_remotes, config_form* (with `provider_type` set to `s3`) | 2 |
| `plugin` | list | 1 |
| `customization` | public_theme, sso_enabled, is_initial_setup | 3 |
| `oidc` | providers, public_providers, configuration | 3 |
| `onboarding` | internal_boot_context | 1 |
| `live` | cpu, memory, cpu_telemetry, notifications_overview, network_metrics* | 5 |
| `subscriptions` | test_query* (for `systemMetricsNetwork`) | 1 |
| **Total** | | **50** |

\* Skipped when your Unraid doesn't have the field yet, or has that part turned off.

A pass means that the call worked. It doesn't mean that the answer has useful data in it.

---

## 9. Phase 4b: the guard on risky actions

Actions that can lose data or stop things need a yes. These 2 calls check that `confirm=true` counts as one.
They name nothing that exists, so **nothing is deleted or stopped**:

| Call | Why it does no harm |
|---|---|
| `notification/delete` with `confirm=true` | The notification ID is `test-guard-check-nonexistent` |
| `vm/force_stop` with `confirm=true` | It names no virtual machine |

It fails if the answer says "re-run with confirm", because then the guard didn't accept the yes. Any other
answer with HTTP 200 passes, also one that says the notification doesn't exist.

---

## 10. When tests are skipped

| What | When |
|---|---|
| Phase 2 | `--skip-auth`, or there is no token |
| Phases 4 and 4b | `--skip-tools` |
| Docker mode | `docker` isn't installed |
| stdio mode | `uv` isn't installed |
| `ping` | The server doesn't answer with HTTP 200 |
| Smaller checks | The request they belong to failed |
| The calls with a star in section 8 | Your Unraid doesn't have that field or part |
| Removing the container | It is already gone |

---

## 11. Docker mode

1. **Build**: `docker build -t unraid-mcp-test` in `unraid-py/`. If this fails, Docker mode stops.
2. **Start**: a container called `unraid-mcp-test-<PID>`, with its port on `<PORT>`. It gets these settings:

   | Setting | Value |
   |---|---|
   | `UNRAID_MCP_TRANSPORT` | `streamable-http` |
   | `UNRAID_MCP_BEARER_TOKEN` | `ci-integration-token`, only for this test |
   | `UNRAID_MCP_DISABLE_HTTP_AUTH` | `false`, so the token is checked |
   | `UNRAID_API_URL`, `UNRAID_API_KEY` | Yours, or the stand-ins from section 3.2 |

   If `UNRAID_VERIFY_SSL` is the path to a certificate file, the script copies that file into the container.
3. **Wait**: asks `/health` once a second, up to 30 times. If it never answers, the script prints the last 20
   lines of the container's log, removes it, and stops Docker mode.
4. **Test**: phases 1 to 4b.
5. **Remove the container**, also when tests failed.

---

## 12. stdio mode

The script starts the server with `uv run --directory unraid-py unraid-mcp-server` and
`UNRAID_MCP_TRANSPORT=stdio`. It sends `initialize`, `notifications/initialized`, and `tools/list`, one per line,
and reads the answers. It passes when:

- The first answer has a `serverInfo.name`
- The second one has at least one tool
- One of the tools is `unraid`

It doesn't check a token, because stdio has none, and it doesn't call the tool.

---

## 13. Reading the output

Every test prints one line that ends in `PASS`, `FAIL`, or `SKIP` with the reason. At the end comes a summary:

```
Results: 47 passed  0 failed  3 skipped  (50 total)
```

If tests failed, their names follow. With `--verbose`, you also see what the server answered.

| What failed | Where to look |
|---|---|
| Phase 1 | The server isn't running, or the port is not right |
| Phase 2 | The token isn't checked, or the right one is refused |
| Phase 3 | The server doesn't speak MCP correctly |
| Phase 4 | That action doesn't work. Check the connection to Unraid and what your API key may do |
| Phase 4b | The guard doesn't accept `confirm=true` |

---

## 14. The functions in the script

| Function | What it does |
|---|---|
| `mcp_post METHOD [PARAMS_JSON]` | Sends a JSON-RPC request. Sets `HTTP_STATUS`, `HTTP_BODY`, `MCP_RESULT`, `MCP_ERROR`, and `MCP_SESSION_ID` |
| `http_get URL [extra_curl_args...]` | Sends a GET without a token. Sets `HTTP_STATUS` and `HTTP_BODY` |
| `assert_jq LABEL JSON_INPUT JQ_FILTER` | Passes when the `jq` filter finds something |
| `call_unraid LABEL ACTION SUBACTION [EXTRA_ARGS_JSON]` | Calls the `unraid` tool |
| `call_unraid_optional LABEL ACTION SUBACTION SKIP_REGEX SKIP_REASON [EXTRA_ARGS_JSON]` | The same, but skips when the error matches `SKIP_REGEX` |
| `_guard_bypass_test LABEL ACTION SUBACTION [ARGS_JSON]` | Calls a risky action with `confirm=true` |

---

## 15. What it never runs

On purpose, the script never:

- Starts, stops, restarts, or removes containers or virtual machines
- Starts or stops the array, or changes its disks
- Installs, updates, or removes plugins
- Makes or deletes API keys or rclone remotes
- Changes settings or the look of Unraid
