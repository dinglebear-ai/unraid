# Unraid MCP plugin

Lets Claude, Codex and other AI apps see and manage your Unraid server. It runs
[runraid](../../unraid-rs/README.md), an MCP server, on your Unraid box, and adds a settings page
for it. An MCP server is a program that gives your AI app new tools.

It sets up its own API key and password when you install it, starts with the array, keeps its logs
small, and can update itself when you ask it to.

## Install it

You need Unraid **7.0.0 or newer** on an Intel or AMD computer (x86-64).

1. In the Unraid web page, open **Plugins > Install Plugin**.
2. Paste this address and install:

   ```text
   https://github.com/dinglebear-ai/unraid/releases/download/unraid-plugin-latest/unraid-mcp.plg
   ```

3. Open **Settings > Unraid MCP**. The installer makes an Unraid API key with the admin role and
   fills it in. If the **API key** field is empty, it couldn't, so create a key under **Settings >
   Management Access > API Keys** and paste it in.
4. Turn the server on. It stays off until you do.
5. Connect your AI app with the port and the token from that page.
   [Connect your AI app](../../unraid-rs/README.md#connect-your-ai-app) shows how.

The plugin may also be in the **Apps** tab. If you don't find it there, use the address above.

Don't install the `unraid-mcp.plg` file from this folder. It is a template that the build fills in,
so it has no real version or checksums. The address above has the finished one.

### If the install fails

Open an [issue](https://github.com/dinglebear-ai/unraid/issues) with the address you used, your
Unraid version and everything the installer printed. Take out API keys and tokens first. Say which
step failed and copy the exact message: a failed download, a wrong checksum and a server that won't
start have different causes.

## Choose what apps can do

On the settings page you can:

- turn actions on or off, with **Enabled tools** and **Disabled tools**
  (`UNRAID_RMCP_ENABLED_TOOLS` and `UNRAID_RMCP_DISABLED_TOOLS`). An action on both lists is off.
- choose with **Tool projection** (`UNRAID_RMCP_PROJECTION`) whether apps see one tool (`legacy`,
  the default), a tool named `unraid_<action>` for each action (`atomic`), or `both`. The same
  actions, sign-in and confirmations apply to all three.
- switch on the [host helper](../../unraid-rs/README.md#host-helper), for things that Unraid's API
  can't do.

If the server doesn't start with your new settings, the page puts the old ones back and starts it
again.

## Updates

Updates are only looked for when you click **Check**. If there is one, **Update to** and its version
appear. That button downloads the new program and checks it in
three ways before it uses it:

1. It matches the `.sha256` file beside it, so the download isn't damaged or cut short.
2. **GitHub has a build record for it**, which says that this repo's `rust-release.yml` built exactly
   this file.
3. The program itself reports the version it was released as.

The second check matters because the program and its checksum are uploaded together. Someone who can
swap one can swap both. The build records are kept apart, by GitHub, and only the signed-in build can
add one, so a swapped file has none.

It is **not** a full check of the signature, which needs `cosign` or `gh`, and Unraid has neither. It
guards against a swapped download, not against someone who breaks into GitHub's own records.

If the new program doesn't start and report that it is healthy, the page goes back to the old one.
**Revert to bundled** goes back to the version that came with the plugin.

Releases from before these build records existed are refused. Install one only if you have checked it
in another way:

```bash
UNRAID_MCP_SKIP_ATTESTATION=true /usr/local/emhttp/plugins/unraid-mcp/scripts/unraid-mcp-update.sh update <version>
```

Run this way, in a terminal, `update` and `reset` take effect at once.

## Several Unraid servers

The settings page only knows the box it runs on. To manage others as well, add them to
`/boot/config/plugins/unraid-mcp/.env` by hand and restart the server. The page keeps
lines it doesn't manage, and never shows the keys.

```bash
UNRAID_API_NAME='tootie'
UNRAID_SERVERS='shart'
UNRAID_SERVER_SHART_API_URL='https://shart.example/graphql'
UNRAID_SERVER_SHART_API_KEY='...'
```

[Several Unraid servers](../../unraid-rs/README.md#several-unraid-servers) has the rules.

To use the [host helper on another box](../../unraid-rs/README.md#helpers-on-other-boxes),
install this plugin there too. Then, with the server here started at least once, run
this on the box with the server:

```bash
bash -c '. /usr/local/emhttp/plugins/unraid-mcp/scripts/unraid-mcp-env.sh && /usr/local/unraid-mcp/bin/runraid --server shart host add'
```

It prints a link to the other box's settings page. Letting the server in there, under
**Other servers**, adds one limited line to `/boot/config/ssh/root/authorized_keys` and
leaves the other keys alone. Removing the plugin takes such lines out.

## Coming from the Python plugin

Older versions of this plugin ran the Python server. Your settings are carried over: old
`UNRAID_MCP_*` names still work, show up on the new page, and are replaced when you save them. Check
these:

- **Port.** You keep the port you had, which was 6970 unless you changed it. Only new installs use
  40010. Look at the port in your `.env` if a firewall rule or an app's address doesn't match.
- **Google sign-in.** The Python server turned it on by itself once it had a Google client ID and
  secret. This one doesn't. Set `UNRAID_RMCP_AUTH_MODE=oauth` **and** `UNRAID_RMCP_AUTH_ADMIN_EMAIL`
  on the settings page. Until then it uses the token, and says so in the log.
- **Your own certificate.** `UNRAID_VERIFY_SSL` used to be either yes or no, or a path to a file with
  certificates. Those are 2 settings now. Yes or no becomes `UNRAID_API_SKIP_TLS_VERIFY`. A path to a
  file it can read becomes `UNRAID_API_CA_BUNDLE` (**CA bundle path** on the page), which trusts your
  certificate and **keeps the check on**. Anything else can't be carried over, and the log says so at
  startup. Set the path yourself then, and don't turn the check off.
- **Going back.** The old Python server doesn't understand the `UNRAID_RMCP_*` names. Before you
  install the old `.plg` again, delete `/boot/config/plugins/unraid-mcp/.env` and let it make a new
  one.

## Where things are kept

| What | Where |
|---|---|
| Settings, whether the server is on, and the host helper's switches | `/boot/config/plugins/unraid-mcp/` |
| Sign-in data (`UNRAID_HOME` points here) | `/mnt/user/appdata/unraid-mcp/state/` |
| A version you updated to | `/mnt/user/appdata/unraid-mcp/bin/` |
| The version that came with the plugin | `/usr/local/unraid-mcp/bin/runraid`. Unraid puts it back at every boot. |
| The host helper's log | `/var/log/unraid-mcp/host-helper.log` |

The server doesn't touch the appdata folder unless `/mnt/user` is really there. It also ignores an
updated program that is a link, or that doesn't belong to root.

### Which user runs what

The MCP server can be reached from your network, so it doesn't run as root. It runs as user and group
40010, which has no account, no special rights and no files outside its `state/` folder.

- **After an upgrade from a version that ran as root**, the first start copies `auth.db`,
  `auth-jwt.pem` and `.env` from the folder above into `state/`. The originals stay, so going back to
  an older version still works.
- **A port below 1024** adds only the right to use that port.
- **A certificate file you set** is copied to `/var/run/unraid-mcp/`, because other users can't read
  the flash drive.
- **If that user can't use the program or `state/`**, the server doesn't start, and the log says what
  to check. It never runs as root.
- **A server that updated itself** keeps its program in appdata. It is used only while it is newer than
  the one that came with the plugin, and root never runs it, not even to ask for its version.

`rc.unraid-mcp-helper` runs the [host helper](../../unraid-rs/README.md#host-helper)
while its switch is on. The helper is root, but with only one of root's rights, reading any folder,
plus what each feature you switch on needs (`rights()` in that script). It always runs the program
that came with the plugin, never an updated one, because containers and shares can reach appdata.

## For people who build it

### What's in this folder

- `unraid-mcp.plg` is the template. The build fills in the version and the checksums. The plugin's
  version comes from runraid's, through `scripts/plugin-version.sh` (`0.3.1` becomes
  `3.000.003.001`). Unraid compares versions as plain text, and this way every new one sorts after
  the old Python versions, `2.x`.
- `source/usr/local/emhttp/plugins/unraid-mcp/` has the settings page, the scripts that start, stop
  and update the server, and the hooks for when the array starts and stops.
- `web/` is the settings page's app, in Vite and Vue.
- `usr/local/unraid-mcp/bin/runraid` is added by the build, from the matching `unraid-rs-vX.Y.Z`
  release. There is no Python in the package.

### How it starts

`rc.unraid-mcp` starts `runraid serve`. It picks the updated program if there is one it can trust, and
the one from the plugin if not. It reports success only after `/health` answers. If you use Tailscale
Serve, it remembers the port it opened, so a stop or restart also removes the old route after you
change the port or the server quits by itself.

An update is a `runraid-linux-x86_64` file and its SHA-256 from a Rust release. The new file replaces
the old one in a single step. The settings page keeps a copy of the old one until the new one is
healthy.

### Build it

```bash
cd unraid-rs
cargo build --release --locked --target x86_64-unknown-linux-gnu --bin runraid
cd ../plugins/mcp
./scripts/build-txz.sh 0.4.1 ../../unraid-rs/target/x86_64-unknown-linux-gnu/release/runraid
```

Use the version that `runraid --version` prints in place of `0.4.1`.

The build stops if:

- `runraid --version` doesn't match the version you gave
- the finished `.plg` isn't right
- the program isn't an x86-64 one
- an old Python folder is left in the package
- the program needs a newer glibc than 2.40, the one in Unraid 7.0.0

The same input always gives the same package, with every file owned by root.

### Release it

The `rust-release` workflow builds the program and the plugin from the same `unraid-rs-vX.Y.Z` tag,
with Rust 1.99.1. It adds the `.txz` and `.plg` to that release, and updates the
`unraid-plugin-latest` release that Community Applications reads. The `.plg` always points at the
release with its own version and checks its checksum, so an install never changes afterwards.
