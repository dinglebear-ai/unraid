#!/usr/bin/env bash
# Offline installer regressions for the Linux and Apple Silicon archive shapes.
set -euo pipefail
cd "$(dirname "$0")"
installer="$PWD/install.sh"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/bin" "$tmp/releases" "$tmp/input" "$tmp/installed"
cat > "$tmp/bin/uname" <<'SH'
#!/usr/bin/env bash
case "$1" in -s) printf '%s\n' "$FAKE_OS";; -m) printf '%s\n' "$FAKE_ARCH";; *) exit 2;; esac
SH
cat > "$tmp/bin/curl" <<'SH'
#!/usr/bin/env bash
set -euo pipefail
test "$1" = -fsSL
test "$3" = -o
cp "$FIXTURE_RELEASES/${2##*/}" "$4"
SH
chmod +x "$tmp/bin/uname" "$tmp/bin/curl"
export PATH="$tmp/bin:$PATH" FIXTURE_RELEASES="$tmp/releases"
export INSTALL_DIR="$tmp/installed" UNRAID_RMCP_VERSION=0.7.1 UNRAID_RMCP_RELEASE_BASE_URL=https://fixture.invalid
for platform in linux:x86_64 darwin:arm64; do
  case "$platform" in
    linux:*) asset=runraid-x86_64.tar.gz; entry=runraid-linux-x86_64 ;;
    darwin:*) asset=runraid-macos-arm64.tar.gz; entry=runraid-macos-arm64 ;;
  esac
  export FAKE_OS="${platform%:*}" FAKE_ARCH="${platform#*:}"
  printf '#!/bin/sh\nprintf "fixture-%s\\n"\n' "$FAKE_OS" > "$tmp/input/$entry"
  chmod +x "$tmp/input/$entry"
  tar -czf "$tmp/releases/$asset" -C "$tmp/input" "$entry"
  ( cd "$tmp/releases"; sha256sum "$asset" > "$asset.sha256" )
  bash "$installer"
  test "$("$INSTALL_DIR/runraid")" = "fixture-$FAKE_OS"
  printf '%064d  %s\n' 0 "$asset" > "$tmp/releases/$asset.sha256"
  if bash "$installer" >/dev/null 2>&1; then
    printf '%s accepted invalid checksum\n' "$platform" >&2
    exit 1
  fi
  test "$("$INSTALL_DIR/runraid")" = "fixture-$FAKE_OS"
done
echo "Linux and Apple Silicon install fixtures: verified archive, rejection preserves installed file"
