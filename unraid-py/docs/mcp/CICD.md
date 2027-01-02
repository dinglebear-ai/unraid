# Python CI and release workflows

The workflows are in `.github/workflows/` at the **top of the repo**, not in `unraid-py/`. When this page
and a workflow file differ about when it runs, its jobs, its secrets, or what stops a release, the
file is right. See the [shared development guide](../../../docs/DEVELOPMENT.md) and
[release guide](../../../docs/RELEASING.md).

## Checks on every change

[`ci.yml`](../../../.github/workflows/ci.yml) installs the locked dependencies, then runs
Ruff (lint and format), Ty (types), the unit tests with coverage on Python 3.12 and 3.13, and separate
integration and mock-server tests. It also builds the package and starts it. The tests against a real
Unraid server are separate. Do not say they passed unless a server was set up
and they really ran. Keep `.github/workflows/**` in the paths that start this workflow, so
the Python tests for workflow rules also check changes to shared workflows.

[`meta-ci.yml`](../../../.github/workflows/meta-ci.yml) checks what the whole repo shares: release
details, the marketplace files, that actions are pinned and allowed, YAML, the Community
Applications files, the links between instruction files, links in the docs,
and the tests of the shared scripts. A check that didn't run is not
a check that passed.

[`lefthook.yml`](../../../lefthook.yml) at the top of the repo stops you from committing a `.env` file
and runs the local checks for the part you changed. `.gitleaks.toml` is only there for scanning
by hand. Do not bring back an old secret-scanning job because an old doc names it. Look at GitHub's
current security settings before you change that.

## Publishing

[`release-please.yml`](../../../.github/workflows/release-please.yml) makes the releases of the
Python and Rust servers. Python tags are `vX.Y.Z`.
[`publish-pypi.yml`](../../../.github/workflows/publish-pypi.yml),
[`docker-publish.yml`](../../../.github/workflows/docker-publish.yml), and
[`mcp-registry.yml`](../../../.github/workflows/mcp-registry.yml) publish the
package, the image, and the registry entry. Check when each one runs and how it
ended. A push to `main` doesn't publish everything.

release-please changes the version in `unraid-py/pyproject.toml`, the 2 plugin files in
`agents/unraid-py/`, `unraid-py/gemini-extension.json`, and
`unraid-py/server.json`. Its configuration at the top of the repo lists them. The version in
`server.json` is real, not a stand-in.

A change to the docs needs no real keys and no changes on a real Unraid server. Do not turn on live
jobs, change what stops a release, or change the repo's secrets just to get through this list.

## Local checks

From `unraid-py/`:

```bash
uv sync --locked --group dev
uv run ruff check src/ tests/
uv run ruff format --check src/ tests/
uv run ty check src/
uv run pytest -m 'not slow and not integration' --tb=short -q
just check-contract
```

While you work, run only the tests you need. `just fmt` changes files, so it is
not the same as CI's format check. See [TESTS.md](TESTS.md) and
[PRE-COMMIT.md](PRE-COMMIT.md) for more.
