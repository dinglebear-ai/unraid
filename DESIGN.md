---
name: Unraid
description: "Plugin pages inside Unraid, which look like Unraid, and the logo and wording of two MCP servers."
---

# Design System: Unraid

## Overview

There are two looks here, and each has its place. The MCP and Incus pages are part of Unraid's web page, so they look like Unraid. The logo, the README, the tool icons and the Codex panel belong to the Dinglebear family, so they follow Aurora.

The look is [Aurora](https://github.com/dinglebear-ai/aurora), which all Dinglebear projects share. This file says only what is special here. If the two disagree, Aurora is right.

| For | Read |
| --- | --- |
| The rules of the design | [Aurora's design guide](https://github.com/dinglebear-ai/aurora/blob/main/DESIGN.md) |
| Every color and its job | [Aurora's color list](https://github.com/dinglebear-ai/aurora/blob/main/design/colors.json) |
| Logos, tool icons, banners | [Logos and icons](https://github.com/dinglebear-ai/aurora/blob/main/docs/logos-and-icons.md) |
| How to write | [How we write](https://github.com/dinglebear-ai/aurora/blob/main/docs/writing.md) |

## Where it stands today

| Part | Look | Where |
| --- | --- | --- |
| Settings page and dashboard box of Unraid MCP | Unraid | `plugins/mcp/web/src/` |
| Settings and dashboard box of Incus | Unraid | `plugins/incus/unraid-api-plugin-incus/web/src/` |
| Codex chat panel | Aurora, from an older copy | `plugins/codex/web-src/src/` |
| MCP servers, in Rust and Python | No screens | `unraid-rs/`, `unraid-py/` |

The Codex panel's copy, `plugins/codex/web-src/src/components/aurora.css`, still has darker blue-green surfaces, gradients, and the fonts Inter and JetBrains Mono. Aurora has since moved to navy surfaces, no gradients, IBM Plex Sans and Geist Mono. Update the whole copy in one change.

Until that change is made, a small fix keeps to what is on the screen. Don't restyle half a page in passing, and don't type a new color by hand.

## Colors

The logo has 4 colors of its own: navy `#0f2a3d`, white `#eaf6fc`, blue `#29b6f6` and pink `#f9a8c4`. They stay the same in every theme and are for the logo only.

- **Unraid pages.** The colors come from Unraid's own theme files, `css-variables.css`, `unraid-theme.css` and `theme-variants.css`. They are copies, so don't edit them. Orange is Unraid's color for the main button. Don't bring in Aurora's colors.
- **Codex panel.** Use the `--aurora-*` names and never a value.

## Typography

Unraid pages use Unraid's font, clear-sans. The Codex panel uses Aurora's font names. Code type is for commands, paths and logs.

## Layout

A plugin page keeps to the width that Unraid gives it, with names of settings on the left and fields on the right, as on Unraid's own pages. Dashboard boxes show a state and one or two facts. The Codex panel leaves the page beside it usable, and fills the screen on a phone.

## Components

- **Logo.** It shows three drives, the last one with its light on. `assets/brand/icon.svg` is the source, and `assets/README.md` lists every size.
- **Parts on Unraid pages.** Use the button, field, switch and badge in each plugin's `components/ui/`. They follow Unraid's.
- **Setting.** A name in plain words, the field, and help that says what happens when you change it. Show the name of the variable only as extra.
- **Risky switch.** Says what it opens, next to the switch.
- **Codex parts.** From Aurora, in `plugins/codex/web-src/src/components/aurora/`.
- **Tool icons.** One [Lucide](https://lucide.dev) icon per kind of tool, in `assets/icons/`. `unraid-rs/src/mcp/icons.rs` picks one by a word in the tool's name, and a new kind of tool needs a word there.
- **Banner and GitHub preview.** `assets/brand/banner.png` and `.github/social-preview.png`. The second one is uploaded by hand in the repository settings.

## Words

Write for someone who has never run a server. If a friend would ask "what's that?", pick another word.

- Say what happened, then what to do about it.
- Sentence case for headings. Numerals for counts. No exclamation marks, no emoji and no slogans.
- Don't use operator, upstream, endpoint, credential, capability, expose, provision, invalid or execute. Say admin or you, server or the name of the service, address, key or password, what it can do, offer, set up, not right, and run.
- Keep a technical word where it is a real name, such as a command, a setting or a file, and show it in code type.

## Do's and Don'ts

- Do look at an Unraid page in a light and a dark Unraid theme.
- Do check that Unraid's own menu and pages look the same as before.
- Don't mix the two looks on one page.
- Don't show a color without a word or an icon that says the same.
- Don't add a number, a quote or a made-up result that looks real.
