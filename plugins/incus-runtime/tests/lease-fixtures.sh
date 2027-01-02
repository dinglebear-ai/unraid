#!/bin/bash
# Isolated fixture: all runtime operations use a stub, not a real Incus daemon.
set -euo pipefail
[[ $EUID != 0 ]] || { echo "Run as non-root"; exit 2; }
script="$(cd "$(dirname "$0")/.." && pwd)/source/usr/local/incus-runtime/bin/lease"
root="$(mktemp -d /tmp/incus-runtime-test.XXXXXX)"
trap 'rm -rf -- "$root"' EXIT
export INCUS_RUNTIME_TEST_ROOT="$root"
mkdir -p "$root/usr/local/incus/bin" "$root/boot/config/plugins/incus" "$root/mnt/user/appdata/incus" "$root/var/run"
cat > "$root/boot/config/plugins/incus/incus.cfg" <<'CFG'
INCUS_DIR="/mnt/user/appdata/incus" # fixture
STORAGE_POOL_NAME="default"
JAIL_BRIDGE="agentbr0"
ACL_NAME="agent-block-lan"
CFG
touch "$root/mnt/user/appdata/incus/unix.socket"
# Simulate classic package provenance while daemon fixture is running.
classic_name=incus-unraid-7.0.0-61-x86_64-1
mkdir -p "$root/usr/local/emhttp/plugins/incus" "$root/var/log/packages"
printf '20270101.001+61\n' >"$root/usr/local/emhttp/plugins/incus/build-id"
touch "$root/var/log/packages/$classic_name"
tar -cJf "$root/boot/config/plugins/incus/$classic_name.txz" -C "$root" usr/local/emhttp/plugins/incus/build-id
classic_digest="$(sha256sum "$root/boot/config/plugins/incus/$classic_name.txz" | cut -d ' ' -f 1)"
cat > "$root/usr/local/incus/bin/incus" <<'STUB'
#!/bin/bash
set -eu
case "$1 $2" in
  "query local:/1.0") printf '{"environment":{"server_version":"%s"}}\n' "${FIXTURE_VERSION:-7.0.2}" ;;
  "query local:/1.0/storage-pools/default") printf '{"name":"default","driver":"dir","status":"Created"}\n' ;;
  "query local:/1.0/networks/agentbr0") printf '{"name":"agentbr0","type":"bridge","managed":true,"status":"Created","config":{"security.acls":"%s"}}\n' "${FIXTURE_ACL:-agent-block-lan}" ;;
  "list local:") printf '%s\n' "${FIXTURE_INSTANCES:-[]}" ;;
  *) echo "Unexpected CLI invocation" >&2; exit 3 ;;
esac
STUB
chmod +x "$root/usr/local/incus/bin/incus"
lease="$root/boot/config/plugins/incus-runtime/leases/labby.json"
reject() { if "$@" > /dev/null 2>&1; then echo "Unexpectedly accepted: $*" >&2; exit 1; fi; }

# No implicit external adoption or unsupported managed installation.
reject "$script" acquire labby
[[ ! -e "$lease" ]]
reject env FIXTURE_VERSION=6.0 "$script" acquire labby --external
reject env FIXTURE_ACL=other "$script" acquire labby --external
[[ ! -e "$lease" ]]
"$script" acquire labby --external | jq -e --arg package "$classic_name.txz" --arg sha "$classic_digest" '.mode == "external" and .version=="7.0.2" and .storage_pool=="default" and .network=="agentbr0" and .classic_package==$package and .classic_sha256==$sha and .classic_build_id=="20270101.001+61"' >/dev/null
"$script" status labby | jq -e '.owner=="labby"' >/dev/null
# Repeated acquire retains the original exact classic identity even if the
# boot cache changes; it cannot silently approve a different reboot archive.
printf 'corrupt-or-different-cache' >>"$root/boot/config/plugins/incus/$classic_name.txz"
"$script" acquire labby --external | jq -e --arg sha "$classic_digest" '.classic_sha256==$sha' >/dev/null
"$script" acquire incus --external >/dev/null
"$script" restore
reject "$script" guard-incus-uninstall
reject env FIXTURE_INSTANCES='[{"project":"labby-gateway","name":"labby-gateway","status":"Stopped"}]' "$script" release labby
reject env FIXTURE_INSTANCES='[{"name":"unknown"}]' "$script" release labby
[[ -f "$lease" ]]
env FIXTURE_INSTANCES='[{"project":"other","name":"unrelated"}]' "$script" release labby
[[ ! -e "$lease" ]]
"$script" guard-incus-uninstall
# An external release never removes files or the other consumer's lease.
[[ -f "$root/boot/config/plugins/incus-runtime/leases/incus.json" ]]
[[ -x "$root/usr/local/incus/bin/incus" ]]
reject env FIXTURE_INSTANCES='[{"project":"labby-gateway","name":"labby-gateway"}]' "$script" guard-incus-uninstall
"$script" release incus
printf 'runtime lease fixture checks passed\n'

# Qualified standalone package lifecycle is tested with a fixture installer;
# there is deliberately no real qualified artifact in this repository yet.
old_client="$root/usr/local/incus/bin/incus"
cp "$old_client" "$root/stub-client"
managed_state="$root/boot/config/plugins/incus-runtime"
cp "$root/boot/config/plugins/incus/incus.cfg" "$root/stub-config"
rm -rf "$root/usr/local/incus" "$root/boot/config/plugins/incus" "$root/usr/local/emhttp/plugins/incus"
rm -f "$root/var/log/packages/$classic_name"
mkdir -p "$root/usr/local/incus-runtime/share" "$root/sbin"
package="incus-runtime-7.0.2-x86_64-1.txz"
printf 'fixture standalone archive' >"$managed_state/$package"
digest="$(sha256sum "$managed_state/$package" | cut -d ' ' -f 1)"
jq -n --arg package "$package" --arg digest "$digest" '{schema_version:1,qualification:"verified",architecture:"x86_64",package:$package,sha256:$digest,glibc_minimum_required:"2.39",primary_lock_sha256:$digest,dependency_lock_sha256:$digest}' >"$root/usr/local/incus-runtime/share/runtime-manifest.json"
cat > "$root/sbin/installpkg" <<'STUB'
#!/bin/bash
set -eu
root="$INCUS_RUNTIME_TEST_ROOT"
mkdir -p "$root/usr/local/incus/bin" "$root/etc/rc.d" "$root/usr/local/incus-runtime/lifecycle" "$root/usr/local/incus-runtime/defaults" "$root/usr/local/emhttp/plugins/incus-runtime/event"
cp "$root/stub-client" "$root/usr/local/incus/bin/incus"
mkdir -p "$root/var/log/packages"
touch "$root/var/log/packages/incus-runtime-7.0.2-x86_64-1"
cp "$root/stub-config" "$root/boot/config/plugins/incus-runtime/incus.cfg"
cat > "$root/etc/rc.d/rc.incus-runtime" <<'SERVICE'
#!/bin/bash
[[ ! -e /proc/$$/fd/9 ]] || { echo "Service inherited registry lock" >&2; exit 1; }
printf '%s\n' "$1" >> "$INCUS_RUNTIME_TEST_ROOT/service-actions"
SERVICE
chmod +x "$root/etc/rc.d/rc.incus-runtime" "$root/usr/local/incus/bin/incus"
STUB
cat > "$root/sbin/removepkg" <<'STUB'
#!/bin/bash
set -eu
[[ "$1" == incus-runtime-7.0.2-x86_64-1 ]]
root="$INCUS_RUNTIME_TEST_ROOT"
printf '%s\n' "$1" >> "$root/removed-packages"
rm -rf "$root/usr/local/incus" "$root/etc/rc.d/rc.incus-runtime" "$root/usr/local/incus-runtime/lifecycle" "$root/usr/local/incus-runtime/defaults" "$root/usr/local/emhttp/plugins/incus-runtime"
rm -f "$root/var/log/packages/incus-runtime-7.0.2-x86_64-1"
STUB
chmod +x "$root/sbin/installpkg" "$root/sbin/removepkg"

# Do not adopt preexisting runtime files. Check digest before fixture install.
mkdir -p "$root/usr/local/incus"
reject "$script" acquire labby
rmdir "$root/usr/local/incus"
printf 'changed' >>"$managed_state/$package"
reject "$script" acquire labby
printf 'fixture standalone archive' >"$managed_state/$package"
"$script" acquire labby | jq -e '.mode=="managed"' >/dev/null
"$script" acquire incus >/dev/null
# Simulate Unraid RAM reboot while preserving boot cache/config/leases. Restore
# must refuse a partial destination, then reinstall exact cached package
# without starting the daemon or changing the lease set.
rm -rf "$root/usr/local/incus" "$root/etc/rc.d/rc.incus-runtime" "$root/usr/local/incus-runtime/lifecycle" "$root/usr/local/incus-runtime/defaults" "$root/usr/local/emhttp/plugins/incus-runtime"
rm -f "$root/var/log/packages/incus-runtime-7.0.2-x86_64-1"
mkdir -p "$root/opt/incus"
reject "$script" restore
rmdir "$root/opt/incus"
starts="$(grep -c '^start$' "$root/service-actions")"
"$script" restore
[[ "$(grep -c '^start$' "$root/service-actions")" == "$starts" ]]
[[ -x "$root/usr/local/incus/bin/incus" && -f "$managed_state/leases/labby.json" && -f "$managed_state/leases/incus.json" ]]
"$script" restore
[[ "$(grep -c '^start$' "$root/service-actions")" == "$starts" ]]
reject "$script" guard-incus-uninstall
reject "$script" acquire labby --external
"$script" release labby
[[ -x "$root/usr/local/incus/bin/incus" && -f "$managed_state/leases/incus.json" ]]
[[ ! -e "$root/removed-packages" ]]
reject env FIXTURE_INSTANCES='[{"project":"other","name":"retained"}]' "$script" release incus
"$script" release incus
[[ ! -e "$managed_state/managed.json" && ! -e "$root/usr/local/incus/bin/incus" ]]
grep -Fx incus-runtime-7.0.2-x86_64-1 "$root/removed-packages" >/dev/null
printf 'managed package fixture checks passed\n'
