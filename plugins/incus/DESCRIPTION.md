# Store text for Incus Dev Containers

## One-liner

Give coding agents their own Linux containers on Unraid, with internet access and your home network blocked by default.

## Plugin overview

Run Claude Code, Codex and other coding agents in Linux containers of their own on your Unraid server. They can use the internet, but by default they can't reach common home network, link-local and Tailscale addresses. That is a list of blocked addresses, not a wall that stops everything: check your exceptions and shared folders, test it with the addresses of your own devices, and add stronger protection before you run anything you don't trust.

> **Security:** The plugin runs Incus on your server as root, changes network and firewall rules, and can share folders with containers. Every exception, and every folder a container can write to, opens it a little more. The default block covers a list of IPv4 addresses, so it can't promise that everything private is out of reach. IPv6 is off until there is an equal block for it.

## Draft forum support-thread post

```bbcode
[b]Incus Dev Containers[/b] gives coding agents and MCP servers their own Linux containers on Unraid.

[b]What you get[/b]
[list]
[*]Incus, a program that runs whole Linux systems in containers. It keeps to its own folder and starts and stops with the array.
[*]A settings page to build images, start containers, set their limits and open a terminal
[*]A network of their own that reaches the internet, and by default not your home network, link-local or Tailscale addresses
[/list]

[b]What you need[/b]
[list]
[*]An x86-64 Unraid server with glibc 2.38 or newer and user namespaces
[*]Real storage for Incus's data and the containers' files
[*]An unraid-api that runs on Node.js 22, for the settings page, the image builder, the terminal and the dashboard box
[/list]

[b]Security: read this first[/b]
This plugin runs Incus on your server as root, changes firewall rules, and can share folders with containers. By default it blocks a list of IPv4 addresses. That is not a wall that stops everything. Check every exception and shared folder, test it with your own NAS, router, Tailscale devices and services, and add stronger protection before you run anything you don't trust. IPv6 is off until there is an equal block for it.

[b]Source &amp; issues:[/b] https://github.com/dinglebear-ai/unraid
```

## Categories

`Tools:System`

## Support and listing screenshots

- Support: https://github.com/dinglebear-ai/unraid/issues
- There are no screenshots yet. Before you submit it, take some of the settings, the builder and the containers, with nothing private in them.

## Preparation status

Prepared against plugin release `2026.07.23` and classic package build `53`.

- Local XML and artifact-only CA preflight: passed on 2026-07-23.
- Classic package verification and contract tests: passed on 2026-07-23.
- Existing public URLs: anonymously reachable; the plugin wrapper URL exactly matches the fetched manifest's `pluginURL`.
- New icon URL: expected to become reachable after this draft is merged to `main`.
- Dedicated Unraid forum support thread: not created; the draft uses the public GitHub Issues page.
- Clean-system install, configuration, update, and removal: still required on a disposable supported Unraid host, with the exact Unraid version recorded.
- Portal Validate, Scan, and listing preview: still required after the final XML and icon are public.
- Community Applications submission: intentionally not performed.
