# Output Styles: unraid-mcp

## Status

unraid-mcp has no output styles of its own. The tool answers with normal MCP text, as JSON or Markdown.

## What answers look like

- **Health check**: a dict with a status (`healthy`, `warning`, `degraded`, or `unhealthy`) and the problems it found
- **Lists**: a list of items with the fields that matter for that area
- **Details**: everything about one item
- **Changes**: a message that says whether it worked
- **Live data**: JSON with the reading and a `_fetched_at` time

## See Also

- [../mcp/TOOLS.md](../mcp/TOOLS.md): what the tool answers
- [../mcp/MCPUI.md](../mcp/MCPUI.md): what people see in their app
