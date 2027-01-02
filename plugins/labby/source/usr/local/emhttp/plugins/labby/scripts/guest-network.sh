#!/bin/bash
# Guest-only helper for the pinned cloud image. Never modify the host bridge,
# DNS configuration or the operator's existing guest network policy.
labby_network_probe() {
  ip -4 -o addr show dev eth0 scope global | grep -q ' inet ' &&
    ip -4 route show default dev eth0 | grep -q '^default ' &&
    timeout 3 getent ahostsv4 archive.ubuntu.com >/dev/null &&
    timeout 3 getent ahostsv4 security.ubuntu.com >/dev/null
}

labby_network_prepare() {
  local mode="$1" state="$2" etc="$3" run="$4" i
  local target="$etc/systemd/network/10-labby-eth0.network"
  if labby_network_probe; then return 0; fi
  # Fresh managed guests only: cloud-init does not generate an eth0 network
  # file inside this pinned container image. Do not alter any authored
  # configuration, external runtime network, or established guest.
  if [[ "$mode" == managed && ! -e "$state/.env" && ! -L "$state/.env" &&
        ( ! -d "$state" || -z "$(find "$state" -mindepth 1 -print -quit)" ) &&
        ! -e "$target" && ! -L "$target" ]] &&
     [[ -z "$(find "$etc/netplan" "$etc/systemd/network" "$run/systemd/network" \
       -maxdepth 1 \( -name '*.yaml' -o -name '*.yml' -o -name '*.network' -o -name '*.network.d' \) -print -quit 2>/dev/null || true)" ]] &&
     networkctl --json=short status eth0 | python3 -c '
import json, sys
data=json.load(sys.stdin)
raise SystemExit(not (data.get("AdministrativeState") == "unmanaged" and not data.get("NetworkFile")))
'; then
    mkdir -p "$etc/systemd/network"
    # Exclusive creation: if another config appears, fail instead of replacing it.
    ( set -o noclobber; printf '%s\n' '[Match]' 'Name=eth0' '' '[Network]' 'DHCP=ipv4' 'IPv6AcceptRA=no' > "$target" ) || return 1
    chmod 0644 "$target" || return 1
    networkctl reload && networkctl reconfigure eth0 || return 1
  fi
  # Existing network config is respected; wait a bounded interval for DHCP
  # and DNS, then fail visibly rather than pretend apt can reach a mirror.
  for ((i=0;i<30;i++)); do
    if labby_network_probe; then return 0; fi
    sleep 1
  done
  echo 'Guest eth0 IPv4 address, default route or DHCP DNS is not ready' >&2
  return 1
}
