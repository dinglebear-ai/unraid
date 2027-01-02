# How the Python Server Is Built

## The parts

An AI app sends a request at the top. It goes down through the server to Unraid's API.

```
MCP Client (Claude Code / Codex / Gemini / HTTP)
    |
    | MCP Protocol (stdio or streamable-http)
    |
    v
+----------------------------------------------+
|  ASGI Middleware Stack                        |
|  (only over HTTP)                             |
|  1. HealthMiddleware     (GET /health)        |
|  2. ReadinessMiddleware  (GET /ready)         |
|  3. WellKnownMiddleware  (how to sign in)     |
|  4. BearerAuthMiddleware (checks the token)   |
+----------------------------------------------+
    |
    v
+----------------------------------------------+
|  FastMCP Server                               |
|  Layers around every call:                    |
|  1. LoggingMiddleware                         |
|  2. ErrorHandlingMiddleware                   |
|  3. SlidingWindowRateLimitingMiddleware       |
|     (540 requests a minute from apps)         |
|  4. StructuredResponseLimitingMiddleware      |
|     (40 KB, then a short note instead)        |
+----------------------------------------------+
    |
    +----> Tools (1)
    |      +-- unraid (19 actions, 179 subactions)
    |      |   +-- _system.py    (25 subactions)
    |      |   +-- _health.py    (4 subactions)
    |      |   +-- _array.py     (14 subactions)
    |      |   +-- _disk.py      (6 subactions)
    |      |   +-- _docker.py    (27 subactions)
    |      |   +-- _vm.py        (9 subactions)
    |      |   +-- _notification (13 subactions)
    |      |   +-- _key.py       (13 subactions)
    |      |   +-- _plugin.py    (8 subactions)
    |      |   +-- _rclone.py    (4 subactions)
    |      |   +-- _setting.py   (6 subactions)
    |      |   +-- _connect.py   (8 subactions)
    |      |   +-- _customization (6 subactions)
    |      |   +-- _oidc.py      (5 subactions)
    |      |   +-- _onboarding.py (11 subactions)
    |      |   +-- _user.py      (1 subaction)
    |      |   +-- _live.py      (17 subactions)
    |      |   +-- subscriptions action -> diagnostics.py (2 subactions: diagnose, test_query)
    |      |   +-- help action (returns the Markdown reference)
    |
    +----> Resources (15)
           +-- unraid://logs/stream
           +-- unraid://live/{action} (14 live readings)
                |
                v
        +---------------------------+
        |  SubscriptionManager      |
        |  (WebSocket connections)  |
        +---------------------------+
                |
                | GraphQL-over-WebSocket
                | (graphql-transport-ws)
                |
                v
        +---------------------------+
        |  Unraid's GraphQL API     |
        +---------------------------+
```

## What happens, step by step

### A call that only reads

1. The app sends `tools/call` with an `action` and a `subaction`
2. Over HTTP, the server checks the bearer token. Over stdio there is none
3. The layers log the call, catch errors, and limit how many calls and how big an answer
4. `unraid()` picks the handler for the action, such as `_handle_docker`
5. The handler takes the ready-made GraphQL query from its `_*_QUERIES` dict
6. `core/client.py` waits if it is asking Unraid too often (`_RateLimiter`: 90 requests at once, then 9 a
   second, because Unraid allows 100 in 10 seconds). Then it sends the query with your key as `x-api-key`.
   If Unraid still says "too many requests" (429), it waits and tries again
7. The handler tidies the answer and sends it to the app

### A call that can lose data or stop things

1. The app sends `tools/call` with a risky subaction
2. `gate_destructive_action()` sees that it is in the `_*_DESTRUCTIVE` set
3. With `confirm=True`, it goes on
4. Without it, the app shows a question with a check box (`_ConfirmAction`)
5. With a yes, it goes on. Otherwise it stops with a `ToolError`
6. The handler sends the GraphQL mutation
7. The app gets the answer

### Reading a live resource

1. The app reads `unraid://live/<action>`
2. The first time, `ensure_subscriptions_started()` opens the WebSockets to Unraid
3. The server looks for the latest reading in `SubscriptionManager.resource_data`
4. If there is one, it sends that with a `_fetched_at` time
5. If it is still connecting, it says "connecting"
6. If the connection failed for good, it says what went wrong
7. If automatic start is off, it asks Unraid once with `subscribe_once`

### Setting the address and key

1. With the plugin, you fill in *Unraid GraphQL API URL* and *Unraid API Key* in its form
2. Claude Code starts the server and gives it those values as `UNRAID_API_URL` and `UNRAID_API_KEY`
3. Without the plugin, you put them in `~/.unraid-mcp/.env` (mode 600) or in the environment
4. The server reads them once, when it starts
5. `unraid(action="health", subaction="setup")` says whether they are set, and how to set them.
   It never asks for them

## Why it is built this way

### One tool

One `unraid` tool with 19 actions (179 subactions) instead of many tools:
- It takes less of the AI model's memory, because there is one description
- The app doesn't have to choose between many tools
- The areas share their parameters

**The price**: answers are not cached. The one tool both reads and changes things, so
FastMCP's `ResponseCachingMiddleware` couldn't tell which answers it may keep. It was removed.

### Ready-made queries

The GraphQL queries are written out in Python dicts, not put together while the server runs:
- Nobody can slip their own GraphQL into them
- They are easy to find and test
- Tests check each one against Unraid's schema (`tests/schema/`)

### Connections that stay open

The WebSockets to Unraid stay open in the background:
- Apps get live readings right away
- The server doesn't have to connect for every reading
- When a connection drops, the server connects again, and waits longer after each failure

## See Also

- [TECH.md](TECH.md): what it is built with
- [../mcp/PATTERNS.md](../mcp/PATTERNS.md): how the code is written
- [../mcp/TOOLS.md](../mcp/TOOLS.md): every action and subaction
