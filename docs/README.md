# Documentation index

Start with the [repository README](../README.md) to see what is here and how to
install it. If you want to change the code, [AGENTS.md](../AGENTS.md) has the
rules that count for contributors.

## Maintained guides

| Guide | Use it for |
| --- | --- |
| [DEVELOPMENT.md](DEVELOPMENT.md) | The tools you need, where to build, and checks that need no Unraid server |
| [AGENT_INSTRUCTIONS.md](AGENT_INSTRUCTIONS.md) | Where the instructions for AI coding agents live, your own private ones, and which file wins |
| [ARCHITECTURE.md](ARCHITECTURE.md) | What each part does, how a request travels, settings, and who is trusted with what |
| [RELEASING.md](RELEASING.md) | Who sets a version, tags, checks before a release, and going back |
| [API_LIMITATIONS.md](API_LIMITATIONS.md) | Disk read and write counters that Unraid's API gets wrong, and where you see them |
| [MCP_REGISTRY.md](MCP_REGISTRY.md) | Names in the MCP Registry, publishing order, and a missing entry |
| [Python docs](../unraid-py/docs/README.md) | The Python server: install, sign-in, settings, tools, and live updates |
| [Rust README](../unraid-rs/README.md) | The Rust server and its command line, tool layouts, and settings |
| [Incus guide](../plugins/incus/AGENTS.md) | The Incus plugin: packaging, its API part, its Vue pages, and isolation checks |
| [Native MCP plugin](../plugins/mcp/README.md) | Installing and using the Rust server as an Unraid plugin |
| [Codex plugin](../plugins/codex/README.md) | The Codex chathead on Unraid's pages |

## Source-of-truth rules

Every folder with its own agent instructions has a real `AGENTS.md`, with
relative `CLAUDE.md` and `GEMINI.md` links to it. The checker makes sure of that.
The root guide holds only maps, commands, and contracts for this repository, and
the nested guides add details for their part. Workflow habits that you follow
in every project belong in your own global guide. Facts about your computer
belong in a global override, and facts about your checkout in the ignored local
pair that [AGENT_INSTRUCTIONS.md](AGENT_INSTRUCTIONS.md) describes. Neither
private file belongs on the main branch or in anything you share.

To find out how something works now, look at the code, manifests, lockfiles, and
tests that run. Don't copy action counts or dependency versions into several
pages. Link to their source where you can. When you change something that users
or other programs rely on, update its user guide and contract tests in the same
change.

The Rust npm README is generated from `unraid-rs/README.md`. Copy it over with
`node unraid-rs/packages/unraid-rmcp/scripts/sync-readme.js`.

## Historical and external-reference material

`docs/sessions/` and the components' own `docs/sessions/` folders record what
happened in one session. Changelogs, `unraid-py/docs/review/`, and issue plans
are records of the past too. They don't promise anything about the code now.

`plugins/incus/docs/unraid/` is a copy of Unraid's own docs from one moment, not
a live mirror. `unraid-py/docs/unraid/` holds captured and generated references
for the API's schema. Rust's `schema/` holds a stored copy of the published
schema and a capture from a live server. Refresh them only from a source or
server you chose on purpose. Do not rewrite old records during a general
docs cleanup.

The offline documentation checker skips links in session and review records,
changelogs, and the imported or generated Unraid docs. It checks the three
instruction files everywhere, and local links in maintained Markdown. It does not
check outside URLs, the anchor part of a link, or how a live API behaves.

To repair missing or wrong `CLAUDE.md` and `GEMINI.md` links, run
`python3 .github/scripts/check_documentation.py --repair-links` (also available
as `cargo xtask symlink-docs` from `unraid-rs/`). It checks every folder first. It
refuses to overwrite a real file where a link should be, or to turn around an old
layout that nobody has reviewed. Keep what is in such a file and merge it by hand
before you repair. You need Python 3.10 or newer. The repository's tools
include 3.12.

```bash
python3 .github/scripts/check_documentation.py
python3 -m unittest discover -s .github/scripts/tests -p 'test_*.py'
```
