#!/bin/bash
set -euo pipefail
# Offline fixtures: refuse root and never use an actual Incus executable.
[[ $EUID != 0 ]] || { echo 'Run as a normal user'; exit 1; }
source_dir="$(cd "$(dirname "$0")/../source/usr/local/emhttp/plugins/labby" && pwd)"
tmp="$(mktemp -d /tmp/labby-contract.XXXXXX)"
trap 'rm -rf -- "$tmp"' EXIT
base="$tmp/usr/local/emhttp/plugins/labby"
state="$tmp/boot/config/plugins/labby"
mkdir -p "$base" "$state" "$tmp/usr/local/incus-runtime/bin" "$tmp/usr/local/incus/bin" "$tmp/incus-data"
cp -R "$source_dir/scripts" "$base/"
cp "$source_dir/pins.json" "$base/"
touch "$tmp/incus-data/unix.socket"
export LABBY_BACKEND_TEST_ROOT="$tmp"
export FIXTURE_ROOT="$tmp"
cat >"$tmp/usr/local/incus-runtime/bin/lease" <<'EOF'
#!/bin/bash
printf '%s\n' "$*" >> "$FIXTURE_ROOT/lease.calls"
[[ "$*" == 'status labby' ]] || exit 1
jq -n --arg r "$FIXTURE_ROOT" '{owner:"labby",mode:"external",version:"7.0.0",client:($r+"/usr/local/incus/bin/incus"),incus_dir:($r+"/incus-data"),socket:($r+"/incus-data/unix.socket"),storage_pool:"pool",network:"private"}'
EOF
cat >"$tmp/usr/local/incus/bin/incus" <<'EOF'
#!/bin/bash
printf '%s\n' "$*" >> "$FIXTURE_ROOT/incus.calls"
case "$*" in
  'project list local: --format json') cat "$FIXTURE_ROOT/project.json";;
  'list local: --project labby-gateway --format json') cat "$FIXTURE_ROOT/instance.json";;
  'stop local:labby-gateway --project labby-gateway --timeout 60') jq '.[0].status="Stopped"' "$FIXTURE_ROOT/instance.json" > "$FIXTURE_ROOT/next.json"; mv "$FIXTURE_ROOT/next.json" "$FIXTURE_ROOT/instance.json";;
  *) exit 1;;
esac
EOF
chmod +x "$tmp/usr/local/incus-runtime/bin/lease" "$tmp/usr/local/incus/bin/incus"
rc="$base/scripts/rc.labby"
printf '[]' > "$tmp/project.json"
printf '[]' > "$tmp/instance.json"
"$rc" status | jq -e '.health=="stopped" and .configured.HTTP_PORT=="8765" and .endpoint==null'
! "$rc" start
printf 'HTTP_PORT=99999\n' > "$state/labby.cfg"
! "$rc" status
printf 'SERVICE=enabled\nSERVICE=disabled\n' > "$state/labby.cfg"
! "$rc" status
printf 'SERVICE=enabled\nRUNTIME=external\nHTTP_PORT=8765\n' > "$state/labby.cfg"
printf '%064d\n' 0 > "$state/owner-id"
jq -n --arg owner "$(cat "$state/owner-id")" '[{name:"labby-gateway",config:{"user.labby.owner":$owner,"features.profiles":"true","features.images":"true"}}]' > "$tmp/project.json"
jq -n --arg owner "$(cat "$state/owner-id")" '[{name:"labby-gateway",status:"Running",type:"container",profiles:[],config:{"user.labby.owner":$owner},expanded_config:{"security.idmap.isolated":"true"},expanded_devices:{root:{type:"disk",path:"/",pool:"pool"},eth0:{type:"nic",network:"private"}, "labby-http":{type:"proxy",listen:"tcp:127.0.0.1:8765",connect:"tcp:127.0.0.1:8765"}}}]' > "$tmp/instance.json"
cp "$tmp/instance.json" "$tmp/valid.json"
jq '.[0].config["user.labby.owner"]="different"' "$tmp/valid.json" > "$tmp/instance.json"
"$rc" status | jq -e '.health=="error"'
! "$rc" stop
jq '.[0].expanded_devices.root.source="/host"' "$tmp/valid.json" > "$tmp/instance.json"
! "$rc" stop
! grep -q '^stop ' "$tmp/incus.calls"
cp "$tmp/valid.json" "$tmp/instance.json"
"$rc" stop | jq -e '.health=="stopped"'
grep -qx 'stop local:labby-gateway --project labby-gateway --timeout 60' "$tmp/incus.calls"
"$rc" uninstall
! grep -q '^release ' "$tmp/lease.calls"
! grep -q '^acquire ' "$tmp/lease.calls"
echo 'Backend lifecycle fixtures passed'
