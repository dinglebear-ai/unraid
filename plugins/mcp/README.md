# unraid-mcp — native Unraid plugin

Packages the Rust `runraid` MCP server as a classic Unraid plugin (`.plg` plus
Slackware `.txz`) with bearer/OAuth authentication, a webGUI settings page,
automatic credential bootstrap, service controls, and log rotation.

## Install on Unraid

Requires Unraid **7.0.0 or newer** on x86-64. In the Unraid webGUI, open
**Plugins → Install Plugin**, paste this published manifest URL, and install:

```text
https://github.com/dinglebear-ai/unraid/releases/download/unraid-plugin-latest/unraid-mcp.plg
```

Use the release asset above. The `unraid-mcp.plg` file in this source directory
is a **build template**, including unresolved version and checksum placeholders;
its raw GitHub URL cannot install the packaged plugin. The published manifest
contains concrete values and downloads the matching versioned `.txz` release
asset automatically.

After installation, open **Settings → Unraid MCP**, check the API connection
settings, and enable the service. A fresh installation leaves the service
disabled until you enable it. Use the configured port and authentication details
when connecting your MCP client.

This repository includes Community Applications metadata, but that alone does
not establish approval or availability in its live catalog. If the plugin does
not appear in Apps, use the published manifest URL above.

If installation fails, include the exact manifest URL, your Unraid version,
and the complete installer output in a [support issue](https://github.com/dinglebear-ai/unraid/issues).
Remove API keys and tokens before posting. A download failure, checksum failure,
and service startup failure need different investigation; include the failing
URL or error message rather than only reporting that installation failed.

## Package layout

- `unraid-mcp.plg` is the manifest template. The package build substitutes the
  version and checksums. The plugin version is a fixed-width epoch-3 string
  derived from the runraid semver by `scripts/plugin-version.sh`
  (`0.3.1` → `3.000.003.001`) so it sorts after every legacy Python-lane
  `2.x` release under Unraid's raw-string version comparison.
- `source/usr/local/emhttp/plugins/unraid-mcp/` contains the webGUI, service
  scripts, updater, and array lifecycle hooks.
- `usr/local/unraid-mcp/bin/runraid` is staged at build time from the matching
  `unraid-rs-vX.Y.Z` release binary. No Python interpreter is bundled.
- `web/` is the Vite/Vue settings application.

## Runtime model

Persistent state lives under `/boot/config/plugins/unraid-mcp/` for the `.env`,
the service-enable flag and the host helper's switches. OAuth state lives in
`/mnt/user/appdata/unraid-mcp/state/`, which `UNRAID_HOME` points at, and
self-updated binaries in `bin/` beside it. The service
refuses to create or modify that tree unless `/mnt/user` is actually mounted,
and ignores overlay binaries that are symlinks or are not root-owned regular
executables. The RAM-rootfs runtime is restored by Unraid on every boot.

`rc.unraid-mcp` starts `runraid serve`, preferring a safe persistent overlay
binary when one has been installed through the settings page. Startup is not
reported successful until the public `/health` endpoint responds. Tailscale
Serve state remembers the published port so stop/restart also cleans stale
routes after a port change or an unexpected server exit.

### Which user runs what

The MCP server faces the network, so it runs as user and group 40010, which has no
account, no capabilities and no files outside its `state/` folder. Earlier releases
ran it as root. The first start after an upgrade copies `auth.db`, `auth-jwt.pem`
and `.env` from the parent folder into `state/` and leaves the originals, so going
back to an older release still works. A port below 1024 adds only the right to bind
it, and a configured CA bundle is copied to `/var/run/unraid-mcp/` because the flash
drive is closed to other users. If that user can't use the binary or `state/`, the
server logs a warning and starts as root as before, and host actions stay off.

`rc.unraid-mcp-helper` runs the [host helper](../../unraid-rs/README.md#host-helper)
while its switch is on. The helper is root with one capability, reading any folder, plus
what each feature that is switched on needs (`rights()` in that script).
It always runs the packaged binary, never the self-updated one, because appdata is
within reach of containers and shares. Its log is
`/var/log/unraid-mcp/host-helper.log`.

The updater downloads the `runraid-linux-x86_64` asset and its SHA-256 file from
a Rust component release, verifies both the digest and reported version, then
atomically replaces the overlay. Public CLI `update` and `reset` commands commit
their change immediately. The settings controller uses internal staged commands
to snapshot the prior overlay; if the new runtime fails its health-checked
startup, it rolls back the binary and restores the previous service. Reset
returns to the plugin-bundled binary. Update checks occur only after an explicit
click.

Existing Python-era `UNRAID_MCP_*` settings are translated at launch and surfaced
through the new Rust settings UI. Saving a migrated field removes its old key.
Live settings changes are transactional: if runraid rejects the health-checked
restart, the previous env and service are restored automatically.
The settings page exposes `UNRAID_RMCP_PROJECTION` with `legacy` (default), `atomic`, and `both` modes. Atomic mode publishes focused `unraid_<action>` tools while preserving the same selector, auth, confirmation, and dispatcher paths. It also exposes `UNRAID_RMCP_ENABLED_TOOLS` and `UNRAID_RMCP_DISABLED_TOOLS` for granular action allow/deny policies; deny selectors win.

## Upgrading from the Python plugin

- **Port**: upgraded boxes keep their existing port (the Python default was
  6970); only fresh installs get the Rust default 40010. Check firewall rules
  and MCP client URLs against whichever port your `.env` actually carries.
- **OAuth**: the Python server auto-enabled Google OAuth when client
  credentials were present. runraid does not — after upgrading, set
  `UNRAID_RMCP_AUTH_MODE=oauth` **and** `UNRAID_RMCP_AUTH_ADMIN_EMAIL` in
  Settings, or the server stays on bearer auth (a warning is logged).
- **Rollback**: the old Python server does not understand the `UNRAID_RMCP_*`
  keys this plugin writes. To roll back to the old Python `.plg`, delete
  `/boot/config/plugins/unraid-mcp/.env` first and let the Python plugin
  re-bootstrap its config.
- **Private CA / TLS**: the Python server overloaded `UNRAID_VERIFY_SSL` as
  either a boolean *or* a path to a CA bundle. runraid splits those: booleans map
  to `UNRAID_API_SKIP_TLS_VERIFY`, and a readable bundle path migrates to
  `UNRAID_API_CA_BUNDLE` ("CA bundle path" in Settings), which keeps verification
  **on** while trusting your CA. If the old value is neither a boolean nor a
  readable file it cannot be migrated, and the service log says so at startup —
  set the bundle path yourself rather than disabling verification.

## Several Unraid servers

The settings page only knows the box it runs on. To manage others as well, add them to
`/boot/config/plugins/unraid-mcp/.env` by hand and restart the service. The page keeps
lines it doesn't manage, and never shows the keys.

```bash
UNRAID_API_NAME='tootie'
UNRAID_SERVERS='shart'
UNRAID_SERVER_SHART_API_URL='https://shart.example/graphql'
UNRAID_SERVER_SHART_API_KEY='...'
```

[Several Unraid Servers](../../unraid-rs/README.md#several-unraid-servers) has the rules.

To use the [host helper on another box](../../unraid-rs/README.md#helpers-on-other-boxes),
install this plugin there too. Then, with the service here started at least once, run
this on the box with the server:

```bash
bash -c '. /usr/local/emhttp/plugins/unraid-mcp/scripts/unraid-mcp-env.sh && /usr/local/unraid-mcp/bin/runraid --server shart host add'
```

It prints a link to the other box's settings page. Letting the server in there, under
**Other servers**, adds one limited line to `/boot/config/ssh/root/authorized_keys` and
leaves the other keys alone. Removing the plugin takes such lines out.

## Update integrity

`Update` in Settings downloads the release binary and checks it three ways
before installing:

1. the co-uploaded `.sha256` (catches a corrupted or truncated download),
2. **GitHub build provenance** — the binary's digest must have an attestation in
   GitHub's attestation store naming this repo and `rust-release.yml` as its
   builder, and
3. the binary's own `--version` must match the tag.

Step 2 matters because step 1 alone proves nothing about authenticity: the
binary and its checksum are uploaded by the same job to the same release, so
anyone able to replace one can replace both. Attestations live in a separate,
GitHub-controlled store, are keyed by digest, and are minted by the
OIDC-authenticated workflow run, so swapped release assets cannot produce a
matching record.

What this is **not**: the check confirms a provenance record exists and names
the expected builder — it does not verify the Sigstore signature chain, which
would require `cosign` or `gh` (neither ships with Unraid). It closes the
swapped-asset hole, not a compromise of GitHub's attestation store itself.

Releases published before provenance existed have no attestation and will be
refused. Install one only if you have verified it another way:

```bash
UNRAID_MCP_SKIP_ATTESTATION=true unraid-mcp-update.sh update <version>
```

## Build

```bash
cd unraid-rs
cargo build --release --locked --target x86_64-unknown-linux-gnu --bin runraid
cd ../plugins/mcp
./scripts/build-txz.sh 0.4.1 ../../unraid-rs/target/x86_64-unknown-linux-gnu/release/runraid
```

The builder verifies `runraid --version`, builds the web bundle, creates a
deterministic root-owned archive, checks the generated manifest, confirms the
embedded x86-64 ELF binary, rejects any retired Python runtime tree, and rejects
binaries requiring newer than glibc 2.40 (the library shipped by the minimum
supported Unraid 7.0.0).

## Release and Community Applications

The `rust-release` workflow builds the binary and plugin from the same
`unraid-rs-vX.Y.Z` source using the repository-pinned Rust 1.97.1 toolchain. It attaches the versioned `.txz` and `.plg` to that
release and refreshes the rolling `unraid-plugin-latest` release asset consumed
by Community Applications. The package manifest itself points back to the
versioned Rust release, so installs remain immutable and checksum-pinned.
