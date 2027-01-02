---
title: Release and packaging guide
created: 2026-09-27
updated: 2027-01-02
---

# Release and packaging guide

All parts of this repository follow the same release rules, but each one is built
and packaged in its own way. These files enforce the rules:
[release-please-config.json](../release-please-config.json),
[release_contract.py](../.github/scripts/release_contract.py),
[plugin_calver.py](../.github/scripts/plugin_calver.py), and the
[workflow directory](../.github/workflows/). Read them before you change a
version, a tag, an installer URL, or where something is published.

## Ownership and naming

| What is released | Who sets the version | Tag and name of the result |
| --- | --- | --- |
| Python server | release-please package `unraid-py` | `vX.Y.Z`; PyPI `unraid-mcp`; Python container `unraid-mcp` |
| Rust server | release-please package `unraid-rs` | `unraid-rs-vX.Y.Z`; crate `unraid-rmcp`; binary `runraid`; container `unraid-rmcp`; npm launcher `@dinglebear/unraid` |
| Native MCP OS plugin | The matching Rust release | Built from the Rust tag; the rolling `unraid-plugin-latest` manifest is for Community Applications |
| Incus OS plugin | `plugin_calver.py` | Fixed-width `YYYYMMDD.NNN`, tag `incus-v*` |
| Codex OS plugin | `plugin_calver.py` | Fixed-width `YYYYMMDD.NNN`, tag `codex-v*` |

The plugins for AI apps have the version of their server. They are not released
on their own. Both marketplace lists must offer the same plugins. Do not rename
packages to match the repository's name.

## Python and Rust release-please lane

Write Conventional Commits and let release-please work out the versions. Do not
change manifest versions, package versions in lockfiles, or changelogs by hand in
a feature or docs change. Read the release pull request's real diff and its checks
before you merge it with permission. Not every kind of commit needs a release.

`release-please-config.json` lists every other place that holds a version,
including the AI apps' manifests and the metadata in `server.json`. Do not
describe those files as placeholders without a version. For Rust, npm's `version`
and `binaryVersion` must stay equal to the crate and the AI app manifests.
Python's lockfile must match the new version, or CI can't install from it.

A tag does not prove that anything was published. Look at the matching workflow
run, the repository variables that allow it, its keys, and the uploaded files.
`crates-publish.yml` publishes to crates.io automatically only when
`CRATES_IO_PUBLISHING_ENABLED` allows it. It publishes the compatibility crate
`lab-auth` before `unraid-rmcp`, then checks that both can be found and installed.
Publishing to npm has a switch of its own. Work on the docs must not touch these
switches or publish packages.

## Classic OS plugin lane

Incus and Codex don't use release-please. Their versions are a date and a build
number with a fixed width, because Unraid compares plugin versions as text. Use
the existing CalVer helper and release workflows. Don't change the numbers by
hand. Check both the `.plg` manifest and the release's metadata.

Plugin `.txz` archives belong in the files of a GitHub release, never in Git's
history. The native MCP archive must contain a Rust binary that reports exactly
the package's version.

An Incus package starts from the complete, checked archive of an earlier release,
with the new files laid over it. It is not just an archive of the tracked
`source/` folder. Build the backend and both frontend bundles first. Include all
chunks of the settings page, the dashboard bundle, the backend's metadata and
dependencies, and the matching release manifest. Check the checksums and that the
archive holds everything it needs. See [Incus AGENTS](../plugins/incus/AGENTS.md).

Installed plugins depend on the installer and updater URLs. Some of them still use
the repository's old name, `unraid-mcp`. Moving them takes a planned release and a
test of installing and updating. Do not change them in passing while you tidy
text, and do not count on GitHub's redirects forever.

## Preflight and evidence

From the repository root, run the shared release checks before you change any
release metadata:

```bash
python3 .github/scripts/release_contract.py
python3 -m unittest discover -s .github/scripts/tests -p 'test_*.py'
bash .github/scripts/check-plg-version-ordering.sh
```

The check on version order needs the earlier tags in your clone. Also run the
checks for the part in [DEVELOPMENT.md](DEVELOPMENT.md), the checks for equal
marketplaces and versions if you touched those, and the package's real build and
install checks.

For each release, write down the source commit, the tag and version, the file
names and checksums, the workflow results, and the exact throwaway Unraid server
you used to test installing, updating, and restarting. Checks without a server
don't prove that it installs on a real one, that its network is isolated, or that
it behaves when the array starts and stops.

Keep a version that you know works, and a backup of the settings, before you
install. Try the part's existing way back or reinstall on the throwaway server. Do
not assume that every plugin goes back in the same way. Never reset a server that
people use to tick off a release checklist.

## CI policy failures

Every outside GitHub Action must be pinned to a SHA, with a version comment that
matches. The list of allowed actions in the repository must agree with the live
setting on GitHub. An action that isn't allowed can stop a workflow before it
starts, and then no normal check shows up. A missing check is not a green check.

When you edit workflows, run `check-action-pin-comments.py`,
`check-actions-allowlist.py`, and actionlint. Keep the path filters for shared
files complete, and keep `.github/workflows/**` among the paths that start Python
CI, so that its policy tests run.
