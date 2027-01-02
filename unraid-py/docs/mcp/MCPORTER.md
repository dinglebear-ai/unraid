# Live Smoke Testing

These tests run against a real Unraid server. There are 2: one that only reads, and one for actions
that lose data or stop things.

## The one that only reads

[`tests/test_live.sh`](../../tests/test_live.sh) talks to the MCP server with JSON-RPC over HTTP, in
Docker, or over stdio. It doesn't change anything on Unraid, and it doesn't need mcporter.

```bash
./tests/test_live.sh
./tests/test_live.sh --mode http
./tests/test_live.sh --mode docker
./tests/test_live.sh --mode stdio
./tests/test_live.sh --mode http --skip-auth
./tests/test_live.sh --mode http --url https://unraid.example.internal/mcp --skip-auth
```

It calls subactions that only read, in every area. To notice changes in Unraid's API, it also tries:

- `system/network_interfaces`
- `onboarding/internal_boot_context`
- `live/network_metrics`
- `subscriptions/test_query` for `systemMetricsNetwork`

Some of these say `SKIP` when your Unraid doesn't have the newer field yet, or has nothing to show for
it. The summary lists every skip, so you can see what wasn't tested. A skip doesn't make the run fail.

[`tests/TEST_COVERAGE.md`](../../tests/TEST_COVERAGE.md) describes every part and what it checks.

## The one for risky actions

[`tests/mcporter/test-destructive.sh`](../../tests/mcporter/test-destructive.sh) tests actions that lose
data or stop things. It uses mcporter, a command-line tool that calls MCP servers. Without
`--confirm` it only shows what it would do.

```bash
./tests/mcporter/test-destructive.sh
./tests/mcporter/test-destructive.sh --confirm
```

Where it can, it makes something and then deletes that. It skips actions that would affect the whole
server. Each call starts `uv run unraid-mcp-server` over stdio.

## The list of requests

Before you add or change a live test, compare it with what the server can send and with
Unraid's schema:

```bash
scripts/list_graphql_operations.py
scripts/list_graphql_operations.py --json
scripts/report_api_parity.py
scripts/report_api_parity.py --json
```

The list comes from the same queries and mutations that the schema tests use.

## In CI

The `mcp-integration` job in `ci.yml` runs `tests/test_live.sh` once a week, or when you start
it by hand. It needs a runner that can reach an Unraid server. It doesn't run on pull requests.

## See Also

- [TESTS.md](TESTS.md): the tests that need no server
- [CICD.md](CICD.md): the workflows
- [../../tests/mcporter/README.md](../../tests/mcporter/README.md): more on the risky actions
