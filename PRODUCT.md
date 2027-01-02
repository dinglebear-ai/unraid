# Product

<!-- impeccable:product-schema 1 -->
<!-- Written from the README, the code and the Aurora design system, without an interview. The principles are inferred. Correct what is wrong. -->

## Platform

web

## Users

People with an Unraid server at home. They know its web page well, and many have never used an MCP server or a container outside Unraid's own list.

They come to:

- Ask their AI app about disks, logs, containers and VMs.
- Turn the server on and choose what an AI app may do, on a settings page inside Unraid.
- Give a coding agent its own Linux container.
- Chat with Codex on any Unraid page.

## Product Purpose

This repo lets AI apps see and manage an Unraid server. It works when somebody installs a plugin, connects their AI app and gets a true answer about their server.

## Positioning

It works with Unraid's own API and lives inside Unraid's own web page. Each guide says what can be changed and how to turn it off.

## Operating Context

- There are 2 MCP servers, in Rust and in Python, which have no screens, and 3 plugins for Unraid, which do.
- The plugins' pages sit inside Unraid's web page, between pages that Unraid made. People use them with Unraid's own color themes, light and dark.
- The Codex panel opens over any Unraid page and stays there while people move around.
- An Unraid server holds people's data. A wrong step can stop the array or a VM.

## Capabilities and Constraints

- Unraid draws the frame, the menu and the page titles. A plugin must not change them.
- The servers can change things as well as read them. The texts have to say which changes ask first.
- What the Incus plugin blocks is a list of addresses, not a wall. Keep those warnings in full.
- The 2 servers, the plugins and the packages each have their own name. `CLAUDE.md` has the map.
- Words: server, array, disk, share, container, VM, plugin, key. Use Unraid's own names for its menus and buttons.

## Brand Commitments

- Each part has its own name: runraid and unraid-mcp for the servers, and Unraid MCP, Incus Dev Containers and Unraid Codex for the plugins.
- The logo shows three drives, the last one with its light on. Its colors are the same in every theme.
- The look and the wording follow Aurora, the design system of all Dinglebear projects.
- Plain English that someone who never ran a server understands. Whole sentences and sentence case. No emoji.
- Unraid is a company and a product of its own. Inside its web page, its look comes first.

## Evidence on Hand

- `plugins/*/README.md` describe the real pages, and the plugins' tests have made-up data to draw them with.
- There are no testimonials, user counts or benchmarks. Don't invent any.

## Product Principles

1. Inside Unraid, look like Unraid.
2. Say what will change on the server before it does.
3. Off until the person turns it on.
4. A failure says which step failed and what is still as it was.

## Accessibility & Inclusion

- Text has a contrast of at least 4.5:1. Icons, edges of controls and the focus ring have 3:1.
- Everything works from the keyboard, with a visible focus.
- Color never says something alone: a word or an icon says it too.
- When people ask their system for less motion, nothing moves and nothing is lost.

This is what Aurora asks for. Nobody has checked every screen here against it yet.
