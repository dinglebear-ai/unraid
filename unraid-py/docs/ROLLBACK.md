# Taking Back a Bad Release: unraid-mcp

What to do when a release is broken. Merging release-please's pull request starts this chain:

1. **PyPI**: `publish-pypi.yml` runs when the GitHub release is published.
2. **Docker**: `docker-publish.yml` runs on the same release.
3. **MCP Registry**: `mcp-registry.yml` runs on the same release and publishes `server.json`.
4. **GitHub release**: gets the same signed wheel and source package, and `SHA256SUMS`.

This server can do things that **lose data or stop things** (`array stop_array`,
`array remove_disk`, `docker remove_container`, `vm force_stop`, `key delete`, and more). A bad
release can do real damage, so deal with it right away.

> **First rule of releases:** a version is used once. You cannot take a version off a channel
> and use its number again. The way out is always to **hide the bad version, or go back to an
> older one, and release a fix as a new version**. Never upload the same version again with the fix.

---

## Partial release recovery

If one channel failed after another one worked, you don't need to go back. Keep the tag and the
commit it points to, and run only the failed job again in `Release Artifacts` or `Container Artifact`.
The jobs use the files that were already built, and check what each channel already has.

1. Download the files from the workflow run and check them with
   `(cd dist && sha256sum --check SHA256SUMS)`.
2. Find the channel that misses the version. Look at PyPI's JSON, the files on the GitHub release,
   that version in the MCP Registry, and the image's `X.Y.Z` tag on GHCR.
3. Run the failed job again for the same `vX.Y.Z` tag.
4. Run `Release Reconciliation` again. It passes only when the checksums and versions match and
   the image's `X.Y.Z` and `latest` tags are the same image.

If the built files are gone, do not build them again under the same version. Hide the half-published
release and release a fix as a new version.

---

## 1. PyPI: hide it, then release a fix

PyPI does **not** let you upload files for a version again, even after you delete or hide it. So
you can't repair `X.Y.Z`. Do these 2 things.

**Hide the bad version.** PyPI calls this "yank". New installs then skip it. Anyone who asks for
exactly that version still gets it, so setups that use it don't break.

Open `https://pypi.org/manage/project/unraid-mcp/release/X.Y.Z/`, choose **Yank**, and give a short
reason. PyPI only offers this on its website.

**Release a fix.** Put a `fix:` commit on `main` and merge the release pull request that
release-please opens. The chain then publishes a good `X.Y.(Z+1)`:

```bash
git commit -m "fix: <what was broken in X.Y.Z>"
# push -> merge release-please's pull request -> publish-pypi.yml publishes X.Y.(Z+1)
```

Tell people to update (`uvx unraid-mcp@X.Y.(Z+1)`, or `uv add "unraid-mcp>=X.Y.(Z+1)"`).
Hiding a version doesn't move anyone to a new one. The fix does.

---

## 2. Docker: go back to an older image

The image is at `ghcr.io/dinglebear-ai/unraid-mcp`. Deleting a tag doesn't help people who
already use it. Tell them to **go back to an older image that worked, by its digest**. A digest is
an image's fingerprint, and it always names the same image.

Every release keeps its own tags, so you can still get an older good image when the moving tags
(`latest`, `X`, `X.Y`) already point to the bad one:

- `X.Y.Z` is that version
- `sha-<commit>` is the image of that commit
- `@sha256:<digest>` is that exact image

**Go back to the older image:**

```bash
# Find the digest of the last good version
docker buildx imagetools inspect ghcr.io/dinglebear-ai/unraid-mcp:<prior-version>
# -> copy the Digest: sha256:... line

# Use exactly that image (compose / run)
image: ghcr.io/dinglebear-ai/unraid-mcp@sha256:<prior-digest>
```

With `@sha256:...`, a setup can't move back to the bad image by itself. Then release the fix
(section 1), so `latest` and `X.Y` point to a good image and people can use tags again.

To list the tags when you don't know the older version:

```bash
gh api /orgs/dinglebear-ai/packages/container/unraid-mcp/versions \
  --jq '.[] | {tags: .metadata.container.tags, created: .created_at}'
```

---

## 3. MCP Registry: release the fix

The registry's entry comes from `server.json`, which has the real version in it. release-please
changes that version together with the others. So the fix from section 1 also publishes a good entry
with the newer version, and apps that ask for the latest get that one.

If only the registry step failed, run **MCP Registry** (`mcp-registry.yml`) by hand on GitHub. Choose
the component `unraid-py`, and give the release's tag as `ref` and `expected-version`. It signs in to
the registry with the key in the repo's secrets, for the domain `dinglebear.ai`. Do not change
`server.json` by hand to publish an older version.

---

## How bad releases are caught

These checks exist to catch a bad release before it goes out, or just after. Keep them passing:

- **Same version everywhere.** `publish-pypi.yml` and `docker-publish.yml` check that the tag
  and `pyproject.toml` have the same version before they publish. If not, the build fails.
  On pull requests, the `version-sync` job in `ci.yml` checks the other files.
- **Scan for known security problems.** The image is scanned before it is published. A High or
  Critical problem that has a fix stops the release.
- **No versions by hand.** release-please changes them (see [PUBLISHING.md](PUBLISHING.md) and
  [CHECKLIST.md](CHECKLIST.md)). A `fix:` commit is the fast way back to a good release.
