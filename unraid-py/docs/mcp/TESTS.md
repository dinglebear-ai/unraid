# Testing Guide

The tests that need no Unraid server. For tests against a real one, see [MCPORTER.md](MCPORTER.md).

## Unit Tests

### Running

```bash
# All unit tests, without the slow ones and those that need other services
uv run pytest -m "not slow and not integration"

# One area
uv run pytest tests/test_docker.py

# Stop at the first failure
uv run pytest -x

# With coverage
uv run pytest --cov=unraid_mcp --cov-report=term-missing
```

### Organization

Each part of the server has its own file in `tests/`, for example `tests/test_docker.py` and
`tests/test_notifications.py`. `tests/conftest.py` has what they share. The bigger groups have their
own folder, described below. To see them all, run `ls tests`.

### Patching convention

Patch the request function in the **core module**. Every tool module calls it from there:

```python
# Right
@patch("unraid_mcp.core.client.make_graphql_request")

# Wrong: the tool modules have no such name
@patch("unraid_mcp.tools.unraid.make_graphql_request")
```

The `mock_graphql_request` fixture in `conftest.py` does this for you. Its `make_tool_fn()` helper gives you
the tool as a function you can call.

## Special groups of tests

### Safety tests (`tests/safety/`)

Check that every risky action asks first:

```bash
uv run pytest tests/safety/
```

They check that:
- A risky subaction doesn't run without a yes or `confirm=True`
- An app that can show a question shows it
- An app that can't gets a `ToolError` that tells it to use `confirm=True`

### Schema tests (`tests/schema/`)

Check the GraphQL requests against Unraid's schema:

```bash
uv run pytest tests/schema/
```

They use `graphql-core` to check every query and mutation. They also call the real `unraid` tool, to see
that every request is really sent by some action and subaction, and check that the stand-in's
answers have the right shape. This covers requests that read and requests that change things.

To list every request the server can send, or compare that list with Unraid's schema:

```bash
scripts/list_graphql_operations.py
scripts/list_graphql_operations.py --json
scripts/report_api_parity.py
scripts/report_api_parity.py --json
```

The second command uses the copy of Unraid's schema in this repo. It counts the server's own helper queries
and live readings too. If Unraid has a mutation or subscription that the server doesn't use, the
schema tests fail until you add it, or write down why not. The queries we leave out on purpose are
listed in `src/unraid_mcp/devtools/api_parity.py`.

### HTTP layer tests (`tests/http_layer/`)

Check the HTTP requests and answers, with `respx` in place of Unraid:

```bash
uv run pytest tests/http_layer/
```

### Contract tests (`tests/contract/`)

Check that answers keep their shape:

```bash
uv run pytest tests/contract/
```

### Property tests (`tests/property/`)

Try odd and random input, with Hypothesis:

```bash
uv run pytest tests/property/
```

### Integration tests (`tests/integration/`)

Follow a WebSocket connection from start to end, against a mocked WebSocket:

```bash
uv run pytest tests/integration/
```

### Mock server tests (`tests/mock/`)

Send real requests to a mock Unraid API. They need Node. See [the README there](../../tests/mock/README.md).

## Coverage

Coverage says how much of the code the tests run. The settings are in `pyproject.toml`:

- **Lowest allowed**: 70%, branches included (`fail_under = 70`)
- **Counted**: `src/unraid_mcp/`
- **Not counted**: tests, `__pycache__`, `.venv`, abstract methods, blocks for type checking
- **Reports**: terminal, HTML (`.cache/htmlcov/`), XML (`.cache/coverage.xml`)

```bash
# Make the report
uv run pytest --cov=unraid_mcp --cov-report=html

# Open it
open .cache/htmlcov/index.html
```

## Test markers

| Marker | What it marks |
|--------|-------------|
| `slow` | Tests that take long (skip them with `-m "not slow"`). No test has it now |
| `integration` | The tests in `tests/integration/` |
| `unit` | Fast tests that need nothing else. No test has it now |
| `mockserver` | Tests that need the mock Unraid API |
| `live` | Tests that need a real Unraid server. No test has it now, so use `tests/test_live.sh` |

## Justfile recipes

```bash
just test          # Run all tests
just test-live     # Run the tests marked `live` (none right now)
just test-http     # Call a running server over HTTP
```

## See Also

- [MCPORTER.md](MCPORTER.md): tests against a real server
- [CICD.md](CICD.md): the tests on GitHub
- [SCHEMA.md](SCHEMA.md): the tool's parameters
