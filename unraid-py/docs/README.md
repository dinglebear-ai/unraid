# Guides for the Python server

Start with the [README](../README.md). It covers installing, connecting your AI app and everyday use. These
guides go further.

## Set it up

| Guide | What it covers |
|---|---|
| [Setup](SETUP.md) | Every way to install it, step by step, and what to do when it doesn't work |
| [Connect your app](mcp/CONNECT.md) | Claude Code, Claude Desktop, Codex, Gemini and others |
| [Run it in Docker](mcp/DEPLOY.md) | Docker, updates and running it behind a reverse proxy |
| [Who can use it](AUTHENTICATION.md) | The token, and sign-in with Google |
| [Configuration](CONFIG.md) | Where settings live and the built-in limits |
| [All settings](mcp/ENV.md) | Every setting, in one list |

## Use it

| Guide | What it covers |
|---|---|
| [What the tool can do](mcp/TOOLS.md) | All 19 actions and 179 subactions |
| [Risky actions](DESTRUCTIVE_ACTIONS.md) | The 26 that need a yes, and how to try them safely |
| [The question before a risky action](mcp/ELICITATION.md) | How your app asks you, and what happens if it can't |
| [Live readings](mcp/RESOURCES.md) | CPU, memory, temperatures and logs as they change |
| [How it stays safe](GUARDRAILS.md) | How it protects your keys and your server |
| [Logs](mcp/LOGS.md) | Where the log is and what is in it |

## How it talks to apps

| Guide | What it covers |
|---|---|
| [Ways to connect](mcp/TRANSPORT.md) | `stdio`, `streamable-http` and the older `sse` |
| [Sign-in in detail](mcp/AUTH.md) | Headers, answers and limits, for people who write a client |
| [Web addresses](mcp/WEBMCP.md) | `/mcp`, `/health`, `/ready` and the rest |

## Build it

| Guide | What it covers |
|---|---|
| [Development](mcp/DEV.md) | Running it from source and changing it |
| [Tests](mcp/TESTS.md) | The test suites and how to run them |
| [How it is built](stack/ARCH.md) | The parts and how a request moves through them |
| [Plugin and marketplace](MARKETPLACE.md) | The Claude Code and Codex plugin |
| [Publishing](PUBLISHING.md) and [rolling back](ROLLBACK.md) | Releases, and what to do after a bad one |
| [Inventory](INVENTORY.md) | Everything the package contains |
| [Release checklist](CHECKLIST.md) | What to check before a release |

More for builders is in [`mcp/`](mcp/), [`plugin/`](plugin/), [`repo/`](repo/) and [`stack/`](stack/).
`unraid/` holds copies of Unraid's API schema. `review/` and `sessions/` are old notes, kept as they were.
