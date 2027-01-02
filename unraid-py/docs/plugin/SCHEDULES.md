# Scheduled Tasks: unraid-mcp

## Status

unraid-mcp has no scheduled tasks. While it runs, it keeps its live connections to Unraid open.

## Live readings start when you first need them

With `UNRAID_AUTO_START_SUBSCRIPTIONS=true` (the default), the server opens its live connections to
Unraid the first time an app reads a live resource or asks for `subscriptions/diagnose`. That first
read can say `connecting`. Read it again a moment later.

## Ideas for later

Scheduled tasks could:
- Report on the server's health
- Start a parity check
- Archive old notifications
- Start backups

## See Also

- [../mcp/RESOURCES.md](../mcp/RESOURCES.md): live data
- [../mcp/ENV.md](../mcp/ENV.md): the settings for it
