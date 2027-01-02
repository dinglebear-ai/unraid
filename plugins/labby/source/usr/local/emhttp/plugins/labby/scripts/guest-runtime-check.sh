#!/bin/bash
# Executes only known installed version probes as the service account.
set -euo pipefail
[[ $# == 2 && "$1" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ && "$2" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || exit 2
export PATH="/usr/local/lib/labby-runtime/node-$1/bin:/usr/local/lib/labby-runtime/uv-$2:/usr/local/bin:/usr/bin:/bin"
export HOME=/home/labby
[[ "$(/usr/sbin/runuser -u labby -- env HOME="$HOME" PATH="$PATH" node --version)" == "v$1" ]]
[[ "$(/usr/sbin/runuser -u labby -- env HOME="$HOME" PATH="$PATH" uv --version)" == "uv $2"* ]]
[[ "$(/usr/sbin/runuser -u labby -- env HOME="$HOME" PATH="$PATH" uvx --version)" == "uvx $2"* || "$(/usr/sbin/runuser -u labby -- env HOME="$HOME" PATH="$PATH" uvx --version)" == "uv $2"* ]]
/usr/sbin/runuser -u labby -- env HOME="$HOME" PATH="$PATH" npx --version >/dev/null
/usr/sbin/runuser -u labby -- env HOME="$HOME" PATH="$PATH" python3 --version >/dev/null
/usr/sbin/runuser -u labby -- env HOME="$HOME" PATH="$PATH" python --version >/dev/null
/usr/sbin/runuser -u labby -- env HOME="$HOME" PATH="$PATH" python3 -c 'import venv' >/dev/null
/usr/sbin/runuser -u labby -- env HOME="$HOME" PATH="$PATH" ssh -V >/dev/null 2>&1
/usr/sbin/runuser -u labby -- env HOME="$HOME" PATH="$PATH" ffmpeg -version >/dev/null

/usr/sbin/runuser -u labby -- env HOME="$HOME" PATH="$PATH" /usr/bin/bwrap --version >/dev/null
