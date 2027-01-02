# Incus Dev Containers for Unraid

Give Claude Code, Codex and other coding agents a small Linux machine of their own on your Unraid
server. They can use the internet, and by default they can't reach your home network, your NAS or your
Tailscale devices.

The machines are containers run by [Incus](https://linuxcontainers.org/incus/). An Incus container
acts like a whole Linux computer, with its own users and services, and not like a single app the way
a Docker container does. They are also a good home for MCP servers that an app starts as a local
program.

> **Know the limits.** The plugin blocks a list of private address ranges. It isn't a wall that stops
> everything. Something private at an address outside that list can still be reached, and every
> exception or shared folder you add opens it a little more. Before you run anything you don't trust,
> [test it](#check-that-the-block-works) with the addresses of your own NAS, router and services.
> IPv6 is off on purpose, because the block only covers IPv4.

It follows the idea of [weisser-zwerg.dev's Incus Codex Jail](https://weisser-zwerg.dev/posts/incus-codex-jail/),
made to work with Unraid's plugins and with a system that is loaded fresh at every boot.

## What you need

- Unraid 7.0.0 or newer on an Intel or AMD computer (x86-64). It needs glibc 2.38 or newer and user
  namespaces, which the plugin checks before it starts.
- Real storage, such as a pool or the array, for Incus's own data and for the containers' files.
- For the settings tabs, the image builder, the dashboard box and the terminal in your browser: an
  `unraid-api` that runs on Node.js 22.

## Install it

1. Install **Incus Dev Containers** from Community Applications. Or open **Plugins > Install Plugin**
   and paste this address:

   ```text
   https://raw.githubusercontent.com/dinglebear-ai/unraid/main/plugins/incus/incus.plg
   ```

   This puts Incus in `/usr/local/incus/` and adds a settings file, `incus.cfg`. If you already have
   that file, it is left alone.
2. Look in `/var/log/syslog` for one of these:
   - `API plugin installed and verified`: everything is there.
   - `classic-only mode`: Incus works, but only from the command line. The settings tabs, the image
     builder, the dashboard box and the browser terminal need
     [one more part](#add-the-api-part-by-hand).
3. Open **Settings > Incus** and go to the **Config** tab, or edit
   `/boot/config/plugins/incus/incus.cfg` yourself. Set:
   - `SERVICE` to `enabled`
   - `JAIL_WORKSPACE_ROOT` to a folder on a real disk or pool, such as
     `/mnt/cache/appdata/agent-jails`
   - `STORAGE_SOURCE` to your own pool, only if you use `zfs`
4. Start the array. If it is running already, run:

   ```bash
   /etc/rc.d/rc.incus start && /usr/local/emhttp/plugins/incus/scripts/incus-init.sh
   ```

If it doesn't start, see [When something goes wrong](#when-something-goes-wrong).

### Add the API part by hand

You only need this when you build the plugin yourself. Build `unraid-api-plugin-incus`, then put its
`dist/`, `package.json` and locked production `node_modules` in
`/usr/local/emhttp/plugins/incus/api-plugin/` and run:

```bash
/usr/local/emhttp/plugins/incus/scripts/install-api-plugin.sh
tail -f /var/log/graphql-api.log
```

The installer waits for a new line in the log that says the part has loaded. It keeps the old one in
`/usr/local/unraid-api/node_modules/unraid-api-plugin-incus.rollback`, and puts it back if the new one
doesn't load.

## Start a container

Use the **Containers** tab in **Settings > Incus**. Or, in a terminal:

```bash
# Use the Incus that came with the plugin. Close this terminal when you are done.
. /usr/local/emhttp/plugins/incus/scripts/incus-env.sh
/usr/local/incus/bin/incus launch images:debian/trixie/cloud agent1 \
  --profile default --profile agent-jail
```

Or through Unraid's API, once the API part is loaded:

```graphql
mutation { launchJail(name: "agent1") }
```

### Check that the block works

```bash
/usr/local/incus/bin/incus exec agent1 -- nc -vz -w2 1.1.1.1 443        # the internet: should work
/usr/local/incus/bin/incus exec agent1 -- nc -vz -w2 192.168.1.1 22     # your network: should fail
/usr/local/incus/bin/incus exec agent1 -- nc -vz -w2 100.64.0.1 443     # Tailscale: should fail
/usr/local/incus/bin/incus exec agent1 -- ip -6 route                    # should show no default route
```

Do the same with the real addresses of your NAS, router and services. On a test server you can lose,
run `tests/live-isolation.sh` as well.

## What you can do in the settings page

- **Containers.** See what is running and how much it uses, start a new container, and open a
  terminal in it. **Details** shows what a container really got: its image, profiles, storage, network,
  CPU and memory limits, and which folder on your server is `/workspace`. You can change the CPU limit,
  the memory limit and that folder for one container, or set them back. Each container gets its own
  folder unless you say otherwise, so they don't write over each other.
- **Builder.** Make your own container images.
  - One search box looks for packages in apt, npm, PyPI and Homebrew at once. Packages from apt become
    part of the system. Packages from npm and PyPI are installed afterwards.
  - Start from a saved preset, from an image you built before, or from a `devcontainer.json`,
    `mise.toml`, `.tool-versions` or a repo with your dotfiles. It tells you what it couldn't carry
    over.
  - Mark one image as the master. New containers use it unless you pick another.
- **Config.** Change every setting below. Address ranges are checked as you add them.

## Settings

They are all in `/boot/config/plugins/incus/incus.cfg`, which both the plugin and the settings page
use. These are the defaults:

| Setting | Default | What it does |
|---|---|---|
| `SERVICE` | `disabled` | `enabled` starts Incus with the array |
| `INCUS_DIR` | `/mnt/user/appdata/incus` | Where Incus keeps its data. It has to be on the array or a pool. |
| `STORAGE_DRIVER` | `dir` | `dir` always works. `zfs` needs a ZFS pool, which you have to name yourself. |
| `STORAGE_SOURCE` | `nvme/incus` | The ZFS pool or dataset. Only used with `STORAGE_DRIVER=zfs`. |
| `STORAGE_POOL_NAME` | `default` | What Incus calls its storage |
| `JAIL_BRIDGE` / `JAIL_SUBNET` | `agentbr0` / `198.18.0.1/24` | The containers' own network. This range (RFC 2544) isn't used in homes, so it won't clash with yours. |
| `JAIL_NAT` / `JAIL_IPV6` | `true` / `none` | `JAIL_IPV6` must stay `none`. With anything else, the setup refuses to run. |
| `ACL_BLOCK` | `10.0.0.0/8,172.16.0.0/12,192.168.0.0/16,169.254.0.0/16,100.64.0.0/10` | The addresses containers can't reach: home networks, link-local and Tailscale |
| `ACL_ALLOW` | *(empty)* | Exceptions to that, such as an AI model on your own network. Keep them as narrow as you can. |
| `ACL_DEFAULT_EGRESS` / `ACL_DEFAULT_INGRESS` | `allow` / `drop` | What happens to all other traffic. Out to the internet is allowed, in from outside is not. |
| `JAIL_IMAGE` | `images:debian/trixie/cloud` | The image for new containers. Its name has to end in `/cloud`, so that it can set itself up. |
| `JAIL_NESTING` | `false` | `true` lets you run Docker or Incus inside a container |
| `JAIL_CPU` / `JAIL_MEMORY` | `2` / `4GiB` | The most each container may use. Empty means no limit. |
| `JAIL_WORKSPACE_ROOT` | `/srv/agent-jails` | The folder on your server that holds the containers' files. It must be in `/srv` or `/mnt`, and on real storage, not in memory. Pick a disk or pool directly and not `/mnt/user`, which can't do the file ownership mapping this needs. |
| `JAIL_AGENT_UID` / `JAIL_AGENT_GID` | `1000` / `1000` | The user and group number of the agent in the container |
| `JAIL_BIND_MOUNTS` | *(empty)* | Folders to share with containers, as `host:container[:ro\|rw]` with commas between them. Without `rw` they are read-only. A folder must be in `/srv`, `/mnt` or `/boot/config/plugins/incus/bind-mounts`, and the ones in that last place stay read-only. Copy an agent's settings there. Don't share your home or system folders. |
| `TS_AUTHKEY` | *(empty)* | A Tailscale key. New containers then join your Tailscale network, if their image has `tailscale`. If it doesn't, nothing happens and nothing is said. |

In the code and in these settings, a container is called a "jail". The settings page says "dev
container". They are the same thing.

## When something goes wrong

Look in `/var/log/incusd.log` and in `$INCUS_DIR/plugin-health`. If Incus can't start, the plugin
cleans up what it had started.

At array start the plugin also sets up the network, the block and the storage, with `incus-init.sh`.

- **If that fails, it tries again** a few times, waiting longer each time, and then gives up. Incus
  stays up with the network setup it has saved. Part of a failed try can already be in there, so
  don't count on the block until this is fixed.
- **You get an Unraid alert.** `plugin-health` says `status=degraded` with the reason, and so do the
  settings page and the dashboard. Syslog has the full output under `incus-init` and
  `incus-init-output`.
- **If it says `incus.cfg rejected:`**, a setting is wrong. It doesn't try again until you change the
  file.
- **It goes away only when `incus-init.sh` runs without an error.** Restarting Incus or running
  `rc.incus status` doesn't clear it. Fix the cause and press **Apply** on the **Config** tab.
- **Meanwhile a watchdog keeps trying.** It restarts Incus only after several failed checks in a row.

If **Apply** fails, your last working settings are put back from `incus.cfg.known-good`.

## Uninstall it

Remove it on Unraid's **Plugins** page. That stops Incus, takes the API part out of `unraid-api` and
removes the program. Your containers in `INCUS_DIR` and your settings on the flash drive stay, so you
can install it again. To delete those too, back them up first and then delete them by hand.

## How it keeps to itself

- **It doesn't mix with the system.** Incus has its own copy of the libraries it needs, in
  `/usr/local/incus/`, and nothing else uses them.
- **It starts fully or not at all.** It checks your server first, and cleans up if a later step fails.
  Incus also needs `nft` and `unsquashfs`, which come with the plugin. Without them, setting up the
  block or building an image hangs without an error.
- **A reboot gives you a clean system.** Unraid loads itself fresh each time. Only `INCUS_DIR` and
  your settings stay.

## For people who build it

### How it fits together

```
┌──────────────────────────────────────────────────────┐
│                     Unraid Host                      │
│                                                      │
│  incus.plg ─── installs ──→ /usr/local/incus/        │
│       │                     (binaries + bundled libs) │
│       │                                              │
│       ├── rc.incus ─────→ start/stop incusd          │
│       │                                              │
│       ├── incus-init.sh ─→ storage pool              │
│       │                    agent-block-lan ACL        │
│       │                    agentbr0 bridge            │
│       │                    agent-jail profile         │
│       │                                              │
│  unraid-api-plugin-incus                             │
│       ├── NestJS module ──→ Incus REST API           │
│       │                     (unix socket, no CLI)    │
│       └── web/ (Vue 3 custom element) ──→ embedded in │
│                    the classic settings page         │
│                                                      │
│  ┌─── agentbr0 (198.18.0.1/24) ───┐                 │
│  │  agent1   agent2   agent3  ...  │                 │
│  │  ✓ Internet  ✗ LAN/NAS/tailnet │                 │
│  └─────────────────────────────────┘                │
└──────────────────────────────────────────────────────┘
```

1. **`incus.plg` and `source/`** are the Unraid plugin. They install Incus, start and stop it with the
   array (`rc.incus`), and hold the settings page. Only this part can install or run `incusd`, because
   the API part can't change the system.
2. **`incus-init.sh`** sets up what `incus.cfg` asks for: the storage pool, the `agent-block-lan` rules,
   the `agentbr0` network and the `agent-jail` profile. It runs at every array start and when you press
   **Apply**. You can run it as often as you like. It makes what is missing and applies the rules and
   the profile again each time. No rules are written into the script itself.
3. **`unraid-api-plugin-incus/`** is the API part, a NestJS and GraphQL add-on for `unraid-api`, with a
   Vue 3 page in `web/` (`<incus-settings-app>`) that shows inside the settings page. It manages
   containers and images through Incus's REST API on its unix socket, and never runs the `incus` command
   for something the API can do. It copies `incus.cfg` to `incus.json` and keeps the two the same.
   The terminal runs over GraphQL subscriptions (`graphql-ws`) on the same `/graphql` address.

Images are built with `distrobuilder`, which comes with the plugin.

### Build tools

Use Node.js 22.22.2 or a newer 22.x, and npm 11.9.0, and run `npm ci` in `unraid-api-plugin-incus/` and in
its `web/`. Unraid supplies the API part's framework packages when it runs. For type checks, the repo
has fixed versions of them and a local stand-in for `@unraid/shared`, so you don't need a copy of Unraid's
own code.

The page stays on TypeScript 5: vue-tsc 3.3.13 still loads `typescript/lib/tsc`, which TypeScript 7.0.2
no longer has. Move on only when Vue's type checker can use the new layout. Keep Vitest and its coverage
package on the same version.

### Release it

Before a release, run the API part's tests and type checks, the page's type check and build,
`scripts/verify-classic-package.sh` and the live test of the block. The release's values must match
`release-manifest.json`. [`MANIFEST.md`](MANIFEST.md) has the exact checksum of the package, how it is
built, what it holds, and what can't be proven about where its parts came from.

The installer checks the SHA-256 before it installs anything. It keeps the previous `.txz` and the
previous API part. If the new API part doesn't load, both go back to the old version, or are removed if
there was none.

Everything for Community Applications is in the public `dinglebear-ai/unraid` repo. Publishing still
needs a clean Validate and Scan in their portal, a test on a clean Unraid, and a review by hand.

### What's in this folder

```
plugins/incus/
├── incus.plg                         # Unraid plugin manifest (XML)
├── release-manifest.json             # Version, package name and checksum of the release
├── source/usr/local/emhttp/plugins/incus/
│   ├── IncusSettings.page             # Settings page entry point
│   ├── IncusDashboard.page            # Dashboard box
│   ├── incus.cfg                      # Default config
│   ├── scripts/
│   │   ├── rc.incus                   # Starts and stops Incus
│   │   ├── incus-env.sh               # Paths and libraries for Incus
│   │   ├── incus-preflight.sh         # Checks the server first
│   │   ├── incus-init.sh              # Sets up what incus.cfg asks for
│   │   ├── incus-health.sh            # Writes plugin-health
│   │   ├── incus-watchdog.sh          # Restarts Incus when it stops answering
│   │   ├── install-api-plugin.sh      # Adds the API part
│   │   └── apply-settings.sh          # Runs when you press Apply
│   ├── event/
│   │   ├── disks_mounted              # Runs when the array starts
│   │   └── unmounting_disks           # Runs when the array stops
│   ├── templates/
│   │   └── agent-jail-profile.yaml.tmpl
│   └── web/
│       └── incus-settings.{js,css}    # The built settings page (from web/)
└── unraid-api-plugin-incus/          # NestJS/GraphQL API plugin
    ├── index.ts                       # Entry point and GraphQL additions
    ├── src/
    │   ├── incus.service.ts           # Talks to Incus
    │   ├── incus-exec.service.ts      # Terminal over GraphQL subscriptions
    │   ├── incus-image-builder.service.ts   # Builds images with distrobuilder
    │   ├── incus-package-search.service.ts  # apt/npm/PyPI/Homebrew search
    │   ├── incus-builder-presets.service.ts # Saved builder presets
    │   ├── incus.resolver.ts          # GraphQL resolvers
    │   ├── config.entity.ts           # Config entity
    │   └── config-sync.service.ts     # Keeps incus.cfg and incus.json the same
    ├── web/                            # The settings page in Vue 3 (builds to dist-web/)
    ├── package.json
    └── tsconfig.json
```

The finished `incus-unraid-*.txz` is attached to GitHub releases and not stored here.

## License

MIT. See [LICENSE](../../LICENSE).

Not affiliated with the LinuxContainers/Incus project or Unraid.
