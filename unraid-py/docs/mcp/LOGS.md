# Logs

The server writes a log to the screen and to a file.

## Where it is

| How you run it | The file |
|---|---|
| In Docker | `/app/logs/unraid-mcp.log`, which is `unraid-py/logs/unraid-mcp.log` on your computer with Docker Compose |
| From source | `unraid-py/logs/unraid-mcp.log` |
| If it can't make that folder | `.cache/logs/unraid-mcp.log` next to it |

```bash
# Docker
just logs

# From source, in unraid-py/
tail -f logs/unraid-mcp.log
```

With `uvx` or the plugin, the file ends up deep in `uv`'s own folders. Look at your app's log for this server instead.

When the file reaches 10 MB it is cleared and starts over. Older lines are gone.

## Choose how much it writes

| Setting | If you leave it out | What it does |
|---|---|---|
| `UNRAID_MCP_LOG_LEVEL` | `INFO` | `DEBUG`, `INFO`, `WARNING`, `ERROR` or `CRITICAL` |
| `UNRAID_MCP_LOG_FILE` | `unraid-mcp.log` | The name of the file |

> **Only use `DEBUG` for a short time.** It can write whole requests to the log. The server hides what looks like a secret,
> but it can miss one under a name it doesn't know or inside a longer text. Treat a `DEBUG` log as private.

## What is in it

- the settings at the start, without secrets
- every `unraid` request with its action and subaction, and how long it took
- every [live reading](RESOURCES.md) an app asks for
- errors, and what caused them

The token is never written. Addresses are shortened to the host, so a secret in one doesn't end up in the log.
[What it hides](../GUARDRAILS.md#what-it-hides-in-the-log) has the details.

Lines about live readings start with a tag, so you can search for them:

| Tag | What it is about |
|---|---|
| `[STARTUP]` | The first request for a live reading |
| `[AUTOSTART]` | Opening the connections |
| `[RESOURCE]` | The readings themselves, such as a log that was cut short |

```text
[STARTUP] First async operation detected, starting subscriptions...
[AUTOSTART] Initiating subscription auto-start process...
```

## Count errors without the log

```python
unraid(action="health", subaction="diagnose")
```

This shows how often each kind of error happened since the server started, such as `"ToolError:tools/call": 3`.

## For people who change the code

An error in a topic's code goes through `tool_error_handler` first:

- A `ToolError` passes through as it is. Use it for messages people should see.
- `CredentialsNotConfiguredError` becomes a message on how to set the address and key.
- `TimeoutError` becomes a message that Unraid didn't answer in time.
- Anything else is logged in full and becomes a `ToolError` with a general message.

Whatever still gets through is caught by `ErrorHandlingMiddleware`, which turns it into an MCP error and counts it. It adds
the full trace only at `DEBUG`.

`config/logging.py` sets up the log. `redact_sensitive()` in `core/client.py` hides secrets, and `safe_display_url()` in
`core/utils.py` shortens addresses.
