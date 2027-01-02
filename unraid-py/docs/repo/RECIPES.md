# Justfile Recipes: unraid-mcp

Short commands for development. Run them in `unraid-py/`. You need [just](https://just.systems).

## Development

| Recipe | Command | Description |
|--------|---------|-------------|
| `just dev` | `uv run python -m unraid_mcp` | Start the server |
| `just test` | `uv run pytest tests/ -v` | Run all tests |
| `just lint` | `uv run ruff check .` | Look for mistakes |
| `just fmt` | `uv run ruff format .` | Format code |
| `just typecheck` | `uv run ty check src/` | Check types |
| `just validate-skills` | Check `../agents/unraid-py/skills/*/SKILL.md` | Check that the skill file is there and not empty |
| `just validate-marketplace` | `bash scripts/validate-marketplace.sh` | Check the marketplace and plugin files |

## Docker Compose

| Recipe | Command | Description |
|--------|---------|-------------|
| `just build` | `docker build -t unraid-mcp .` | Build the Docker image |
| `just up` | `docker compose up -d` | Start the container |
| `just down` | `docker compose down` | Stop it |
| `just restart` | `docker compose restart` | Restart it |
| `just logs` | `docker compose logs -f` | Follow its logs |
| `just health` | `curl /health` | Ask whether the server is running |

## Live Testing

| Recipe | Command | Description |
|--------|---------|-------------|
| `just test-live` | `pytest -m live` | Run tests marked `live` (none right now) |
| `just test-http` | `bash tests/test_live.sh --mode http` | Test a running server over HTTP, with its token |
| `just test-http-no-auth` | `bash tests/test_live.sh --mode http --skip-auth` | The same without a token |
| `just test-http-remote <url>` | `bash tests/test_live.sh --mode http --url <url> --skip-auth` | The same for a server at another address |

## Setup

| Recipe | Command | Description |
|--------|---------|-------------|
| `just setup` | Copy `.env.example` to `.env` | Make a settings file in this folder, unless there is one |
| `just gen-token` | `secrets.token_urlsafe(32)` | Make a bearer token |

## Quality Gates

| Recipe | Command | Description |
|--------|---------|-------------|
| `just check-contract` | 3 scripts | Check the versions, that no `.env` file gets committed, and the marketplace files |

## Cleanup

| Recipe | Command | Description |
|--------|---------|-------------|
| `just clean` | Delete what builds and tests left behind | `dist/`, `__pycache__`, `.pytest_cache`, `.coverage`, and more |

## Publishing

| Recipe | Command | Description |
|--------|---------|-------------|
| `just publish` | Prints how a release is made | release-please makes the releases |

Don't change versions by hand. Merge changes into `main` with Conventional Commit
messages. release-please then opens a pull request that changes every version file and
`CHANGELOG.md`. When you merge that, it creates the `vX.Y.Z` tag, and publishing to PyPI, Docker, and the
MCP Registry starts. See [../mcp/PUBLISH.md](../mcp/PUBLISH.md).

## See Also

- [../mcp/DEV.md](../mcp/DEV.md): working on the server
- [SCRIPTS.md](SCRIPTS.md): the scripts behind these commands
