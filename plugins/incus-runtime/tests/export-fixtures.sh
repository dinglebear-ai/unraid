#!/bin/bash
# Validate effective-path checks using isolated configurations, no daemon or
# export settings altered. The fixture root simulates the physical/shfs paths.
set -euo pipefail
[[ $EUID != 0 ]] || { echo "Run as non-root"; exit 2; }
helper="$(cd "$(dirname "$0")/.." && pwd)/source/usr/local/incus-runtime/defaults/verify-private-exports"
root="$(mktemp -d /tmp/incus-runtime-export-test.XXXXXX)"
trap 'rm -rf -- "$root"' EXIT
export INCUS_RUNTIME_TEST_ROOT="$root"
private="$root/mnt/disk1/.incus-runtime"
mkdir -p "$private" "$root/etc/samba" "$root/boot/config/shares" "$root/var/local/emhttp" "$root/mnt/user"
smb="$root/etc/samba/smb-shares.conf"
nfs="$root/etc/exports"
check() { "$helper" "$private"; }
reject() { if check >/dev/null 2>&1; then echo "Unexpectedly allowed export: $(cat "$smb" "$nfs" 2>/dev/null)" >&2; exit 1; fi; }
check
printf '[media]\n path = /mnt/user/media\n[other disk]\n path = /mnt/disk2\n' >"$smb"
printf '/mnt/user/photos *(ro)\n' >"$nfs"
check
for path in / /mnt /mnt/disk1 /mnt/disk1/.incus-runtime /mnt/disk1/.incus-runtime/state /mnt/user /mnt/user/.incus-runtime /mnt/user0/.incus-runtime '/mnt/user/%S'; do
  printf '[share]\n path = "%s"   \n' "$path" >"$smb"
  reject
done
ln -s "$root/mnt/disk1" "$root/mnt/export-alias"
printf '[alias]\n path = /mnt/export-alias\n' >"$smb"; reject
: >"$smb"
for path in /mnt/disk1 /mnt/user/.incus-runtime /mnt/user0 /mnt/disk1/.incus-runtime/state; do
  printf '"%s" *(rw)\n' "$path" >"$nfs"; reject
done
printf '/mnt/user/unrelated *(ro)\n' >"$nfs"; check
touch "$root/boot/config/shares/.incus-runtime.cfg"; reject
rm "$root/boot/config/shares/.incus-runtime.cfg"
printf '[.incus-runtime]\n' >"$root/var/local/emhttp/shares.ini"; reject
rm "$root/var/local/emhttp/shares.ini"
check
echo "Private storage export fixture checks passed"
