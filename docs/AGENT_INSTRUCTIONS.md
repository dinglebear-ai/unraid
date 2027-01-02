---
title: Agent instruction layout reference
created: 2026-09-27
updated: 2027-01-02
---

# Agent instruction layout reference

AI coding agents such as Codex, Claude Code, and Gemini CLI read instruction files
from the folders they work in. This page says where those files live here, how the
repository checks them, and how to add private ones of your own. The root
[AGENTS.md](../AGENTS.md) is a short map of the repository and its contracts. It is
not a copy of how you like to work in every project.

## Separate the scopes

| Where | What goes in it | Who sees it |
| --- | --- | --- |
| Global `AGENTS.md` | How you work in every project: workflow, Git safety, tools, proof, and how agents talk to you | Your own settings, outside this repository |
| Global `AGENTS.override.md` | Facts you checked about your computer and which tools it finds | Your own private settings |
| Repository/component `AGENTS.md` | Architecture, where to build, commands, contracts, and traps of that part | Tracked here |
| Repository/component `AGENTS.override.md` | Paths of your clone, private service settings, and what your setup needs | Ignored here |

Check facts about a computer on that computer, and add the date. That something is
set up, can be reached, lets you sign in, and really ran are four different facts.
Write down names and places, never the keys or passwords themselves. Do not commit
copies of your global instructions or private overrides just because you were
asked to publish every change.

## Global entry points

Your global instructions live by default in Codex `~/.codex/AGENTS.md`, Claude Code
`~/.claude/CLAUDE.md`, and Gemini CLI `~/.gemini/GEMINI.md`. If
`AGENTS.md` is your main file, the other two can be relative symlinks to it.
Before you change this layout, check whether you moved those folders and what is
already in the files. They belong to your apps. They are not extra files for this
repository.

Codex also picks a global `AGENTS.override.md` before its base file. Do not
assume that Claude finds a `CLAUDE.local.md` in its settings folder. If you need
one, import it from your global file. When a base file imports its override, the
override's line that says to read the base must not make them load each other
forever. Do not put an `@` import back to the base in it.

See the official [Codex guide](https://developers.openai.com/codex/guides/agents-md/),
[Claude Code memory guide](https://code.claude.com/docs/en/memory), and
[Gemini CLI context guide](https://geminicli.com/docs/cli/gemini-md/).
The paths and the order above were checked on 2026-09-27. Desktop apps can differ.
For example, Claude's docs say that Cowork doesn't read global memory files that
are symlinks. This setup is for the command line tools, not for every desktop app.

## Repository layout

| File | What it must be | In Git |
| --- | --- | --- |
| `AGENTS.md` | Real file, the one that counts | Tracked |
| `CLAUDE.md` | Relative symlink to `AGENTS.md` | Tracked symlink |
| `GEMINI.md` | Relative symlink to `AGENTS.md` | Tracked symlink |
| `AGENTS.override.md` | Optional regular local file | Ignored |
| `CLAUDE.local.md` | Relative symlink to `AGENTS.override.md` when present | Ignored |

Codex loads at most one instruction file per folder and prefers
`AGENTS.override.md` to `AGENTS.md`. So an override in your clone must tell it to
read the matching base file unless it already has. Claude loads the local file as
well as the shared one, and it understands `@path` imports. The right name is
`CLAUDE.local.md`, not `CLAUDE.md.local`. Don't count on a `GEMINI.local.md`. An
app that doesn't look for overrides needs a line in your global instructions that
tells it to read them.

A repository override starts with:

```markdown
# Local checkout instructions

Before doing any work, read and follow the shared AGENTS.md in this directory
unless already loaded. Codex selects this override instead of that file.

@AGENTS.md

Add verified, nonsecret facts specific to this checkout here.
```

The sentence is for Codex, which doesn't understand Claude's import line. The local
checker also needs the import line. The shared guide must not import an ignored
private file.

Save your existing notes before you create or repair either local file. If the
link isn't there, create `CLAUDE.local.md -> AGENTS.override.md`, set the override
to mode 0600, and check that Git ignores both names. Git does not copy ignored
files into new worktrees. An override in a subfolder loads the guide in that same
folder, not another one.

## Repository validation

From the root, after you have reviewed and staged your shared changes:

```bash
python3 .github/scripts/check_documentation.py --check-index
python3 -m unittest discover -s .github/scripts/tests -p 'test_*.py'
git check-ignore --no-index AGENTS.override.md CLAUDE.local.md
git ls-files 'AGENTS.override.md' '**/AGENTS.override.md' 'CLAUDE.local.md' '**/CLAUDE.local.md'
git diff --check
```

The `git ls-files` command must list no private instruction files. The checker looks
at the real files, the shared links, whether the private names are ignored, whether
a private file was staged by accident, and any local link and import you have. It
never prints what is in your private files. A fresh clone needs no overrides.
`--check-index` checks what you staged, so a repair that is only in your working
folder can't hide a broken layout in the commit.

`--repair-links` only repairs the shared links, and only after it has checked every
folder. It refuses to overwrite a real file with its own content. If a layout is
the wrong way around, merge and keep what is in it before you replace the links.

The [Repository Contract workflow](../.github/workflows/repository-contract.yml)
runs the checks that all our repositories share, at a fixed revision, through a
[local adapter](../.github/scripts/check_repository_contract.py). The shared checks
expect `CLAUDE.md` to be the real file. The adapter replaces only that rule, with
this repository's checks for a real `AGENTS.md`, both staged and on disk. Breaking
any other shared rule still fails. The Codex plugin's
`container/workspace-CLAUDE.md` is a template that runs with the plugin. It is not
one of these instruction files.

These checks prove that the files are in place, not that an app reads them. Start a
new Codex session to see which instructions it loaded. In Claude use `/context`,
and in Gemini use `/memory show`.

See [DEVELOPMENT.md](DEVELOPMENT.md) for the other repository gates.
