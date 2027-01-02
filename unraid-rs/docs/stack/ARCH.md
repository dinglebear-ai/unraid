# Architecture: unraid-rmcp

`unraid-rmcp` lets AI apps (over MCP) and the `runraid` command read and change
things through Unraid's GraphQL API. The list of actions and the permission each
one needs is `src/mcp/schemas.rs::ACTIONS`. Point to it instead of writing counts
into the docs.

## Request flow

```text
HTTP MCP -> host/origin/auth middleware -> RMCP handler
stdio MCP -----------------------------> RMCP handler
    -> resolve legacy/atomic tool name to canonical action
    -> enabled-action policy, scope check, argument/confirmation guards
    -> tools.rs::dispatch_action -> UnraidService -> UnraidClient
    -> typed cynic operation over reqwest -> Unraid GraphQL API
    -> typed result -> serde_json::Value -> bounded MCP response

CLI -> src/cli parsing/dispatch -> UnraidService -> same UnraidClient
    -> typed result -> Value -> human-readable or JSON output
```

A projection is how the actions look to an app. `legacy` is the default and gives
one tool, `unraid(action=...)`. `atomic` gives one `unraid_<action>` tool per
action, and `both` gives both. The on and off lists apply to the actions before
the projection, so an app can't get around a disabled action through the other
layout. Both layouts go through the same code, so permissions and confirmations
work the same in each.

## Ownership by module

| Source | What it does |
| --- | --- |
| `src/main.rs` | Starting up, choosing the mode, the sign-in rules, and the check that keeps an open server off the network |
| `src/config.rs` | Settings from TOML and the environment, and which one wins |
| `src/mcp/schemas.rs` | The actions, their permissions, and the tools an app sees |
| `src/mcp/action_params.rs` | Which parameters each action takes and needs |
| `src/mcp/tool_filter.rs` | The lists that turn actions on and off |
| `src/mcp/rmcp_server.rs` | Turning tool names into actions, the MCP handler, permissions, and the schema resource |
| `src/mcp/elicitation.rs` | Asking before risky actions |
| `src/mcp/tools.rs` | Running the action and shaping the answer |
| `src/app.rs` | A thin layer that passes calls on |
| `src/graphql.rs` | HTTP requests, running typed operations, and differences between API versions |
| `src/gql_typed.rs` and `build.rs` | Cynic types checked against the stored copy of Unraid's schema |
| `src/cli/` | Commands: reading, running, and printing them |
| `src/mock.rs` | A stand-in for Unraid's API with several scenarios, behind `test-support` |

Do not put GraphQL logic in the projection, and do not build a second dispatcher
for the `atomic` layout. Differences between API versions, such as the two forms of
removing a disk, belong in the client and need fixtures and tests.

## Authentication and safety

The sign-in that apps use and the key that the server sends to Unraid are two
different things. `main.rs::build_auth_policy` turns the sign-in off when the
server listens only on this computer (`is_loopback_host`) or when a setting says
so. A separate check at startup stops a server without sign-in from listening to
other computers. Do not weaken either one for convenience. Stdio is a trusted
local pipe, and commands run as you.

For authenticated MCP calls, `Scope::Read` requires `unraid:read`,
`Scope::Write` requires `unraid:admin`, and admin includes read access.
`Scope::Host` requires `unraid:host`, which nothing else includes. Only
information that needs no permission, such as `help`, uses `Scope::None`. Unknown
actions are refused. Asking before a risky action is separate from permissions.

Anyone can open `/health`. It tells you whether Unraid answers, not that every
action works. A live test needs a throwaway Unraid server that you chose for it,
above all when you test changes, installing, or updating.

## Host helper

The Unraid plugin can run a second process, `runraid host-helper`, as root. It does
what the GraphQL API can't, over a Unix socket that only the MCP server's own user
may use. `src/host/protocol.rs` defines every request. The helper reads the owner's
switches from a root-only file for each one, and keeps only the capabilities its
features need. `src/host/client.rs` refuses to send anything until it is bound to a
caller who signed in with `unraid:host`. The one exception is the hourly change log, which
acts for no person: it binds itself, only asks for the fingerprints of settings files behind a
switch of its own, and `config_changes` shows those only to callers with `unraid:host`.

Every request also says which box it is for, by the flash and license GUIDs that the
chosen server's API reports. The helper refuses one that doesn't match its own, so
with several servers a call for another box never gets this box's data.

A helper on another box is reached over SSH (`src/host/ssh.rs`). The settings page there
adds this server's key to root's `authorized_keys` with a forced command,
`runraid host-relay`, run as the MCP server's user. The relay copies one request to the
helper's socket and the answer back, so the helper needs no second way in and makes the
same checks. The client accepts only the host key that came with the pairing.

## Typed wire contract and output

Cynic checks each operation against `schema/unraid-schema.graphql`, and the shared
reqwest client sends it with `x-api-key`. Above that layer, results are JSON
values. The schema-contract tests check operations and fixtures. They can't check
everything a real API does. Keep the code that copes with nulls, BigInt values,
and older versions, because real servers differ from the captured schemas.

Paging, filters, and limits on the size of an answer exist for MCP, not for every
command. `status`, `app_search`, `upgrade_check`, the history actions and the
host helper actions are MCP-only; setup, doctor and `host add` are CLI-only. In
examples, say whether you mean MCP or a command. Don't promise that both can do
the same.

## Discovery and errors

The `unraid://schema/mcp-tool` resource describes the tools an app sees now, and
the `server_summary` prompt names them the same way. Update the discovery tests
whenever you change the on and off lists or how schemas are made.

A wrong setting should stop the server at startup and say why. Tool names,
arguments, or permissions that aren't right are refused in the MCP layer. HTTP,
GraphQL, and TLS errors from Unraid say what went wrong without showing a key.
Trust a CA bundle rather than turning the certificate check off.

See [TECH.md](TECH.md), [component guide](../../AGENTS.md), and
[repository architecture](../../../docs/ARCHITECTURE.md).
