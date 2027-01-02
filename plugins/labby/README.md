# Labby Gateway for Unraid 7

**Candidate only.** This plugin runs the gateway in a persistent Ubuntu guest.
Node, npx, Python and uv/uvx are installed there, not on the NAS. Stdio children
require Labby's documented bubblewrap filesystem isolation; the gateway
never falls back to unsandboxed execution. The stock Unraid 7.3.2 kernel
in native QA did not enforce Labby's required Landlock ruleset, while the
Ubuntu guest's unprivileged bubblewrap backend passed authenticated read-only
Python, Node, and an offline npx package MCP fixture discovery and calls without enabling container
nesting or privileged mode. If bubblewrap fails on a host, stdio connections
fail closed; HTTP gateway operations remain separate.

The pinned uvx launcher currently requires `/proc/self/exe`, which the Labby
2.11.0 stdio isolation deliberately does not expose. Native qualification
therefore verifies installation of uv/uvx but **not uvx-backed MCP launch**.
The equivalent `uv tool run` is not admitted by the pinned release's existing
spawn allowlist. Python servers using their authorized Python entrypoint
passed. Do not disable isolation or broaden the spawn guard to work around
this limitation. Managed mode does not
require the Incus Dev Containers UI. External mode requires explicit selection
and a compatible existing installation. See [runtime ownership](../incus-runtime/README.md).

The intended setup is Settings → Labby Gateway. The service starts disabled.
Enable it after the array mounts. The host proxy listens on loopback only;
use an SSH tunnel (for example, `ssh -L 8765:127.0.0.1:8765 user@server`)
and open the local port. The guest service account owns the gateway state.
Fresh installs use the pinned Labby integration owner bootstrap. Existing
gateway identities are not reset. Uninstall stops the owned guest and retains
its data, config and runtime lease. It does not remove unrelated guests.

## Native qualification evidence

A single disposable licensed Unraid 7.3.2 x86_64 VM, with an XFS array and
no existing Incus runtime, verified the exact candidate runtime and plugin
archives through the native plugin installer (using locally pre-staged
checksum-verified test artifacts, not published URLs). Managed first enable
booted the pinned guest and reached Labby 2.11.0 readiness. Authentication,
required isolated stdio reads, service restart, array stop/start, RAM reboot
restore from flash, and uninstall retention were exercised. Restart and
reboot preserved the same gateway owner and bearer configuration. Removing
the plugin stopped only its owned guest and retained state and runtime
lease; lease release correctly refused until the disposable test instance
was explicitly removed, then stopped and removed the managed runtime.

The test did not qualify public download URLs, coexistence with a separately
installed classic Incus plugin, or the uvx launcher. The exact release
artifact still needs its qualification decision and release verification.

## Build and qualification

From this directory run `python3 scripts/package.py /tmp/labby-preview`.
The separate lease helper and UI packages are reproducible. The preview PLG
is not an install URL. The runtime archive is built separately; never use
the classic mixed package in its place. Run the offline checks in
[plugin CI](../../.github/workflows/labby-plugin-ci.yml). Use
`python3 tests/gateway-smoke.py /path/to/labby --node-binary /path/to/node`
on Linux to verify isolated stdio discovery and reads.

Before publishing, qualify the exact runtime on a disposable stock Unraid
host with a mounted array: check prerequisites, first enable, authenticated
reads through both stdio providers, reboot, array stop/start, retained data,
uninstall and reinstall, including coexistence with external Incus. Check
the runtime dependency redistribution requirements. Record the reviewed
manifest in ../incus-runtime/qualified/runtime-manifest.json only after
qualification. Run the packager with --release and the matching archive.
Publish the runtime, lease and gateway archives together under the versioned
tag before promoting the PLG. Keep ca/labby.xml.in inactive until installation
from published URLs is verified. Do not submit the preview to Community Apps.

The bundled icon comes from dinglebear-ai/labby, crates/labby/src/mcp/assets/icons/labby.png.
