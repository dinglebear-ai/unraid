# Unraid Codex

Chat with Codex, OpenAI's coding agent, on any page of your Unraid server. Click the floating button
and a side panel opens.

Codex runs in a container of its own, as a normal user and not as root, so it doesn't run on Unraid
itself. Only people who are signed in to your Unraid web page can reach it. It opens no port on your
server or your network, and it changes none of Unraid's own files.

## What you need

- Unraid OS 7.0.0 or newer on an Intel or AMD computer (x86-64).
- The **Incus Dev Containers** plugin, installed, turned on and working, before you install this one.
- Internet access from the container to GitHub and OpenAI.
- An OpenAI account to sign in with.

By default the container can't reach your home network or Tailscale devices. That is a list of blocked
addresses, not a wall that stops everything. Look at the block list, its exceptions and the folders you
share before you let Codex run anything you don't trust.

## Install it

Install **Unraid Codex** from Community Applications once the Incus plugin works. The first start:

1. makes a container named `unraid-codex`
2. gives it a folder of its own
3. downloads the newest stable Codex for Linux from GitHub and checks where it came from and its SHA-256
4. tries the Codex commands the plugin needs
5. makes the storage for what Codex remembers
6. starts Codex and connects it to your Unraid web page

Then open **Settings > Codex**, or click the floating button on any page.

Codex is updated once a day, with the same checks. If a new version doesn't work, the old one is put back.

## Backups

What Codex remembers is in an Incus storage volume, `unraid-codex-state`. Once a day an encrypted copy is
saved to:

`/mnt/cache_appdata/appdata/unraid-codex/backups`

The key for these backups is here. Keep a copy of it, because nobody can open the backups without it:

`/boot/config/plugins/unraid-codex/backup.key`

Uninstalling removes the chat, the daily jobs, the package and the connection to your web page. It leaves
the container, what Codex remembers, your backups and your settings.

## When something goes wrong

Look in Unraid's system log for `unraid-codex`. Then look at `codex-appserver.service` in the
`unraid-codex` container.

If the install says that something is missing, that is on purpose. Turn on and set up the Incus plugin,
then install this one again.

## Help

The source is the Codex plugin folder in the `dinglebear-ai/unraid` repo on GitHub. Ask for help and report
problems in its Issues tab.
