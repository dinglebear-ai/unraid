---
title: Repository architecture
created: 2026-09-27
updated: 2027-01-02
---

# Repository architecture

This repository holds two separate MCP servers (programs that give an AI app new
tools), three Unraid plugins, and two plugins for AI apps. They share rules for
the repository and its releases. They do **not** share one running program. See
[AGENTS.md](../AGENTS.md) for where each part lives and what its package is called.

## Execution paths

This is how a request travels through the Python server:

```text
MCP transport/auth -> unraid(action, subaction)
                  -> domain handler -> shared GraphQL client -> Unraid API
Live resources    -> subscription manager -> graphql-transport-ws -> Unraid API
```

It starts in `unraid-py/src/unraid_mcp/main.py`, and `server.py` puts FastMCP and
its middleware together. The handlers for each topic, the schema documents, the
confirmation guards, the limits on answers, and the HTTP retry and rate limits
are separate modules. Do not cache the whole combined tool: it also makes changes.
Slowing down requests to Unraid is not the same as protecting the server from too
many requests by apps.

This is how a request travels through the Rust server:

```text
HTTP/stdio MCP -> projection/policy -> canonical action -> scope/confirmation
               -> shared dispatcher -> service -> typed GraphQL client -> API
CLI arguments  -> CLI dispatch -----------------> service -> same client -> API
```

A "projection" is the way the actions are shown to an app: `legacy` is one tool,
`atomic` is one tool per action, and `both` is both. `ACTIONS` in
`unraid-rs/src/mcp/schemas.rs` decides each action's name and the permission
(scope) it needs. `tool_filter.rs` applies your on and off lists before the
projection. `action_params.rs` decides which parameters an action takes and needs.
`rmcp_server.rs` turns each call into the same action name before it checks the
rules and calls `tools.rs::dispatch_action`. A projection is not a second server.

The Cynic operations in `gql_typed.rs` are checked against the stored copy of
Unraid's schema. `graphql.rs` sends them over HTTP. Results become
`serde_json::Value` for the command line and MCP. Fallbacks for older APIs, such as
the old and new ways to remove a disk, belong in the GraphQL part and not in the
projections. See the [Rust architecture guide](../unraid-rs/docs/stack/ARCH.md).

## Packaging boundaries

`agents/unraid-py/` starts `uvx unraid-mcp` over stdio, which means the AI app
runs the server itself. `agents/unraid-rs/` starts the installed
`runraid mcp` program. Claude passes its plugin settings on, and Codex and APM use
the settings the server already has. These folders hold manifests, settings, and
skills for AI apps. They are not Unraid plugins. They have no Claude hooks, and
`.mcp.json` passes on the settings that are supported.

`plugins/mcp/` installs the Rust server on Unraid and gives it a settings page. It
runs the server as a user without special rights. It can also run the host helper
beside it as root, on a local socket. Servers on other machines reach that helper
over SSH, with a key that its settings page ties to one command. The program's
version must match the version of the package you ask for.

`plugins/incus/` installs the Incus service on Unraid and takes care of starting
and stopping it, its network, storage, and first setup. The NestJS API plugin
inside it talks to Incus over a Unix socket. The Vue bundles for the settings page
and dashboard ship inside the classic package. The API plugin can't replace the
classic install.

`plugins/codex/` adds the chathead and connects it to Codex's app server. Its
template with instructions for the container's workspace is part of what runs. It
is separate from this repository's AGENTS, CLAUDE, and GEMINI files for developers.

## Trust and configuration

The Unraid API key signs **outgoing** requests to Unraid. MCP tokens and OAuth
sign-ins check **incoming** AI apps. Do not swap them, and do not assume that
stdio and HTTP can be trusted in the same way.

Of the Rust server's tools, `app_search` and `upgrade_check` read from the
internet. They download public lists and pages over HTTPS with an HTTP client of
their own that holds no Unraid keys. `app_search` downloads the whole list, so what
you search for stays on your server. `upgrade_check` asks only for the list, notes,
and start-up script of Unraid releases.

Both servers can change things on your Unraid server. Rust's read and write
scopes and Python's confirmation guards do not save you from picking the wrong
server. The Unraid plugins also install services and change the machine itself.
Their live release checks need a throwaway Unraid server.

Each part loads and stores its own settings. Python keeps them in
`~/.unraid-mcp`. Rust uses `UNRAID_HOME`, `/data` in a container, or `~/.unraid`.
Read that part's guide before you change which setting wins, how certificates are
checked, sign-in on the local computer, or how placeholder values are handled.
Never merge these habits as a side effect of renaming things in the docs.

## Contracts and change impact

A change to a Rust action can touch its catalog entry, parameters, typed query,
service and dispatcher, command line, fixtures, prompt and schema resource,
scopes, and the allowlists of AI apps. Keep one path that does the work, and extend
the contract tests that fit. A change to Python's routing can touch its tool
reference, handlers, list of queries and mutations, mock fixtures, and the tests
for actions that delete things.

Changes across parts also need the checks for equal marketplaces, equal versions,
release tags and manifests, the list of allowed GitHub Actions, and the docs. The
root's CI workflows run only for certain paths, so when you add a shared file,
check that a workflow notices it. See the [development](DEVELOPMENT.md) and
[release](RELEASING.md) guides.
