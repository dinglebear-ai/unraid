# What You Need: unraid-mcp

## To run it

### On your computer

| What | Version | Why |
|-------------|---------|---------|
| Python | 3.12+ | The server is written in it. uv can install it for you |
| uv | latest | Installs and runs the server |
| An Unraid server | 7.2+, or an older one with the Unraid Connect plugin | Its GraphQL API. Some actions need a newer version |

### With Docker

| What | Version | Why |
|-------------|---------|---------|
| Docker | 20.10+ | Runs the container |
| Docker Compose | v2+ | Reads `docker-compose.yaml` |

### In CI

| What | Where it comes from | Why |
|-------------|------------|---------|
| Python 3.12 and 3.13 | uv | Build and test |
| uv | `astral-sh/setup-uv` | Dependencies |
| Node | `actions/setup-node` | The mock Unraid API |

## On your Unraid server

- **The API is on**: Settings > Management Access
- **You have an API key**: Settings > Management Access > API Keys
- **The server can reach it**: the computer that runs this server must be able to open Unraid's GraphQL address
- **WebSockets work**: live readings need them, so a proxy in between must let them through

## Python packages

`pyproject.toml` has the allowed versions, and `uv.lock` the exact ones. uv installs them all.

### To run the server

| Package | What it does |
|---------|---------|
| `fastmcp` | The framework the MCP server is built on |
| `mcp` | The official MCP library |
| `httpx` | Sends requests to Unraid's API |
| `websockets` | Keeps live connections to Unraid |
| `uvicorn[standard]`, `starlette` | Serve MCP over HTTP |
| `anyio` | Runs things at the same time |
| `pydantic-core`, `pydantic-settings` | Check settings and input |
| `python-dotenv` | Reads and writes `.env` files |
| `graphql-core` | Checks the queries you give to `subscriptions/test_query` |
| `rich` | Colors in the log |
| `cryptography`, `py-key-value-aio` | Google sign-in: protect and save its tokens |

### To develop it

| Package | What it does |
|---------|---------|
| `pytest`, `pytest-asyncio`, `pytest-cov` | Run the tests and measure coverage |
| `respx` | Stands in for HTTP answers in tests |
| `hypothesis` | Tries odd and random input |
| `ty` | Checks types. It has one exact version, because a new one can find new errors in the same code |
| `ruff` | Finds mistakes and formats the code |
| `build`, `twine` | Build the package and check it |

## Nice to have

| Tool | What for |
|------|---------|
| `just` | The short commands in the `Justfile` |
| `openssl` | Make a bearer token |
| `jq` | Needed by `tests/test_live.sh` and the marketplace check |
| `lefthook` | Checks when you commit |

## See Also

- [TECH.md](TECH.md): why these were chosen
- [../mcp/DEPLOY.md](../mcp/DEPLOY.md): ways to run it
- [../SETUP.md](../SETUP.md): setting it up
