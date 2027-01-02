# A Stand-In for Unraid's API

A small JavaScript server that answers like Unraid's GraphQL API, without an Unraid server. It makes its
answers from Unraid's schema (`docs/unraid/UNRAID-SCHEMA.graphql`) with
[`@graphql-tools/mock`](https://the-guild.dev/graphql/tools/docs/mocking)
(`addMocksToSchema`) and [graphql-yoga](https://the-guild.dev/graphql/yoga-server).

The Python tests point the **real** Unraid client at it, so a whole request and its answer
run **without an Unraid server**:

- `test_mock_roundtrip.py`: queries and mutations over HTTP
- `test_mock_subscriptions.py`: `live` readings over a WebSocket

The answers come *from the schema*. So if Unraid renames a field, a test fails, instead of passing
with an old, made-up answer. That happened before, when `isInitialSetup` became `isFreshInstall`.

**HTTP and WebSockets use the same `/graphql` address.** graphql-yoga answers over HTTP, and
graphql-ws sends live readings with `graphql-transport-ws`, which the Python server
uses too. Each live reading sends a few made-up events. `MOCK_TICKS` says how many, and `MOCK_TICK_MS` how
far apart.

## Set it up once

You need Node. After this, the tests need no internet.

```bash
npm --prefix tests/mock install
```

## Run

```bash
# The tests (they are skipped if you didn't do the setup)
uv run pytest tests/mock -m mockserver

# Or only the stand-in, to try something against it
MOCK_PORT=9002 npm --prefix tests/mock start
#   It is at http://127.0.0.1:9002/graphql. Open that in a browser to write queries
```

The tests start it on a free port (`tests/mock/conftest.py`), and put
`settings.UNRAID_API_URL` and `UNRAID_API_KEY` back afterward.

## Ways the tests stand in for Unraid

| What they check | With | Where |
|-------|------|-------|
| The logic of an action, and its values | `unittest.mock` in place of `make_graphql_request` | most `tests/*.py` |
| HTTP errors, time limits, status codes | `respx` | `tests/http_layer/` |
| That queries fit Unraid's schema | `graphql-core` (`validate`) | `tests/schema/` |
| **A whole request and its answer** | **this stand-in** | `tests/mock/` |

## Good to know

- **Queries, mutations, and live readings** all work. A live reading sends `MOCK_TICKS` events (3 unless you
  change it), so you can test one reading as well as collecting several.
- **The values are made up** and always the same (see `mock-server.mjs`). Use this to check that requests
  work and fit the schema. Use the other tests to check values.
- **Interfaces and unions** need a `__resolveType`, so the tests only ask for plain
  types. Add resolvers to `mock-server.mjs` if you need more.
- **In CI**, the "Integration & Mock Roundtrip" job in `ci.yml` does the setup and runs these tests.
