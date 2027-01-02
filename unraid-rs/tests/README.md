# Tests: unraid-rmcp

## Overview

These tests need no Unraid server. Some use a service that answers nothing. Others
start a stand-in for Unraid's GraphQL API and send requests through the real
server code.

The stand-in covers every action the server has:

- every action that reads runs in every scenario
- every action that changes something runs in every scenario
- changes only change made-up answers and never reach a real server
- every query, mutation, and made-up answer is checked against Unraid's schema

Run them all:
```bash
just test       # cargo nextest run
# or
cargo test
```

## Sign-in and the MCP protocol

### `tests/auth_modes.rs`

Who gets in, in each of the 3 `AuthPolicy` modes: Google sign-in, a token, and only this computer. For example:

- `well_known_returns_200_when_oauth_mounted`: the sign-in details are there with Google sign-in
- `well_known_returns_404_when_bearer_only`: they aren't there with only a token
- `health_returns_200_in_all_modes`: `/health` never needs a password
- `mcp_without_credentials_returns_401_when_mounted`: `/mcp` refuses a request without one
- `mcp_without_credentials_succeeds_when_loopback_dev`: when only this computer can connect, it needs none

It also tests how the server asks for a yes before a risky action.

### `tests/oauth_flow.rs`

Google sign-in tokens, with real RS256 keys made for the test. You need no Google account. For example:

- `valid_jwt_with_read_scope_allows_status`: a token with `unraid:read` may read
- `valid_jwt_with_admin_scope_satisfies_read`: so may one with `unraid:admin`
- `expired_jwt_returns_401`: a token that is too old is refused
- `jwt_with_wrong_issuer_returns_401`: so is one from another server
- `jwt_with_empty_scope_is_denied_at_scope_check`: a token without any scope may do nothing

### `tests/confirmations.rs`

Risky actions ask for a yes, and API keys stay secret.

### `tests/host_filter.rs`

Which host names and web pages the server answers.

### `tests/rmcp_compat.rs`

That the MCP library answers as JSON or as a stream when it should.

### `tests/spike_rmcp_extensions.rs`

That a tool can see who signed in.

### `tests/stdio_mcp.rs`

Starts `runraid mcp` as an app would, lists its tools, and calls them.

## Actions

### `tests/scenarios.rs`

Runs every action in every scenario (`healthy`, `degraded`, `parity-running`, and
`disk-failing`) through the real server code. The main test is
`every_read_and_write_action_dispatches_in_every_mock_scenario`.

### `tests/dispatch.rs`

The error messages for an action or parameter that isn't right.

### `tests/upstream.rs`

What happens when Unraid answers slowly, with an error, or not at all.

### `tests/paginate.rs`

Long lists, split into pages.

### Single features

| File | What it tests |
| --- | --- |
| `app_search.rs` | Searching for apps, in a small copy of the app list |
| `docker_restart.rs` | Restarting a container, and the disk requests that Unraid ignores |
| `health_check.rs` | The health check, in every scenario and with small changes to them |
| `history.rs` | The saved readings and the log of changes |
| `host_helper.rs` | Who can reach the host helper |
| `several_servers.rs` | One install with several Unraid servers. A change only reaches the server it names |
| `upgrade_check.rs` | Whether it's safe to update Unraid, with its release list and the app list served locally |

## Unraid's schema

### `tests/schema_contract.rs`

Checks every query and mutation against `schema/unraid-schema.graphql`, and
that the made-up answers have the right fields and values.

### `tests/live_schema_contract.rs`

Checks that everything in Unraid's published schema is also, unchanged, in
`schema/live-introspection.json`, which was saved from a real Unraid server. That one may have more,
because plugins can add to it. To save it again or compare it, run
`just schema-live-capture` and `just schema-live-diff`. Both
need `UNRAID_API_URL` and `UNRAID_API_KEY`. The daily schema-drift
workflow compares them too, when the repo has secrets with those
names.

### `tests/cynic_spike.rs`

That queries written as Rust types give the same answer as queries written as text.

## The program

### `tests/real_binary.rs`

Runs the real `runraid` program from the outside, against a stand-in.

### `tests/cli_help.rs`

`--help` and `--version`.

### `tests/setup_contract.rs`

`runraid setup` and the files it writes.

## Against a real server

### `tests/mcporter/test-tools.sh`

Calls the `unraid` tool of a server that is running, with mcporter. Run it with `just test-mcporter`.

## Helpers for tests

`src/lib.rs` has a `testing` module, only with `feature = "test-support"`:

- `testing::loopback_state()`: an `AppState` for only this computer (`AuthPolicy::LoopbackDev`), with a service that answers nothing
- `testing::bearer_state(token)`: an `AppState` with a token
- `testing::oauth_state(data_dir)`: an `AppState` with the whole Google sign-in (a real RS256 key and a temporary SQLite database)
- `testing::build_auth_state(data_dir)`: an `AuthState` for your own setup

Tests without a stand-in point at `http://localhost:1/graphql` with a made-up API key.
The others start a small HTTP server on a free port, with the answers in
`tests/fixtures/scenarios/*.json`.
