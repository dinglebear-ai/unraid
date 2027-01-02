---
title: MCP Registry publication
created: 2026-10-19
updated: 2027-01-02
---

# MCP Registry publication

The MCP Registry is a public list where AI apps can find MCP servers. This
repository has two separate entries in it:

| Component | Registry name | Distribution |
| --- | --- | --- |
| Python | `ai.dinglebear/unraid-mcp` | PyPI `unraid-mcp` |
| Rust | `ai.dinglebear/unraid` | npm `@dinglebear/unraid` |

Each component's `server.json` sets its name. Looking through a few pages of the
public Registry can't prove that an entry is missing. Ask for each exact name and
version, and check whether there are more pages, before you conclude that. See
[issue #447](https://github.com/dinglebear-ai/unraid/issues/447).

## Publication order

The Rust entry is published by
[rust-release.yml](../.github/workflows/rust-release.yml) after its npm job
succeeds. If that job fails or is skipped, the entry isn't published
automatically. The repository variable `NPM_TRUSTED_PUBLISHING_ENABLED` and npm's
trusted-publisher setting still decide whether the npm package goes out
automatically. A GitHub release does not prove that its npm package exists.

The Python entry, and any entry you publish by hand, goes through
[mcp-registry.yml](../.github/workflows/mcp-registry.yml). The shared publisher
checks the package that an entry points to before it publishes the entry.

## Recover a missing entry

1. Look at the release's job that publishes the package, and check the exact package version.
2. If the package is missing, fix what kept it from being published before you try again.
3. For Rust, run the existing release workflow with the tag and source ref you want,
   and with `publish_npm` on. When its npm job succeeds, it publishes the Registry entry.
4. If the package is already there, run the Registry workflow by hand with the
   component, source ref, and exact version you expect.
5. Check the publisher's public Registry check, then read the exact entry back.

Use a source ref whose manifest matches the version you want to publish. Do not
publish a newer manifest under an older release tag. Do not take a green workflow
as success when its package job was skipped.

On October 19, 2026, Python's
[2.10.2 publication](https://github.com/dinglebear-ai/unraid/actions/runs/36500266537)
passed the public Registry check. Rust's
[0.6.1 Registry attempt](https://github.com/dinglebear-ai/unraid/actions/runs/36501514131)
failed because its package couldn't be seen, and its npm job had been skipped.
These are past results. They don't say what the Registry has now.
