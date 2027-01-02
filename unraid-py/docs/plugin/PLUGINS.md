# Plugin Files: unraid-mcp

Each app reads its own file to find out how to start the server. All of them run the published package with
`uvx unraid-mcp`. The samples here are shortened, so open the real file for the rest.

## Claude Code (`agents/unraid-py/.claude-plugin/plugin.json`)

```json
{
  "name": "unraid-mcp",
  "displayName": "Unraid MCP",
  "version": "X.Y.Z",
  "description": "Query, monitor, and manage Unraid servers via GraphQL API through MCP tools. ...",
  "mcpServers": "./.mcp.json",
  "userConfig": {
    "unraid_api_url": { "type": "string", "sensitive": true },
    "unraid_api_key": { "type": "string", "sensitive": true },
    "unraid_verify_ssl": { "type": "string", "default": "" },
    "unraid_allow_insecure_tls": { "type": "boolean", "default": false }
  }
}
```

### Main fields

- **mcpServers**: points to `agents/unraid-py/.mcp.json`, which starts `uvx unraid-mcp` over stdio and gives it the values from the form.
- **userConfig**: the form you fill in when you install the plugin. `"sensitive": true` tells Claude Code to keep the address and key as secrets. See [CONFIG.md](CONFIG.md) for what each field does.

## Codex (`agents/unraid-py/.codex-plugin/plugin.json`)

```json
{
  "name": "unraid-mcp",
  "version": "X.Y.Z",
  "skills": "./skills/",
  "mcpServers": {
    "unraid-mcp": {
      "command": "uvx",
      "args": ["unraid-mcp"],
      "env": { "UNRAID_MCP_TRANSPORT": "stdio" },
      "env_vars": ["UNRAID_API_URL", "UNRAID_API_KEY", "UNRAID_VERIFY_SSL", "UNRAID_ALLOW_INSECURE_TLS"]
    }
  },
  "interface": {
    "displayName": "Unraid MCP",
    "category": "Infrastructure",
    "capabilities": ["Read", "Write"],
    "brandColor": "#29B6F6"
  }
}
```

### Main fields

- **skills**: the folder with the `unraid` skill
- **env_vars**: settings that Codex passes on from your computer to the server
- **interface**: what Codex shows, such as the color, the icon, and example questions

## Gemini CLI (`unraid-py/gemini-extension.json`)

```json
{
  "name": "unraid-mcp",
  "version": "X.Y.Z",
  "mcpServers": {
    "unraid-mcp": { "command": "uvx", "args": ["unraid-mcp"] }
  },
  "settings": [
    { "name": "Unraid API URL", "envVar": "UNRAID_API_URL", "sensitive": false },
    { "name": "Unraid API Key", "envVar": "UNRAID_API_KEY", "sensitive": true }
  ]
}
```

## MCP Registry (`unraid-py/server.json`)

```json
{
  "name": "ai.dinglebear/unraid-mcp",
  "version": "X.Y.Z",
  "packages": [{
    "registryType": "pypi",
    "identifier": "unraid-mcp",
    "version": "X.Y.Z",
    "runtimeHint": "uvx",
    "transport": { "type": "stdio" },
    "environmentVariables": [
      { "name": "UNRAID_API_URL", "isRequired": true },
      { "name": "UNRAID_API_KEY", "isRequired": true, "isSecret": true }
    ]
  }]
}
```

## Same version everywhere

All of these files and `pyproject.toml` must have the same version:
- release-please changes them together
- The `version-sync` job in CI fails when one is different

## See Also

- [CONFIG.md](CONFIG.md): the fields of the form
- [MARKETPLACES.md](MARKETPLACES.md): where people find the plugin
- [../mcp/CONNECT.md](../mcp/CONNECT.md): connecting an app
