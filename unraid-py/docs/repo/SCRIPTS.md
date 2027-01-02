# Scripts: unraid-mcp

## The plugin's script (`agents/unraid-py/scripts/`)

`plugin-setup.sh` runs `uvx unraid-mcp setup plugin-hook`, which saves the values of the plugin's form to
`~/.unraid-mcp/.env`. You can run it more than once, and it always ends with 0.

**Nothing runs it by itself.** The plugin's `SessionStart` and `ConfigChange`
hooks were removed on 2026-07-27. The server gets your address and key from
`.mcp.json` instead. See [../plugin/HOOKS.md](../plugin/HOOKS.md).

## Scripts for working on the repo (`scripts/`)

CI, the Git hooks, and the Justfile use these. People who install the plugin don't get them.

### `scripts/validate-marketplace.sh`

Checks the files that let people install the plugin in Claude Code.

**Use it:**
```bash
bash scripts/validate-marketplace.sh   # or: just validate-marketplace
```

It prints every check, and ends with 0 when all pass and 1 when one fails.

**What it checks:**
- `.claude-plugin/marketplace.json` is there, is valid JSON, and has the fields it needs
- So does `agents/unraid-py/.claude-plugin/plugin.json`
- The skill's files are there (`skills/unraid/SKILL.md`, `README.md`, `scripts/`, `examples/`, `references/`)
- The marketplace lists the plugin
- `pyproject.toml` and the plugin have the same version

### `scripts/check-version-sync.sh`

Checks that `pyproject.toml`, `.claude-plugin/plugin.json`, `.codex-plugin/plugin.json`,
`gemini-extension.json`, and `server.json` have the same version. CI runs it, and so does `just check-contract`.

### `scripts/block-env-commits.sh`

Stops you from committing a `.env` file. lefthook runs it when you commit.

### `scripts/list_graphql_operations.py` and `scripts/report_api_parity.py`

The first lists every GraphQL request the server can send. The second compares that list with Unraid's
schema. Add `--json` for JSON.

### `scripts/readiness_mock.py` and `scripts/smoke-stdio.sh`

The release uses these 2. The first is a tiny stand-in for Unraid, to check that the image gets ready. The second starts the
server over stdio and lists its tools.

### `scripts/generate_unraid_api_reference.py`

Writes the reference of Unraid's GraphQL API. It asks a real Unraid server to describe its API, and writes these files to `docs/unraid/`:

- `UNRAID-API-COMPLETE-REFERENCE.md` has every type and field, made by [graphql-markdown](https://github.com/exogen/graphql-markdown)
- `UNRAID-API-SUMMARY.md` is a short version with tables
- `UNRAID-API-INTROSPECTION.json` is the server's answer as it came
- `UNRAID-SCHEMA.graphql` is the schema
- `UNRAID-API-CHANGES.md` says what changed since last time, made by [GraphQL Inspector](https://the-guild.dev/graphql/inspector)

It uses `npx` to run those 2 tools, so **you need Node.js 18 or newer**.

**Use it:**
```bash
# From a real server (the default)
uv run python scripts/generate_unraid_api_reference.py

# From a saved answer, without a server (the tests do this)
uv run python scripts/generate_unraid_api_reference.py \
  --from-introspection docs/unraid/UNRAID-API-INTROSPECTION.json
```

With a real server, set `UNRAID_API_URL` and `UNRAID_API_KEY`, or use `--api-url` and `--api-key`. **By default it doesn't check the server's certificate**, because Unraid's own one is self-made. Your API key then goes to whoever answers at that address, so use this only on a network you trust, or pass `--verify-ssl`.

**Main options:**
```
--api-url URL          Unraid's GraphQL address (default: $UNRAID_API_URL)
--api-key KEY          API key (default: $UNRAID_API_KEY)
--from-introspection P Read a saved answer from this JSON file
--verify-ssl           Check the server's certificate
--include-introspection-types  Put __Schema, __Type and the like in the summary
--timeout-seconds N    How long to wait (default: 90)
```

## In CI

`ci.yml` and the release workflows run these scripts. See [../mcp/CICD.md](../mcp/CICD.md).

## See Also

- [RECIPES.md](RECIPES.md): the short commands that run these scripts
- [../mcp/CICD.md](../mcp/CICD.md): the workflows
- [../plugin/HOOKS.md](../plugin/HOOKS.md): why there are no hooks
