---
title: Plugin checklist
created: 2026-07-25
updated: 2027-01-02
---

# Plugin Checklist: unraid-mcp

What to check before you merge a release. Go through every item.

## Version and metadata

- [ ] Commits follow Conventional Commits, because release-please works out the new version from them
- [ ] You read release-please's pull request before you merge it. It changes `pyproject.toml`,
      `.claude-plugin/plugin.json`, `.codex-plugin/plugin.json`, `gemini-extension.json`,
      `server.json`, and `CHANGELOG.md`
- [ ] Nobody changed a version by hand

## Code quality

- [ ] `uv run ruff check src/ tests/` passes (no lint errors)
- [ ] `uv run ruff format --check src/ tests/` passes (formatting is right)
- [ ] `uv run ty check src/` passes (no type errors)
- [ ] `uv run pytest -m "not slow and not integration"` passes (all unit tests)
- [ ] `uv run pytest tests/safety/` passes (risky actions are guarded)
- [ ] `uv run pytest tests/schema/` passes (GraphQL queries fit Unraid's schema)

## Security

- [ ] No keys or passwords in code, docs, or Git's history
- [ ] `~/.unraid-mcp/.env` has `chmod 600` permissions
- [ ] The `~/.unraid-mcp/` folder has `chmod 700` permissions
- [ ] The bearer token is compared in constant time (`hmac.compare_digest`), so timing gives nothing away
- [ ] Nothing secret is logged, not even at DEBUG level
- [ ] `UNRAID_MCP_BEARER_TOKEN` is removed from `os.environ` after startup

## Plugin manifests

- [ ] `.claude-plugin/plugin.json` points to the right `mcpServers`
- [ ] `.codex-plugin/plugin.json` has the right `mcpServers` and interface details
- [ ] `gemini-extension.json` has the right `mcpServers` and `settings`
- [ ] `server.json` fits the MCP Registry's schema and names the right PyPI package
- [ ] `skills/unraid/SKILL.md` lists every action and subaction

## Docker

- [ ] `Dockerfile` builds in two stages (builder and runtime)
- [ ] The final image runs as a user without root rights (`mcp:1000`)
- [ ] `HEALTHCHECK` is set in the Dockerfile
- [ ] The health check in `docker-compose.yaml` works for both HTTP and stdio
- [ ] Limits are set (1024M memory, 1.0 CPU)
- [ ] The server's own folder is a named volume, not a folder on the host

## CI/CD

- [ ] `ci.yml` passes: lint, types, tests, mock roundtrip, version sync, audit, and package smoke test
- [ ] `docker-publish.yml` builds the `linux/amd64` image for a release on a GitHub-hosted runner
- [ ] `publish-pypi.yml` checks the tag against the version, then publishes to PyPI and the GitHub release
- [ ] `mcp-registry.yml` publishes the MCP Registry entry
- [ ] The scan for known security problems passes on the image

## Hooks

- [ ] There is no `hooks/` folder in `agents/unraid-py/` (the Claude Code hooks were removed on 2026-07-27)
- [ ] Neither plugin manifest has a `"hooks"` key

## Documentation

- [ ] `AGENTS.md` describes the code as it is, with the right counts
- [ ] `README.md` has the right list of tools and its first steps work
- [ ] `skills/unraid/SKILL.md` describes all 19 actions
- [ ] `docs/` is complete and has no leftover template text
