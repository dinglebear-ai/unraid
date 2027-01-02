![Unraid](https://raw.githubusercontent.com/dinglebear-ai/unraid/main/assets/brand/banner.png)

# Unraid

<!-- mcp-name: tv.nashost/unraid-mcp -->

[![PyPI](https://img.shields.io/pypi/v/unraid-mcp)](https://pypi.org/project/unraid-mcp/) [![ghcr.io](https://img.shields.io/badge/ghcr.io-dinglebear--ai%2Funraid--mcp-blue?logo=docker)](https://github.com/dinglebear-ai/unraid/pkgs/container/unraid-mcp)

Ask Claude, Codex or another AI app about your Unraid server, and let it help you run it:
check disks, read logs, restart a container, start a VM.

It works through an MCP server, a program that gives your AI app new tools. This repo has
two of them, one in Rust and one in Python, and three plugins for Unraid itself.

## Which one do I want?

| You want to | Use | Start here |
|---|---|---|
| Run it on your Unraid server, with a settings page | The **Unraid MCP** plugin. It runs the Rust server. | [Plugin guide](plugins/mcp/README.md) |
| Run it on your own computer, or use it from the command line | The Rust server, **runraid** | [Rust guide](unraid-rs/README.md) |
| Run it with Python, or use the live updates it can stream | The Python server, **unraid-mcp** | [Python guide](unraid-py/README.md) |
| Give coding agents their own Linux containers, kept off your home network by default | The **Incus Dev Containers** plugin | [Incus guide](plugins/incus/README.md) |
| Chat with Codex on any Unraid page | The **Unraid Codex** plugin. It needs the Incus plugin. | [Codex guide](plugins/codex/README.md) |

Both servers can change things as well as read them: start and stop containers, VMs and the
array, for example. Each guide says which changes ask you first and how to turn tools off.

## Before you start

Both servers talk to the Unraid API, so you need two things from your Unraid server:

1. **Its API address**, such as `https://tower.local/graphql`.
2. **An API key.** In the Unraid web page, open **Settings > Management Access > API Keys** and
   create one.

The plugin for Unraid can set up both for you.

## Add it to Claude Code or Codex

In Claude Code, run the first line and then the line for the server you want:

```text
/plugin marketplace add dinglebear-ai/unraid
/plugin install unraid-mcp@unraid-mcp   # Python server
/plugin install runraid@unraid-mcp      # Rust server
```

Claude Code then asks for your API address and key, and passes them to the server. To change
them later, open the plugin's settings. The new values are used the next time the server starts.

- **The Python plugin** needs [`uv`](https://docs.astral.sh/uv/). It downloads the server by itself.
- **The Rust plugin** needs the `runraid` program to be installed already, somewhere on your
  `PATH`. See [how to install it](unraid-rs/README.md#install).

The part after the `@` is the name of the plugin list, which is still `unraid-mcp`.

For Codex, add the Rust server with:

```bash
codex mcp add unraid -- runraid mcp
```

Codex doesn't ask for your address and key, so save them in the server's own settings first, as
the [Rust guide](unraid-rs/README.md#settings) shows. To get the skill as well, which teaches
Codex how to use the tools, run `apm install -g dinglebear-ai/unraid/agents/unraid-rs` instead.
The [Python guide](unraid-py/README.md) covers Codex with the Python server.

## Try the Rust server

```bash
cargo install --path unraid-rs --locked     # from this folder
# Set UNRAID_API_URL and UNRAID_API_KEY before you go on.
runraid setup check                        # look at the setup and list what's missing, change nothing
runraid array                              # show the array
runraid serve mcp                          # start the server on port 40010
```

These are the settings you need most:

| Setting | What it is |
|---|---|
| `UNRAID_API_URL` | The address of the Unraid API. Required. |
| `UNRAID_API_KEY` | Your Unraid API key. Required. |
| `UNRAID_API_SKIP_TLS_VERIFY` | `true` accepts a certificate that can't be checked. Default `false`. |
| `UNRAID_RMCP_HOST` / `UNRAID_RMCP_PORT` | Where the server listens. Default `0.0.0.0:40010`, which means every network this computer is on. |
| `UNRAID_RMCP_TOKEN` | The password that AI apps send to the server, called a bearer token |
| `UNRAID_RMCP_AUTH_MODE` | How apps sign in: `bearer` (default, with the token above) or `oauth` (with Google) |

The Rust guide has [all settings](unraid-rs/README.md#settings).

**It is not read-only.** Reading needs the `unraid:read` permission. Changing something, such as
a VM, a container, the array or a notification, needs `unraid:admin`. The token above has both.

By default your app sees one tool, `unraid`. Set `UNRAID_RMCP_PROJECTION` to `atomic` for a
separate tool for each action, or to `both`. The same rules and permissions apply to all three.

If you don't use the Claude Code plugin and want your settings saved to a file, for systemd or
Docker, set them in your terminal, the token too, and run this. It writes them to `~/.unraid/.env`:

```bash
runraid setup plugin-hook          # or: npx -y @dinglebear/unraid setup plugin-hook
```

## Try the Python server

With your address and key set as `UNRAID_API_URL` and `UNRAID_API_KEY`, this starts it on your own
computer, at `http://127.0.0.1:6970/mcp`:

```bash
uvx unraid-mcp
```

It is on PyPI as `unraid-mcp`. The [Python guide](unraid-py/README.md) and
[its docs](unraid-py/docs/) cover setup in each app, settings, sign-in and every tool.

## Names you may run into

This repo was called `unraid-mcp` until 2026-07-27. Two others, `runraid` and `incus-unraid`, are
now part of it. Only the repo was renamed: the PyPI package, the Python container image, the
Claude plugin and the Unraid plugin file are all still called `unraid-mcp`. Some installed plugins
still look for updates at the old address, which GitHub forwards to the new one.

## What's in this repo

| Folder | What it is | Made with | Build and test |
|------|-----------|-----------|--------------|
| [`unraid-py/`](unraid-py/) | **unraid-mcp**, the Python MCP server. On PyPI as `unraid-mcp`. | Python, uv, hatchling | `cd unraid-py && uv run pytest && uv build --wheel` |
| [`unraid-rs/`](unraid-rs/) | **runraid**, the Rust MCP server and command line tool, in one file. On npm as `@dinglebear/unraid`. | Rust, cargo | `cd unraid-rs && cargo fmt --check && cargo clippy --all-targets --features test-support -- -D warnings && cargo test` |
| [`plugins/mcp/`](plugins/mcp/) | Unraid plugin that runs the Rust server on your Unraid box | shell `.plg`, Rust, Vue | `bash plugins/mcp/scripts/build-txz.sh <ver> <runraid-binary>` |
| [`plugins/incus/`](plugins/incus/) | Unraid plugin for Linux containers ("dev containers") that are kept off your home network by default. It includes an add-on for Unraid's own API. | shell `.plg`, NestJS, Vue | `cd plugins/incus && ./scripts/verify-classic-package.sh && ./tests/classic-contract.sh` |
| [`plugins/codex/`](plugins/codex/) | Unraid plugin that puts a Codex chat on Unraid's pages | shell `.plg`, React | `cd plugins/codex && ./tests/contract.sh` |
| [`agents/unraid-py/`](agents/unraid-py/) | Claude Code and Codex plugin for the Python server, named `unraid-mcp` | none | none |
| [`agents/unraid-rs/`](agents/unraid-rs/) | Claude Code and Codex plugin for the Rust server, named `runraid` | none | none |

Claude reads its plugin list from `.claude-plugin/marketplace.json` and Codex reads its own from
`.agents/plugins/marketplace.json`. A check in `meta-ci.yml` makes sure both list the same plugins.
Neither plugin uses Claude Code hooks.

## Work on it

Start with [AGENTS.md](AGENTS.md), the guide for everyone who changes this repo. `CLAUDE.md` and
`GEMINI.md` are links to it. The [list of docs](docs/README.md) leads to
[building and testing](docs/DEVELOPMENT.md), [how it fits together](docs/ARCHITECTURE.md) and
[releasing](docs/RELEASING.md).

## Releases

- **The two servers** are released by release-please. Python versions are tagged `vX.Y.Z` and Rust
  versions `unraid-rs-vX.Y.Z`.
- **The Incus and Codex plugins** have dates for versions, `YYYYMMDD.NNN`, set by
  `.github/scripts/plugin_calver.py` and tagged `incus-v*` and `codex-v*`. The length is always
  the same because Unraid compares versions as plain text.
- **The Unraid MCP plugin** is built from the matching `unraid-rs-vX.Y.Z` tag. Community
  Applications reads it from the `unraid-plugin-latest` release.

The plugins' `.txz` files are attached to GitHub releases and never stored in git.

## License

MIT. See [LICENSE](LICENSE).
