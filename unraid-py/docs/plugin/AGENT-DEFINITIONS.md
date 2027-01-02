---
title: Agent definitions
created: 2026-06-20
updated: 2027-01-02
---

# Agent Definitions: unraid-mcp

## Status

The Python server's plugin has no agents of its own. It has the `unraid` tool and the skill that
explains it. The tool doesn't cover everything in Unraid's API, so look in the
tool reference for what it can do.

## Shared and local instruction files

`AGENTS.md` is the real instruction file in every folder that has one.
`CLAUDE.md` and `GEMINI.md` are links to it, not separate copies.
These files tell coding agents how to work on this repo. They don't define agents.

To repair the links, run this at the top of the repo. It keeps what you wrote:

```bash
python3 .github/scripts/check_documentation.py --repair-links
```

It refuses to replace a link that has become a normal file. Move what is in that file into `AGENTS.md`
first.

Your own settings belong in `AGENTS.override.md`, which Git ignores, with an ignored
link `CLAUDE.local.md -> AGENTS.override.md`. That file must load the
shared one, because Codex reads only one file per folder. See
[shared and local instructions](../../../docs/AGENT_INSTRUCTIONS.md) for which file
wins, how to set it up, and how to check it.

## See Also

- [SKILLS.md](SKILLS.md): the skill
- [../mcp/TOOLS.md](../mcp/TOOLS.md): the tool
