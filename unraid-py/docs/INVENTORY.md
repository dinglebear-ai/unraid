# Component Inventory: unraid-mcp

Everything the Python server and its plugin are made of.

See [API data limitations](../../docs/API_LIMITATIONS.md) for what `system/array` can
and can't say about a disk, and for the read and write counters that Unraid's API gets wrong.

## MCP tools

| Tool | Type | Module | Description |
| --- | --- | --- | --- |
| `unraid` | The only tool | `tools/unraid.py` | You pick an action and a subaction: 19 actions, 179 subactions. The `help` action gives the reference in Markdown. The `subscriptions` action (`subscriptions/diagnostics.py`) helps when live readings don't work. |

## MCP resources

| URI | Source | Description |
| --- | --- | --- |
| `unraid://logs/stream` | `logFileSubscription` | New lines of a log file |
| `unraid://live/cpu` | `cpu` subscription | How busy the processor is |
| `unraid://live/memory` | `memory` subscription | Memory in use |
| `unraid://live/cpu_telemetry` | `cpu_telemetry` subscription | Processor power and temperature |
| `unraid://live/array_state` | `array_state` subscription | Array state changes |
| `unraid://live/parity_progress` | `parity_progress` subscription | Parity check progress |
| `unraid://live/ups_status` | `ups_status` subscription | UPS battery and power |
| `unraid://live/notifications_overview` | `notifications_overview` subscription | Notification counts |
| `unraid://live/notifications_warnings` | `notifications_warnings` subscription | Open warnings and alerts |
| `unraid://live/owner` | `owner` subscription | Server owner info |
| `unraid://live/server_status` | `server_status` subscription | Whether the server is up and connected |
| `unraid://live/display` | `display` subscription | Display settings |
| `unraid://live/docker_container_stats` | `docker_container_stats` subscription | What each container uses |
| `unraid://live/temperature` | `temperature` subscription | Temperature sensors |
| `unraid://live/network_metrics` | `network_metrics` subscription | Network traffic |

## Action domains

| Action | Subactions | Module | Any risky ones? |
| --- | --- | --- | --- |
| `system` | 25 | `tools/_system.py` | No |
| `health` | 4 | `tools/_health.py` (+ handler in `tools/unraid.py`) | No |
| `array` | 14 | `tools/_array.py` | Yes (3) |
| `disk` | 6 | `tools/_disk.py` | Yes (1) |
| `docker` | 27 | `tools/_docker.py` | Yes (3) |
| `vm` | 9 | `tools/_vm.py` | Yes (2) |
| `notification` | 13 | `tools/_notification.py` | Yes (2) |
| `key` | 13 | `tools/_key.py` | Yes (1) |
| `plugin` | 8 | `tools/_plugin.py` | Yes (3) |
| `rclone` | 4 | `tools/_rclone.py` | Yes (1) |
| `setting` | 6 | `tools/_setting.py` | Yes (3) |
| `connect` | 8 | `tools/_connect.py` | Yes (5) |
| `customization` | 6 | `tools/_customization.py` | No |
| `oidc` | 5 | `tools/_oidc.py` | No |
| `onboarding` | 11 | `tools/_onboarding.py` | Yes (2) |
| `user` | 1 | `tools/_user.py` | No |
| `live` | 17 | `tools/_live.py` | No |
| `subscriptions` | 2 | `subscriptions/diagnostics.py` | No |
| `help` | 0 | `tools/unraid.py` | No |

## Middleware chain

| Layer | Class | Purpose |
| --- | --- | --- |
| 1 (outermost) | `LoggingMiddleware` | Logs every tool call and resource read, and how long it took |
| 2 | `ErrorHandlingMiddleware` | Turns errors nobody caught into MCP errors |
| 3 | `SlidingWindowRateLimitingMiddleware` | Allows 540 requests a minute from apps. The limit that protects Unraid is another one, in `core/client.py` |
| 4 (innermost) | `StructuredResponseLimitingMiddleware` | Replaces an answer that is too big (over 40 KB, or `UNRAID_MCP_MAX_RESPONSE_BYTES`) with a short JSON note that says so |

## ASGI middleware

These layers only run over HTTP. With Google sign-in, FastMCP's own provider takes the place of the last two.

| Layer | Class | Purpose |
| --- | --- | --- |
| 1 (outermost) | `HealthMiddleware` | `GET /health` answers without a token |
| 2 | `ReadinessMiddleware` | `GET /ready` says whether Unraid answers |
| 3 | `WellKnownMiddleware` | Tells apps how to sign in (RFC 9728) |
| 4 (innermost) | `BearerAuthMiddleware` | Checks the bearer token (RFC 6750) |

## Plugin manifests

| File | Client | Transport |
| --- | --- | --- |
| `agents/unraid-py/.claude-plugin/plugin.json` | Claude Code | stdio (`uvx unraid-mcp`, in `.mcp.json`) |
| `agents/unraid-py/.codex-plugin/plugin.json` | Codex CLI | stdio (`uvx unraid-mcp`) |
| `gemini-extension.json` | Gemini CLI | stdio (`uvx unraid-mcp`) |
| `server.json` | MCP Registry (`ai.dinglebear/unraid-mcp`) | stdio (PyPI package) |

## Skills

| Path | Name | Description |
| --- | --- | --- |
| `agents/unraid-py/skills/unraid/SKILL.md` | unraid | Teaches an AI app every action and subaction, and common tasks |

## scripts/

| Path | Language | Description |
| --- | --- | --- |
| `scripts/block-env-commits.sh` | Bash | Git hook that stops you from committing a `.env` file by accident |
| `scripts/check-version-sync.sh` | Bash | Check that `pyproject.toml` and the manifests have the same version |
| `scripts/validate-marketplace.sh` | Bash | Check the Claude Code marketplace and plugin files |
| `scripts/generate_unraid_api_reference.py` | Python | Write the GraphQL API reference from a real Unraid server |
| `scripts/list_graphql_operations.py` | Python | List every GraphQL request the server can send |
| `scripts/report_api_parity.py` | Python | Compare that list with Unraid's schema |
| `scripts/readiness_mock.py` | Python | Small stand-in for Unraid that the image check uses |
| `scripts/smoke-stdio.sh` | Bash | Start the server over stdio and list its tools |
| `agents/unraid-py/scripts/plugin-setup.sh` | Bash | Left from the removed hooks: saves the plugin form's values to `~/.unraid-mcp/.env` with `uvx unraid-mcp setup plugin-hook` |

## Hooks

**None.** The plugin's `SessionStart` and `ConfigChange` hooks and the
`agents/unraid-py/hooks/` folder were removed on 2026-07-27. Neither plugin manifest
has a `"hooks"` key. See [plugin/HOOKS.md](plugin/HOOKS.md).

## CI/CD workflows

| Workflow | Trigger | Jobs |
| --- | --- | --- |
| `ci.yml` | Push or pull request to main, and weekly | lint, typecheck, test, integration and mock roundtrip, version-sync, audit, package-artifact. Weekly or by hand: mcp-integration against a real server |
| `release-please.yml` | Push to main | Keeps the release pull request up to date. Once merged, tags it and makes the GitHub release |
| `docker-publish.yml` | A published release | Builds, scans and publishes the `linux/amd64` image, tries it, then moves the version tags and `latest` |
| `publish-pypi.yml` | A published release | Builds once, publishes to PyPI and the GitHub release, and checks that every channel agrees |
| `mcp-registry.yml` | A published release, or by hand | Publishes the MCP Registry entry |
| `schema-drift.yml` | Daily | Looks for changes in Unraid's schema |
| `release-liveness.yml` | Daily | Warns when release-please has stopped working |

## Test suites

| Folder | What it tests | More |
| --- | --- | --- |
| `tests/` (top folder) | Each action and part on its own | unit tests |
| `tests/safety/` | Risky actions stop without a yes | |
| `tests/schema/` | GraphQL requests fit Unraid's schema | |
| `tests/http_layer/` | HTTP requests and answers | uses `respx` |
| `tests/integration/` | WebSocket connections from start to end | slow |
| `tests/contract/` | The shape of answers | |
| `tests/property/` | Odd and random input | uses Hypothesis |
| `tests/mock/` | Real round trips to a mock Unraid API | needs Node |
