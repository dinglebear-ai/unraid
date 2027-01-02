# Technology choices: unraid-rmcp

## Workspace and compiler

Build in `unraid-rs/`. The Cargo workspace above it only holds shared rules. The
members are the server and command line package `unraid-rmcp`, the frozen crate
`crates/lab-auth` that it needs, and `xtask` for project chores. The program is
called `runraid`.
The workspace uses edition 2024. Rust 1.99.1 is both the oldest version it
supports and the one it is built with. See [Cargo.toml](../../Cargo.toml),
[Cargo.lock](../../Cargo.lock), and [root mise](../../../.mise.toml).

## Runtime and protocol

Tokio runs the async code. The manifest turns on only the Tokio features the
server needs, not `full`. Axum and Tower handle HTTP routes and middleware. RMCP
handles the MCP protocol: its lifecycle, Streamable HTTP, stdio, schemas, and the
questions a server can ask (elicitation). The manifest pins one exact RMCP version.
Check both [Cargo.toml](../../Cargo.toml) and the lockfile when you upgrade it.

How the tools look to an app is this server's own choice: `legacy` gives
`unraid(action=...)`, `atomic` gives `unraid_<action>`, and `both` gives both. All of
them run the same action with the same permission checks.

## Typed GraphQL with flexible presentation

`build.rs` makes the compiler check the Cynic operations in `src/gql_typed.rs`
against the stored copy of Unraid's schema. Our own reqwest client sends them as
JSON over HTTP with rustls, without cynic's `http-reqwest` feature. The typed
results become `serde_json::Value` for the service, the commands, and MCP. The
queries themselves are always typed.

This is on purpose. Mistakes in a query show up when you build, and the code that
prints answers can still handle loose JSON. The compiler cannot prove that a real
server keeps to its schema. Scenario fixtures, fallbacks for older versions, and
tests against a live server each cover a part of that gap. BigInt fields often
arrive as text. Keep the code that accepts both text and numbers, and never turn a
value it can't read into a silent zero.

## Authentication and configuration

`crates/lab-auth` is a frozen crate in this repository, used by version and path. It
checks bearer tokens and OAuth sign-ins and keeps their state. It is not a private
Git dependency. Over MCP, reading needs `unraid:read` and changing something needs
`unraid:admin`, which includes reading. Host helper actions need `unraid:host`,
which nothing else includes. Asking before a risky action comes on top of that.
Commands and stdio run on your own computer, so they are trusted in a different way
from HTTP with a sign-in.

`src/config.rs` loads settings from TOML and the environment. That file and the
[component AGENTS](../../AGENTS.md) say which one wins and where keys are stored.
`UNRAID_API_CA_BUNDLE` takes a PEM file with certificates to trust. Do not
recommend turning the TLS check off as the usual fix for a certificate error.

## Observability and testing

Logs go to stderr, because stdout carries the protocol in stdio mode. `anyhow`
carries errors and where they came from through the client and service, and the MCP
layer turns them into proper MCP errors. The server has a health address and counts
requests. With `UNRAID_RMCP_HISTORY` on, it also keeps readings in `history.db`.

Tests use the `test-support` feature, scenario fixtures, wiremock, and apollo-compiler, which
checks queries against the schema.
`just test` and the main CI job run them with
cargo-nextest. The small `xtask` package has a few tests of its own.
See [development gates](../../../docs/DEVELOPMENT.md).

## Trade-offs and non-goals

The server asks Unraid each time. It does not keep a copy of your server's state.
With the right permission and your yes, it can change things as well as read them,
so it is more than a monitor. A projection changes only what an app sees, not how
data is stored, sent, or fetched. Keep these parts separate when you add an action.

See [ARCH.md](ARCH.md) for request flow and [README](../../README.md) for usage.
