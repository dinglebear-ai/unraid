---
title: Publishing strategy
created: 2026-07-25
updated: 2027-01-02
---

# Publishing Strategy

How versions and releases work for unraid-mcp.

## Versioning

Versions have 3 numbers (MAJOR.MINOR.PATCH):

- **MAJOR** (X.0.0): a change to the MCP tool that breaks how people use it now
- **MINOR** (1.X.0): new actions, subactions, or features, while everything else keeps working
- **PATCH** (1.0.X): fixes and changes to the docs

## Version files

**Do not edit version strings by hand.** release-please works them out from the
Conventional Commits and keeps them the same (see `release-please-config.json`):

| File | Format | Changed by |
|------|--------|------------|
| `unraid-py/pyproject.toml` | `version = "X.Y.Z"` in `[project]` | release-please |
| `agents/unraid-py/.claude-plugin/plugin.json` | `"version": "X.Y.Z"` | release-please (`extra-files`) |
| `agents/unraid-py/.codex-plugin/plugin.json` | `"version": "X.Y.Z"` | release-please (`extra-files`) |
| `unraid-py/gemini-extension.json` | `"version": "X.Y.Z"` | release-please (`extra-files`) |
| `unraid-py/server.json` | `"version"`, for the entry and for its package | release-please (`extra-files`) |
| `unraid-py/CHANGELOG.md` | An entry made from the commits | release-please |
| `src/unraid_mcp/version.py` | Reads the installed package's version when it runs | Nobody |

`.release-please-manifest.json` holds the last released version. The `version-sync` job
checks that all of these agree.

## Release workflow

**release-please** and Conventional Commits make the releases. `just publish` only prints these
steps. The commit messages decide the new version: `fix:` → patch, `feat:` →
minor, `feat!:` / `BREAKING CHANGE` → major.

1. Merge changes into `main` with Conventional Commit messages.
2. `release-please.yml` opens or updates a `chore(main): release X.Y.Z` pull request. It changes
   every version file and `CHANGELOG.md`.
3. **Merge that pull request.** release-please creates the `vX.Y.Z` tag and the GitHub release.

> release-please signs in with the `RELEASE_PLEASE_TOKEN` secret (a personal access token or a
> GitHub App token). GitHub's default `GITHUB_TOKEN` can't start the publishing workflows, so
> without this secret nothing is published to PyPI, Docker, or the registry.

### What happens after the release pull request is merged

The published release starts 3 workflows. Each can be run again on its own:

**`publish-pypi.yml`**:
1. Builds the wheel and the source package once, with uv `0.9.25`, without a cache, and in a job
   that has no secrets.
2. Checks what is in them, installs only the built wheel in a clean place,
   and starts the server over stdio to list its tools.
3. Writes `SHA256SUMS`, keeps one set of files that can't change, and signs where
   they were built, so anyone can check it.
4. Publishes to PyPI and the GitHub release in separate jobs. Each first checks what is
   already there. No job that has a secret builds the package again.
5. Checks that the checksums, versions, and the image on GHCR agree.

**`docker-publish.yml`**:
1. Builds the `linux/amd64` image on a GitHub-hosted runner.
2. Scans it. A High or Critical security problem that has a fix stops the release.
3. Publishes the image with a list of its contents and proof of where it was built.
4. Starts the published image against a stand-in for Unraid and checks that it runs, is ready, and
   answers MCP requests. It also checks that the image has no package managers left in it.
5. Only then moves the version tags, the commit's tag, and `latest` to the new image.

**`mcp-registry.yml`** publishes the entry in `server.json` to the MCP Registry.

## Distribution channels

| Channel | Package | How to get it |
|---------|---------|----------------|
| PyPI | `unraid-mcp` | `uvx unraid-mcp` or `pip install unraid-mcp` |
| GHCR | `ghcr.io/dinglebear-ai/unraid-mcp` | `docker pull ghcr.io/dinglebear-ai/unraid-mcp:latest` |
| MCP Registry | `ai.dinglebear/unraid-mcp` | Apps that read the registry find it there |
| Claude Code plugin | `dinglebear-ai/unraid` | `/plugin install unraid-mcp@unraid-mcp` |
| GitHub release | Source + wheel | Download it from the releases page |

## MCP Registry

The entry is `ai.dinglebear/unraid-mcp`. A DNS record on `dinglebear.ai` proves that the name is ours.

`server.json` says:
- Package type: `pypi`
- Run it with: `uvx`
- Transport: `stdio`
- Settings you must give: `UNRAID_API_URL`, `UNRAID_API_KEY`

## Check a release's files

```bash
gh release download vX.Y.Z --repo dinglebear-ai/unraid
sha256sum --check SHA256SUMS
gh attestation verify unraid_mcp-X.Y.Z-py3-none-any.whl --repo dinglebear-ai/unraid
docker buildx imagetools inspect ghcr.io/dinglebear-ai/unraid-mcp:X.Y.Z
```

If a container must never change by itself, use the digest that the last command prints.

## When releases stop

`release-liveness.yml` runs every day. It opens an issue called `Release automation liveness failure`
when there are commits to release and the release pull request has been behind
`main` for more than 48 hours. A release pull request that is up to date is fine, however long
it waits to be merged. When you get that issue, replace `RELEASE_PLEASE_TOKEN`, or use a GitHub App for
this repo instead of a personal token that expires. Then run release-please again.

## When only a part was published

Do not build again, move the tag to another commit, or repeat an upload that worked. Run the
failed job again for the same tag. It skips what is already published.
The reconciliation job stays red until PyPI, the GitHub release, and GHCR agree.
See [../ROLLBACK.md](../ROLLBACK.md#partial-release-recovery).

## See Also

- [CICD.md](CICD.md): the workflows
- [../CHECKLIST.md](../CHECKLIST.md): what to check before a release
