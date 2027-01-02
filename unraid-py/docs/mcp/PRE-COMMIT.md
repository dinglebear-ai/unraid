# Checks Before You Commit

The checks that run on your computer when you commit. A tool called lefthook starts them.

## Code quality tools

### Ruff (mistakes and formatting)

Its settings are in `pyproject.toml`:

```bash
# Look for mistakes
uv run ruff check src/

# Fix what it can
uv run ruff check --fix src/

# Format
uv run ruff format src/

# Only check the format, change nothing
uv run ruff format --check src/
```

**The main settings**:
- Python 3.12
- Lines up to 100 characters
- Rule sets: F, E, W, I, N, D, UP, YTT, B, Q, G, C4, SIM, TCH, PTH, ASYNC, RET, PERF, RUF, S
- Docstrings in Google style
- Fewer rules for `__init__.py` and `tests/`
- Cache: `.cache/.ruff_cache`

### ty (types)

A fast type checker from Astral:

```bash
uv run ty check src/
```

It checks for Python 3.12 and accepts `type: ignore` comments.

## Git hooks (lefthook)

[`lefthook.yml`](../../../lefthook.yml) is at the top of the repo and covers all its parts. Turn it
on once with `lefthook install`. The checks run at the same time, and those for the Python server only when
you commit files they are about:

| Name | What it does |
|---------|--------|
| `diff_check` | `git diff --check --cached`: finds stray spaces and leftover merge marks |
| `env_guard` | `bash unraid-py/scripts/block-env-commits.sh`: stops you from committing a `.env` file |
| `plugin_crlf_guard` | Stops Windows line endings in the Unraid plugins |
| `py_lint` | `just lint` (ruff check) |
| `py_format` | `just fmt` (ruff format) |
| `py_typecheck` | `just typecheck` (ty) |
| `py_yaml` | Reads the `*.yml` and `*.yaml` files you commit, to find mistakes |
| `py_skills` | `just validate-skills` |
| `rs_fmt`, `rs_toml` | The same kind of checks for the Rust server |
| `plg_version_ordering` | Checks that a plugin's version goes up |

> These are **Git** hooks. The plugin's Claude Code hooks (`SessionStart` and
> `ConfigChange`) were removed on 2026-07-27. See
> [../plugin/HOOKS.md](../plugin/HOOKS.md).

## With just

```bash
just lint       # uv run ruff check .
just fmt        # uv run ruff format .
just typecheck  # uv run ty check src/
```

## On GitHub

`ci.yml` runs the same checks, and all 3 must pass:
- `uv run ruff check src/ tests/`
- `uv run ruff format --check src/ tests/`
- `uv run ty check src/`

## See Also

- [CICD.md](CICD.md): the workflows
- [DEV.md](DEV.md): working on the server
- [../GUARDRAILS.md](../GUARDRAILS.md): how the code guards risky actions and keys
