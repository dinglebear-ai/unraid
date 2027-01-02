# Channels: unraid-mcp

## Status

unraid-mcp has no channels: it can't send messages to apps like Discord or Slack. It only talks to AI apps, over MCP (stdio or HTTP).

## Ideas for later

Channels could:
- Send Unraid's warnings to Discord or Slack as they happen
- Post the progress of a parity check, or a disk that failed
- Let you manage Unraid from a chat

The plugin's manifest would have to describe them.

## See Also

- [../mcp/RESOURCES.md](../mcp/RESOURCES.md): the live data that channels could use
- [../mcp/TRANSPORT.md](../mcp/TRANSPORT.md): how apps connect now
