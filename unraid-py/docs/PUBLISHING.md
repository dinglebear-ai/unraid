# Publishing

How a release is made is in [mcp/PUBLISH.md](mcp/PUBLISH.md).

release-please does the work. Maintainers do not edit version strings,
create tags, or build and upload packages by hand. Merge Conventional
Commits to `main`. release-please keeps a release pull request up to date, and
when you merge that, it creates the tag and the GitHub release.

The release then publishes one signed set of Python files to PyPI and the GitHub
release, and the matching entry to the MCP Registry. The container workflow publishes
an image of the same source code to GHCR. A last job checks that PyPI, the GitHub
release, and the image agree. If only a part was published, or you need to go back, see
[ROLLBACK.md](ROLLBACK.md).
