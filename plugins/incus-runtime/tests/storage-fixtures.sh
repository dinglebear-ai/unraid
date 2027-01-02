#!/bin/bash
# Test provider-owned storage only. No mounts or host permissions changed.
set -euo pipefail
[[ $EUID != 0 ]] || { echo "Run fixtures as non-root"; exit 2; }
helper="$(cd "$(dirname "$0")/.." && pwd)/source/usr/local/incus-runtime/defaults/prepare-storage"
root="$(mktemp -d /tmp/incus-runtime-storage-test.XXXXXX)"
trap 'rm -rf -- "$root"' EXIT
export INCUS_RUNTIME_TEST_ROOT="$root"
disk="$root/mnt/disk1"
private="$disk/.incus-runtime"
mkdir -p "$disk" "$root/mnt/user/appdata"
chmod 0700 "$root/mnt/user/appdata"
chmod 0700 "$disk"
reject() { if "$@" >/dev/null 2>&1; then echo "Unexpectedly accepted: $*" >&2; exit 1; fi; }
prepare() { "$helper" "$private/state" incus-runtime "$private/workspaces"; }
reject "$helper" "$root/mnt/user/appdata/incus-runtime" incus-runtime "$root/mnt/user/appdata/workspaces"
reject "$helper" "$root/mnt/user/.incus-runtime/state" incus-runtime "$root/mnt/user/.incus-runtime/workspaces"
reject prepare
[[ "$(stat -c %a "$disk")" == 700 && "$(stat -c %a "$root/mnt/user/appdata")" == 700 ]]
chmod 0777 "$disk"
mkdir -m 0700 "$private"
reject prepare
[[ "$(stat -c %a "$private")" == 700 ]]
rmdir "$private"
ln -s "$root/mnt/user/appdata" "$private"
reject prepare
[[ "$(stat -c %a "$root/mnt/user/appdata")" == 700 ]]
rm "$private"
mkdir -m 0700 "$disk/unrelated"
prepare
[[ "$(stat -c %a "$private")" == 711 ]]
[[ "$(stat -c %a "$private/state")" == 711 ]]
[[ "$(stat -c %a "$private/incus-storage-incus-runtime")" == 711 ]]
[[ "$(stat -c %a "$private/workspaces")" == 700 ]]
[[ "$(stat -c %a "$private/.provider-owner")" == 600 ]]
[[ "$(stat -c %a "$disk")" == 777 && "$(stat -c %a "$disk/unrelated")" == 700 ]]
[[ "$(stat -c %a "$root/mnt/user/appdata")" == 700 ]]
prepare
chmod 0700 "$private/state"
reject prepare
[[ "$(stat -c %a "$private/state")" == 700 ]]
chmod 0711 "$private/state"
rmdir "$private/incus-storage-incus-runtime"
reject prepare
[[ ! -e "$private/incus-storage-incus-runtime" ]]
echo "Provider-owned physical storage fixture checks passed"
