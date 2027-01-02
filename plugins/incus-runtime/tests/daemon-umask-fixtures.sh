#!/bin/bash
# Verify actual launch expressions, with fake executables and no daemon.
set -euo pipefail
rc="$(cd "$(dirname "$0")/.." && pwd)/source/etc/rc.d/rc.incus-runtime"
root="$(mktemp -d /tmp/incus-runtime-umask-test.XXXXXX)"
trap 'rm -rf -- "$root"' EXIT
# shellcheck disable=SC2034 # variables are consumed by the exact launch expressions below
prefix="$root/prefix"; daemon="$prefix/bin/incusd"; INCUS_DIR="$root/state"
export log="$root/log"
mkdir -p "$prefix/bin" "$INCUS_DIR"
export FIXTURE_ROOT="$root"
cat >"$daemon" <<'STUB'
#!/bin/bash
[[ ! -e /proc/self/fd/8 && ! -e /proc/self/fd/9 ]] || exit 1
umask >"$FIXTURE_ROOT/${0##*/}.umask"
STUB
chmod +x "$daemon"
cp "$daemon" "$prefix/bin/lxcfs"
umask 077
exec 8>"$root/lock8" 9>"$root/lock9"
# shellcheck disable=SC2016 # match literal shell script text
lxcfs_launch="$(grep -F 'umask 022; exec setsid "$prefix/bin/lxcfs"' "$rc")"
# shellcheck disable=SC2016 # match literal shell script text
daemon_launch="$(grep -F 'umask 022; exec setsid "$daemon"' "$rc")"
# shellcheck disable=SC2091,SC2034
eval "$lxcfs_launch"; wait "$!"
# shellcheck disable=SC2091
eval "$daemon_launch"; wait "$!"
[[ "$(cat "$root/lxcfs.umask")" == 0022 && "$(cat "$root/incusd.umask")" == 0022 ]]
[[ "$(umask)" == 0077 && -e /proc/self/fd/8 && -e /proc/self/fd/9 ]]
echo "Daemon child umask and lock inheritance fixtures passed"
