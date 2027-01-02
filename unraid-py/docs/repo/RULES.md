# Coding Rules: unraid-mcp

## Python style

- **Version**: Python 3.12+
- **Type hints**: every function signature must have them
- **Docstrings**: Google style
- **Line length**: 100 characters (Ruff's formatter takes care of it)
- **Imports**: sorted, with `unraid_mcp` as our own package
- **Async**: every tool handler and GraphQL call is `async`

## Ruff rules

Rule sets that are on: F, E, W, I, N, D, UP, YTT, B, Q, G, C4, SIM, TCH, PTH, ASYNC, RET, PERF, RUF, S (security).

Turned off:
- `E501`: line length (the formatter does it)
- `B008`: function calls as default values
- `C901`: functions that are too complex
- `D100`-`D105`, `D107`: missing docstrings
- `D203`/`D213`: docstring spacing rules that clash with others

Turned off in some files:
- `__init__.py`: F401 (unused imports), D104 (missing docstring)
- `tests/`: D (docstrings), S101 (assert), S105-S107 (passwords in code), S603/S607 (starting programs), PLR2004, N815 (camelCase, for names from GraphQL)

## Architecture rules

### Where code goes

- Each area has a private module: `_docker.py`, `_vm.py`, and so on
- Only `unraid.py` registers the tool
- Each area's module has a dict of queries, a dict of mutations and a set of risky subactions if it needs them, and a handler function

### Mutations first

A mutation (a request that changes something) MUST return before the lookup in the query dict. This is the most common mistake. It causes a `KeyError` when the server runs.

### Imports

- `from ..config import settings as _settings`, never `import settings`
- `from ..core import client as _client`, so names don't clash
- `from ..core.exceptions import ToolError, tool_error_handler`, always use these for errors

### Modules that import each other

`middleware_refs.py` keeps `server.py` (which imports `tools/unraid.py`) and `health/diagnose` (which needs the error counts) from importing each other.

## Test rules

- Patch the request function in the core module: `unraid_mcp.core.client.make_graphql_request`. The `mock_graphql_request` fixture does it for you
- Never patch a tool module for this. It has no such name
- Use the `make_tool_fn()` helper in `conftest.py`
- Mark slow tests with `@pytest.mark.slow`
- Mark integration tests with `@pytest.mark.integration`
- Tests may use camelCase for fields that copy GraphQL names

## Security rules

- Never commit keys or passwords
- Never log secrets, not even at DEBUG level
- Always use `redact_sensitive()` for debug output
- Risky actions MUST use `gate_destructive_action()`
- Files with keys MUST have mode 600, and their folders mode 700
- Bearer tokens MUST be removed from `os.environ` after startup

## Version rules

- **Never change a version by hand.** release-please does it from the Conventional Commits
- Use Conventional Commit messages (`fix:` → patch, `feat:` → minor, `feat!:` → major)
- release-please keeps all version files the same and writes the `CHANGELOG.md` entry
- Merge the release pull request to create the `vX.Y.Z` tag and start publishing

## See Also

- [../mcp/PATTERNS.md](../mcp/PATTERNS.md): how the code is written
- [../mcp/PRE-COMMIT.md](../mcp/PRE-COMMIT.md): the checks when you commit
- [../GUARDRAILS.md](../GUARDRAILS.md): security rules
