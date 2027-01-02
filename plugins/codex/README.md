# Unraid Codex

Chat with Codex, OpenAI's coding agent, on any page of your Unraid server. Click the floating button
and a side panel opens. Your conversation stays there while you move between pages.

Codex runs in a container of its own, as a normal user and not as root, so it doesn't run on Unraid
itself. Only people who are signed in to your Unraid web page can reach it. It opens no port on your
server or your network, and it changes none of Unraid's own files.

## What you need

- Unraid OS 7.0.0 or newer on an Intel or AMD computer (x86-64).
- The [Incus Dev Containers](../incus/README.md) plugin, which runs the container. Install it, turn it
  on and make sure it works first. Its storage and its `agent-jail` profile have to exist already.
- Internet access from that container to GitHub and OpenAI.
- An OpenAI account to sign in with.

> **Know the limits.** By default the container can't reach your home network or Tailscale devices. That
> is a list of blocked addresses, not a wall that stops everything. Look at the block list, its
> exceptions and the folders you share before you let Codex run anything you don't trust.

## Install it

Install **Unraid Codex** from Community Applications. The first time the array is running, the plugin:

1. checks that Incus runs and that its profile and storage exist
2. makes a container named `unraid-codex`
3. gives it a folder of its own, inside Incus's `JAIL_WORKSPACE_ROOT`
4. downloads the newest stable Codex for Linux from GitHub, checks where it came from and its SHA-256,
   and tries the commands the plugin needs
5. makes a storage volume, `unraid-codex-state`, for what Codex remembers
6. starts Codex and connects it to your Unraid web page

If a step fails, you can run it again. It keeps your container and files, doesn't download Codex again if
the newest one already works, and repairs the rest.

Then open **Settings > Codex**, or click the floating button on any page, and sign in with ChatGPT. It
shows you a code to enter on OpenAI's site.

## What you can do

- Start a new conversation, or go on with an old one, on any page.
- Watch the answer appear as it is written.
- Approve commands and file changes before Codex makes them, and fill in forms that an MCP server sends.
- Pick a keyboard shortcut that opens the chat.
- See whether Codex is connected and signed in, and what is wrong if it isn't.

## Updates

Once a day the plugin looks for a new Codex and checks it in the same way. If GitHub can't be reached,
you keep the version you have. If the new one doesn't work, the old one is put back.

## Backups

What Codex remembers is in the `unraid-codex-state` volume, apart from the container. Once a day the
plugin saves an encrypted copy of it to:

`/mnt/cache_appdata/appdata/unraid-codex/backups`

The key for these backups is here:

`/boot/config/plugins/unraid-codex/backup.key`

**Keep a copy of `backup.key`.** Without it, nobody can open the backups, you included. Each backup also
has a `.sha256` and a `.hmac` file beside it. Keep all 3 together.

### Get a backup back

First check it. This changes nothing:

```bash
/usr/local/emhttp/plugins/unraid-codex/scripts/restore-state.sh \
  /mnt/cache_appdata/appdata/unraid-codex/backups/unraid-codex-state-YYYYMMDD-HHMMSS.tar.gz.enc
```

If the check passes, restore it:

```bash
/usr/local/emhttp/plugins/unraid-codex/scripts/restore-state.sh --force \
  /mnt/cache_appdata/appdata/unraid-codex/backups/unraid-codex-state-YYYYMMDD-HHMMSS.tar.gz.enc
```

This stops the container for a moment, swaps the volume and checks that Codex works. Your old data is kept
in a volume named `unraid-codex-state-pre-restore-*`, with the time. If Codex doesn't start with the
restored data, the old data is put back, and the failed copy is kept so you can look at it.

Add `--discard-rollback` only when you are so short of space that you can do without that safety copy.

## Uninstall it

Uninstalling removes the chat, the daily jobs, the package and the connection to your web page. It leaves the
container, what Codex remembers, your backups and your settings on the flash drive, so you can install it
again without losing anything.

## When something goes wrong

- Look in Unraid's system log for `unraid-codex`.
- Then look at the `unraid-codex` container, and at the log of its `codex-appserver.service`, through Incus.
- If the install says that something is missing, that is on purpose. Turn on and set up the Incus plugin, then
  install this one again.
- Ask for help in the [issues](https://github.com/dinglebear-ai/unraid/issues).

## For people who build it

### How it works

The browser talks to Codex's app-server with JSON-RPC over a WebSocket. That goes through Unraid's own
`/webterminal/` proxy, which already checks that you are signed in, to a Unix socket. So there is no
separate Codex port. The chat is drawn in a shadow root, so its looks and Unraid's don't affect each other.

Nothing is tied to one version of Unraid or one storage layout: the plugin uses the storage pool, profile,
workspace folder and start script that the Incus plugin is set to. The backup and restore scripts need only
Bash, coreutils, OpenSSL and the Incus command, not Python on Unraid. The Python helpers run in the container.

### Which Unraid versions

The plugin file sets Unraid OS 7.0.0 as the minimum supported release. Unraid 6.x and computers that aren't
x86-64 don't work. The tests cover that limit, the XML, the syntax of the PHP pages, the package and its
permissions, the scripts and the browser files. They can't copy Unraid's own web page and plugin manager, so
the last check before a release is a try on a real, supported Unraid.

### Build and test it

Install the browser part's packages once:

`npm ci --no-audit --no-fund --prefix web-src`

Run all the tests:

`./tests/contract.sh`

Prepare a release, with its package, checksums and checks:

`./scripts/prepare-release.sh 20260805.001 35`

Check a release you prepared before:

`./scripts/verify-release.sh`

Build only the package. It needs a version that is a date (`YYYYMMDD.NNN`) and a build number:

`./scripts/build-package.sh 20260805.001 35`

### Community Applications

Community Applications reads this plugin straight from the public `dinglebear-ai/unraid` repo. The repo's own
details are in `/ca_profile.xml`. The plugin's are in `plugins/codex/ca/unraid-codex.xml`, which points to the
plugin file, icon, README, support page and releases here.

To publish, enter `https://github.com/dinglebear-ai/unraid` in the Community Applications portal. Run Validate
and Scan before you ask for a review.
