---
title: Development and verification
created: 2026-09-27
updated: 2027-01-02
---

# Development and verification

Each command below says which folder to run it in. "The root" is your clone of
`dinglebear-ai/unraid`. It is not a checkout of Unraid itself. See
[AGENTS.md](../AGENTS.md) for a map of the repository and the contracts of each
part.

## Set up your computer

Set up your tools first. [.mise.toml](../.mise.toml) in the root picks their
versions, and `mise install` installs them. The commands below assume that those
tools are active in your shell. A shell that isn't interactive can still find
your global versions, even inside the repository. From the root, check which ones
you get:

```bash
mise exec -- python3 --version
mise exec -- node --version
mise exec -- rustc --version
```

If your shell doesn't switch reliably, put `mise exec --` in front of each
command. When a version differs, fix your setup. Don't change the project's pins
to match your computer.

`just`, `lefthook`, cargo-nextest, and the shell checkers are separate tools, and
`.mise.toml` doesn't supply all of them. Install the ones your checks need. Before
you run `lefthook install` in the root, look at
`git config --show-origin --get core.hooksPath` and at any hooks you already have.
No value means that Git uses its default hooks folder. A leftover absolute path
from an old clone can keep hooks from running. If you have Beads or custom hooks,
merge them before you repair it. Installing a hook manager does not prove that Git
will run the hooks.

The Cargo manifest in the root only mirrors policy and has no members. The real
Rust workspace is `unraid-rs/`. Both servers have their own `Justfile`.

## Shared metadata and documentation

From the repository root:

```bash
python3 .github/scripts/check_documentation.py
python3 -m unittest discover -s .github/scripts/tests -p 'test_*.py'
python3 .github/scripts/release_contract.py
python3 .github/scripts/check-action-pin-comments.py
python3 .github/scripts/check-actions-allowlist.py
git diff --check
```

`meta-ci.yml` also reads every workflow file, checks both marketplaces and the
Community Applications metadata, compares plugin versions with earlier tags, and
runs actionlint. Its YAML checks need PyYAML, and its XML checks need `xmllint`.
The workflow lists the exact tools and versions. The shared unit tests need only
Python's standard library.

## Python MCP server

From `unraid-py/`:

```bash
uv sync --locked --group dev
uv run ruff check src/ tests/
uv run ruff format --check src/ tests/
uv run ty check src/
uv run pytest -m 'not slow and not integration' --tb=short -q
```

While you work, test only the file or folder you changed. `uv run pytest` runs
everything. Still say which slow or live parts could run and which couldn't.
The Node mock GraphQL server has its own dependencies in `tests/mock/`. Install
them before you say that the mock tests ran. `ci.yml` runs unit tests and
integration or mock-server tests as separate jobs and shows how each is set up.

Start the server with `uv run unraid-mcp` or `uv run python -m unraid_mcp`. Keep
your keys out of the repository. Importing the server can already load its
settings. Do not point tests at a real NAS just because a setting is required.
[Python AGENTS](../unraid-py/AGENTS.md) explains where to patch in tests, the
confirmation guards, and the schema checks.

## Rust MCP server and CLI

From `unraid-rs/`:

```bash
cargo fmt -- --check
cargo clippy --locked --all-targets --features test-support -- -D warnings
cargo test --locked --test setup_contract
cargo test --locked --test schema_contract
```

While you work, run only the tests that fit your change. Full CI uses
cargo-nextest. `just test` runs `cargo nextest run`, and `just test-ci` uses its
CI profile. `cargo test --locked` also runs everything. The `test-support` feature
gives you a mock of Unraid's GraphQL API that works offline, with several
scenarios. If you change only the documentation helper,
`cargo test --locked -p xtask` saves you building the server's tests.

To check the plugin for AI apps and the npm package, from the repository root:

```bash
(cd unraid-rs && bash scripts/validate-plugin-layout.sh)
node unraid-rs/packages/unraid-rmcp/scripts/sync-readme.js
npm test --prefix unraid-rs/packages/unraid-rmcp
# Linux x64 or Apple Silicon: installs the packed package and runs its program
npm run check --prefix unraid-rs/packages/unraid-rmcp
```

The npm package has programs for Linux x64 and for Macs with Apple Silicon. The
full `check` runs the installed program, so it fails on any other computer. Say so
when that happens. Don't work around the platform check, and don't count the
portable wrapper tests (`npm test`) as an install test.

If you need your own build, run `cargo build --release --locked` in `unraid-rs/`,
then `./target/release/runraid`. Building doesn't put `runraid` on your PATH.
`cargo install --path . --locked` does. If you set `CARGO_TARGET_DIR`, look for
the program there instead.

## Unraid OS plugins

| Component | Checks without a server, and what they need |
| --- | --- |
| Native MCP | From the root: `bash plugins/mcp/tests/runtime-contract.sh`. Install the dependencies in `plugins/mcp/web`, then run its `typecheck`, `test`, and `build` scripts. Packaging needs a Rust binary of the same version. |
| Codex | From `plugins/codex/`: `npm ci --no-audit --no-fund --prefix web-src`, then `./tests/contract.sh`. `codex-ci.yml` has all the web and shell checks. |
| Incus classic | From `plugins/incus/`: `./scripts/verify-classic-package.sh` and `./tests/classic-contract.sh`. Checking the archive needs the complete release package. If that isn't there, the package check has not passed. |
| Incus API/UI | Follow `incus-api-ci.yml`. It sets up stand-ins for the host's dependencies, runs the backend's tests, type check, and build, and the frontend's tests, type check, and two bundles. A fresh clone does not have the links to sibling folders that a developer may have. |

The Incus API package cannot install the Incus service by itself. A classic
release must keep the checked program files and include every frontend chunk. Read
[Incus AGENTS](../plugins/incus/AGENTS.md) before you build or install one.

## Live testing and completion evidence

Testing against a real Unraid server is a separate step that you choose on
purpose. Write down the throwaway server you used, its version, how you signed
in, the exact commands, the results, and anything you changed or reset. Never use
disk, array, VM, Docker, or plugin actions on a server people depend on to check
documentation. None of the offline checks above is a live test.

Before you commit, look at `git diff`, `git diff --cached`, and files Git doesn't
know yet, then stage the changes that belong. Do not force-add ignored keys,
archives, caches, or logs, even when asked to include everything. Run the check
for staged environment files and a secret scan that hides what it finds. After you
push, check that your local HEAD is the same as the remote branch. Report what
failed or was skipped instead of saying that all checks passed.
