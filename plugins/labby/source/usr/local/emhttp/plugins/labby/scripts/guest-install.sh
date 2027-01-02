#!/bin/bash
# Runs only inside the explicitly owned Ubuntu guest, not on the Unraid host.
set -euo pipefail
umask 077
[[ $# -eq 7 && "$1" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ && "$2" =~ ^[1-9][0-9]{0,4}$ && "$2" -le 65535 &&
   "$3" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ && "$4" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ &&
   "$5" =~ ^[a-f0-9]{64}$ && "$6" =~ ^[a-f0-9]{64}$ && ( "$7" == managed || "$7" == external ) ]] || exit 2
version="$1" port="$2" node_version="$3" uv_version="$4" node_sha="$5" uv_sha="$6" mode="$7"
[[ "$(uname -m)" == x86_64 ]] || exit 1
# Validate OS from its stock os-release file without sourcing it.
grep -qx 'ID=ubuntu' /etc/os-release
grep -Eq '^VERSION_ID="?26\.04"?$' /etc/os-release
if ! id labby >/dev/null 2>&1; then
  useradd --system --user-group --create-home --home-dir /home/labby --shell /usr/sbin/nologin labby
fi
[[ "$(id -u labby)" -ne 0 && "$(id -gn labby)" == labby ]]
[[ "$(getent passwd labby | cut -d: -f6)" == /home/labby && ! -L /home/labby ]]
install -d -o labby -g labby -m 0700 /home/labby
# Ubuntu image's preinstalled signed package sources provide the OS runtime
# floor. No externally supplied installation script or extra repository.
# The exact Ubuntu rootfs lacks guest eth0 configuration when cloud-init
# disables itself in an Incus container.
source /run/labby-install/network.sh
labby_network_prepare "$mode" /home/labby/.labby /etc /run
export DEBIAN_FRONTEND=noninteractive
apt-get -o Acquire::Retries=2 -o Acquire::http::Timeout=30 -o Acquire::https::Timeout=30 -o APT::Update::Error-Mode=any update
apt-get -o Acquire::Retries=2 -o Acquire::http::Timeout=30 -o Acquire::https::Timeout=30 install -o DPkg::Lock::Timeout=120 --no-install-recommends -y \
    python3 python3-venv python-is-python3 ca-certificates openssh-client ffmpeg bubblewrap
# Install only the two pinned upstream runtime archives into guest-local
# versioned directories. Validate the bytes again in the guest.
printf '%s  %s\n' "$node_sha" /run/labby-install/node.tar.xz | sha256sum -c -
printf '%s  %s\n' "$uv_sha" /run/labby-install/uv.tar.gz | sha256sum -c -
install -d -o root -g root -m 0755 /usr/local/lib/labby-runtime
node_dir="/usr/local/lib/labby-runtime/node-$node_version"
uv_dir="/usr/local/lib/labby-runtime/uv-$uv_version"
node_stage="$(mktemp -d /usr/local/lib/labby-runtime/.node.XXXXXX)"
uv_stage="$(mktemp -d /usr/local/lib/labby-runtime/.uv.XXXXXX)"
trap 'rm -rf -- "$node_stage" "$uv_stage"' EXIT
tar -xJf /run/labby-install/node.tar.xz --strip-components=1 --no-same-owner --no-same-permissions -C "$node_stage"
tar -xOzf /run/labby-install/uv.tar.gz uv-x86_64-unknown-linux-gnu/uv > "$uv_stage/uv"
tar -xOzf /run/labby-install/uv.tar.gz uv-x86_64-unknown-linux-gnu/uvx > "$uv_stage/uvx"
chmod -R a+rX "$node_stage"
chmod 0755 "$uv_stage/uv" "$uv_stage/uvx" "$node_stage" "$uv_stage"
[[ "$("$node_stage/bin/node" --version)" == "v$node_version" ]]
[[ "$("$uv_stage/uv" --version)" == "uv $uv_version"* ]]
if [[ ! -e "$node_dir" ]]; then mv -T "$node_stage" "$node_dir"; fi
if [[ ! -e "$uv_dir" ]]; then mv -T "$uv_stage" "$uv_dir"; fi
install -o root -g root -m 0755 /run/labby-install/runtime-check.sh /usr/local/bin/labby-runtime-check
/usr/local/bin/labby-runtime-check "$node_version" "$uv_version"
install -d -o labby -g labby -m 0700 /home/labby/.labby /home/labby/.cache /home/labby/.config /home/labby/.local /home/labby/.local/share
# Current package is pinned; no auto-update or unverified remote install.
[[ -f /run/labby-install/labby && ! -L /run/labby-install/labby ]]
[[ "$(/run/labby-install/labby --version)" == "labby $version" ]]
if systemctl is-active --quiet labby-gateway.service; then
  systemctl stop labby-gateway.service
fi
install -o root -g root -m 0755 /run/labby-install/labby /usr/local/bin/labby.new
mv -fT /usr/local/bin/labby.new /usr/local/bin/labby
# Fresh bearer onboarding. v2.11.0's own native/Incus setup invokes the
# exact internal static-owner hook after saving token-only configuration.
# Never run it for an established guest or switch an existing OAuth setup.
state=/home/labby/.labby
pending=/var/lib/labby-bootstrap-pending
if [[ ! -e "$pending" && ! -L "$pending" && -z "$(find "$state" -mindepth 1 -print -quit)" ]]; then
    [[ "$version" == 2.11.0 ]] || { echo "Review the pinned release's onboarding contract" >&2; exit 1; }
    install -o root -g root -m 0600 /dev/null "$pending"
fi
if [[ -e "$pending" ]]; then
    [[ -f "$pending" && ! -L "$pending" && "$(stat -c %u "$pending")" == 0 && "$version" == 2.11.0 ]] || exit 1
    runtime_path="$node_dir/bin:$uv_dir:/usr/local/bin:/usr/bin:/bin"
    as_labby() (
        cd /home/labby
        /usr/sbin/runuser -u labby -- env -i HOME=/home/labby LABBY_HOME="$state" \
            XDG_CACHE_HOME=/home/labby/.cache XDG_CONFIG_HOME=/home/labby/.config \
            XDG_DATA_HOME=/home/labby/.local/share PATH="$runtime_path" /usr/local/bin/labby "$@"
    )
    if [[ ! -e "$state/.env" && ! -L "$state/.env" ]]; then
        as_labby setup --role server --config-only --host 127.0.0.1 --port "$port" \
            --auth bearer --no-input --json >/dev/null
    fi
    [[ -f "$state/.env" && ! -L "$state/.env" ]] || exit 1
    # The pinned CLI verifies bearer mode and existing access-store status;
    # it refuses blocked stores and is idempotent for a completed owner.
    as_labby setup --bootstrap-static-owner >/dev/null
    rm -- "$pending"
elif [[ ! -f "$state/.env" || -L "$state/.env" ]]; then
    echo "Existing gateway state requires reviewed authentication recovery" >&2
    exit 1
fi
install -d -o labby -g labby -m 0700 /home/labby/.labby/logs
cat >/etc/systemd/system/labby-gateway.service <<UNIT
[Unit]
Description=Labby Gateway
After=network-online.target
Wants=network-online.target
StartLimitIntervalSec=60
StartLimitBurst=5

[Service]
User=labby
Group=labby
WorkingDirectory=/home/labby
Environment=HOME=/home/labby
Environment=LABBY_STDIO_SANDBOX_REQUIRED=1
Environment=LABBY_STDIO_SANDBOX_BACKEND=bubblewrap
Environment=LABBY_HOME=/home/labby/.labby
Environment=LABBY_LOG_DIR=/home/labby/.labby/logs
Environment=XDG_CACHE_HOME=/home/labby/.cache
Environment=XDG_CONFIG_HOME=/home/labby/.config
Environment=XDG_DATA_HOME=/home/labby/.local/share
Environment=PATH=/usr/local/lib/labby-runtime/node-$node_version/bin:/usr/local/lib/labby-runtime/uv-$uv_version:/usr/local/bin:/usr/bin:/bin
ExecStart=/usr/local/bin/labby serve --host 127.0.0.1 --port $port
Restart=on-failure
RestartSec=3
NoNewPrivileges=true
PrivateTmp=true
UMask=0077

[Install]
WantedBy=multi-user.target
UNIT
chmod 0644 /etc/systemd/system/labby-gateway.service
systemctl daemon-reload
systemctl enable --now labby-gateway.service
systemctl is-active --quiet labby-gateway.service
