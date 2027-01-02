# Where People Find It: unraid-mcp

## Distribution channels

| Where | Name | How to install |
|-------------|-----------|----------------|
| Claude Code marketplace | `dinglebear-ai/unraid` | `/plugin install unraid-mcp@unraid-mcp` |
| MCP Registry | `ai.dinglebear/unraid-mcp` | Apps that read the registry find it there |
| PyPI | `unraid-mcp` | `uvx unraid-mcp` or `pip install unraid-mcp` |
| GitHub Container Registry | `ghcr.io/dinglebear-ai/unraid-mcp` | `docker pull ghcr.io/dinglebear-ai/unraid-mcp` |

## Claude Code marketplace

This repo is its own Claude Code marketplace. The list is in `.claude-plugin/marketplace.json` at the top of the repo. This is the part about the Python server:

```json
{
  "name": "unraid-mcp",
  "plugins": [
    {
      "name": "unraid-mcp",
      "source": "./agents/unraid-py",
      "category": "infrastructure",
      "keywords": ["unraid", "homelab", "mcp", "graphql", "docker", "nas", "monitoring"]
    }
  ]
}
```

### Installation

```bash
# Add the marketplace (once)
/plugin marketplace add dinglebear-ai/unraid

# Install the plugin
/plugin install unraid-mcp@unraid-mcp
```

## MCP Registry

A DNS record on `dinglebear.ai` proves to the registry that the name is ours.

### Registry entry (`server.json`)

- **Name**: `ai.dinglebear/unraid-mcp`
- **Package**: PyPI `unraid-mcp`
- **Run it with**: `uvx` (nothing to install)
- **Transport**: stdio
- **Settings you must give**: `UNRAID_API_URL`, `UNRAID_API_KEY`

### How it is published

When a release is published, the `mcp-registry.yml` workflow:
1. Takes `server.json` from the release's tag and checks that its version matches
2. Signs in with the key for `dinglebear.ai`
3. Publishes the entry

release-please changes the version in `server.json`, together with the others.

## PyPI

The package is called `unraid-mcp`:
- PyPI can prove which workflow built it
- You can get it as source code or ready to install
- It needs Python 3.12 or newer

## See Also

- [PLUGINS.md](PLUGINS.md): the plugin's files
- [../mcp/PUBLISH.md](../mcp/PUBLISH.md): how a release is made
