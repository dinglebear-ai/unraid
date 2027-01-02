#!/bin/bash
set -euo pipefail
base="$(cd "$(dirname "$0")/../source/usr/local/emhttp/plugins/labby/scripts" && pwd)"
source "$base/guest-network.sh"
tmp="$(mktemp -d)"
trap 'rm -rf -- "$tmp"' EXIT
etc="$tmp/etc"; run="$tmp/run"; state="$tmp/state"
mkdir -p "$etc/netplan" "$etc/systemd/network" "$run/systemd/network" "$state"
target="$etc/systemd/network/10-labby-eth0.network"
changes="$tmp/changes"
setup_state=unmanaged
labby_network_probe() { [[ -e "$tmp/ready" ]]; }
networkctl() {
  case "$*" in
    '--json=short status eth0') printf '{"AdministrativeState":"%s"}\n' "$setup_state";;
    'reload') echo reload >> "$changes";;
    'reconfigure eth0') echo reconfigure >> "$changes"; touch "$tmp/ready";;
    *) exit 1 ;;
  esac
}
sleep() { :; }
labby_network_prepare managed "$state" "$etc" "$run"
grep -qx 'DHCP=ipv4' "$target"
grep -qx 'IPv6AcceptRA=no' "$target"
grep -qx 'Name=eth0' "$target"
[[ "$(cat "$changes")" == $'reload\nreconfigure' ]]
# Ready existing configuration requires no mutation.
labby_network_prepare managed "$state" "$etc" "$run"
[[ "$(wc -l < "$changes" | tr -d ' ')" == 2 ]]
# Existing network config is preserved even with no connectivity.
rm "$tmp/ready"
! labby_network_prepare managed "$state" "$etc" "$run"
[[ "$(wc -l < "$changes" | tr -d ' ')" == 2 ]]
rm "$target"
touch "$etc/netplan/50-custom.yaml"
! labby_network_prepare managed "$state" "$etc" "$run"
[[ ! -e "$target" ]]
rm "$etc/netplan/50-custom.yaml"
# Fresh externally attached runtime must not be configured automatically.
! labby_network_prepare external "$state" "$etc" "$run"
[[ ! -e "$target" ]]
# Existing gateway state forbids auto-configuring network.
touch "$state/.env"
! labby_network_prepare managed "$state" "$etc" "$run"
[[ ! -e "$target" ]]
rm "$state/.env"
# A network already managed by networkd must not be overwritten.
setup_state=configured
! labby_network_prepare managed "$state" "$etc" "$run"
[[ ! -e "$target" ]]
echo "Guest DHCP readiness fixtures passed"

# Release U7 kernel lacks Landlock enforcement. Preserve isolation by requiring
# the documented bubblewrap backend, not by permitting unsandboxed stdio.
grep -qx 'Environment=LABBY_STDIO_SANDBOX_REQUIRED=1' "$base/guest-install.sh"
grep -qx 'Environment=LABBY_STDIO_SANDBOX_BACKEND=bubblewrap' "$base/guest-install.sh"
grep -q 'ffmpeg bubblewrap' "$base/guest-install.sh"
grep -q '/usr/bin/bwrap --version' "$base/guest-runtime-check.sh"
echo "Guest isolation contract passed"
