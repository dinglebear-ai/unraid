---
title: Technology choices
created: 2026-07-25
updated: 2027-01-02
---

# What It Is Built With: unraid-mcp

## Language: Python 3.12

- Type hints like `str | None`
- `asyncio`, for many WebSocket and HTTP requests at the same time
- `importlib.metadata`, to read the installed version

## MCP framework: FastMCP 3

- One way to add tools and resources
- Ready-made layers for logging, errors, and limits
- Runs over HTTP as well as stdio
- Can show a question in the app before a risky action (MCP calls this elicitation)
- Has Google sign-in

## Requests to Unraid: httpx

- Async HTTP
- A time limit that can differ per request
- Can check the certificate, or trust your own one
- Sends every GraphQL query and mutation to Unraid

## Live readings: websockets

- GraphQL over a WebSocket (`graphql-transport-ws`)
- Sends the API key when it connects (`connection_init`)
- Keeps the connections for live readings open

## Serving HTTP: Starlette and Uvicorn

- FastMCP uses them to serve MCP over HTTP
- Our own layers on top check the token and answer `/health` and `/ready`

## Checking input: Pydantic

- FastMCP uses it to check the tool's parameters
- The question before a risky action is a Pydantic model (`_ConfirmAction`)
- `pydantic-settings` reads the settings

## Packages: uv

- Installs dependencies quickly
- `uv.lock` has the exact versions, so everyone gets the same ones
- Development tools are in `[dependency-groups]` in `pyproject.toml`
- `uv build` makes the package
- `uv run` runs scripts and tests

## Building the package: hatchling

- Builds the wheel from `src/unraid_mcp`
- The source package has the code and the tests, but not these docs

## Linting and formatting: ruff

- One fast tool for both
- Lines up to 100 characters, code for Python 3.12
- Docstrings in Google style

## Type checking: ty

- A fast type checker from Astral, instead of mypy or pyright
- Checks for Python 3.12
- Accepts `type: ignore` comments

## Testing

| Tool | What for |
|------|---------|
| pytest | Runs the tests |
| pytest-asyncio | Tests async code |
| pytest-cov | Measures coverage (at least 70%) |
| respx | Stands in for HTTP answers |
| hypothesis | Tries odd and random input |
| graphql-core | Checks the GraphQL queries |

## Container: Docker

- Built in 2 stages: `uv:python3.12-bookworm-slim` builds it, and a smaller `python:3.12` image on Debian bookworm runs it
- Runs as a user without root rights (`mcp:1000`)
- Keeps uv's cache between builds, so they are fast
- Asks `/ready` to see whether the server works
- Only releases make an image, for linux/amd64

## Settings files: python-dotenv

- Reads `.env` files, from the most important place to the least
- Changes one value with `set_key` and keeps your comments

## Log output: rich

- Makes the log easier to read
- Not used in answers to apps, which are plain text or JSON

## See Also

- [ARCH.md](ARCH.md): how the parts fit together
- [PRE-REQS.md](PRE-REQS.md): what you need
