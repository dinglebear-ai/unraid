# Where things are in the Python server

These files are in `unraid-py/`, which is one part of this repo. For the others, see
the [map of the whole repo](../../../AGENTS.md).

```text
unraid-py/
  AGENTS.md                 The instructions for working on this part
  CLAUDE.md -> AGENTS.md     A link, for Claude
  GEMINI.md -> AGENTS.md     A link, for Gemini
  README.md                 How to install and use it
  pyproject.toml, uv.lock    The package and its dependencies
  Justfile                  Short commands for development
  Dockerfile                Builds the image
  docker-compose.yaml       Runs the container
  entrypoint.sh             Starts the server in the container
  server.json               The MCP Registry entry
  gemini-extension.json     The Gemini extension
  .env.example              Example settings, never real keys
  src/unraid_mcp/
    main.py                 Where it starts and stops
    server.py               Sets up FastMCP and its layers
    version.py              The installed version
    config/                 Settings and logging
    core/                   Talks to Unraid, sign-in, guards, setup, limits
    tools/                  The `unraid` tool and a file for each area
    subscriptions/          Live readings
  scripts/                  Scripts for working on the repo
  tests/                    All tests
  docs/                     These guides, and copies of Unraid's schema
```

The plugin is in **`agents/unraid-py/` at the top of the repo**,
not in `unraid-py/plugins/` or `unraid-py/.claude-plugin/`. It has the files for
Claude Code and Codex, `.mcp.json`, a setup script you can run by hand, and the skill. It has
no Claude Code hooks. The 2 marketplace lists are also at the
top of the repo.

`src/unraid_mcp/tools/unraid.py` has the one tool, and the files beside it do the work for each
area. Look there, and at the tests that compare the docs with the code,
instead of writing counts on this page. Limits on requests, error
handling, questions before risky actions, and limits on answers belong in `core/`,
not in the plugin of one app.

CI is in `.github/workflows/`, and the Git hooks in `lefthook.yml`, both at the top of the repo. Run Python
commands in `unraid-py/` unless a path says otherwise.
release-please changes the versions.

See [RECIPES.md](RECIPES.md), [SCRIPTS.md](SCRIPTS.md), and
[the instructions for this part](../../AGENTS.md) for more.
