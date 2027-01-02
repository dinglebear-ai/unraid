#!/bin/bash
set -euo pipefail

plugin_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
env_script="$plugin_dir/source/usr/local/emhttp/plugins/unraid-mcp/scripts/unraid-mcp-env.sh"
rc_script="$plugin_dir/source/usr/local/emhttp/plugins/unraid-mcp/scripts/rc.unraid-mcp"
helper_rc="$plugin_dir/source/usr/local/emhttp/plugins/unraid-mcp/scripts/rc.unraid-mcp-helper"
update_script="$plugin_dir/source/usr/local/emhttp/plugins/unraid-mcp/scripts/unraid-mcp-update.sh"
paths_script="$plugin_dir/source/usr/local/emhttp/plugins/unraid-mcp/scripts/unraid-mcp-paths.sh"
nchan_script="$plugin_dir/source/usr/local/emhttp/plugins/unraid-mcp/nchan/unraid_mcp"
verifier="$plugin_dir/scripts/verify-package.sh"

php "$plugin_dir/tests/config-endpoint.php"

# The runtime env parser must treat shell-looking text as literal data.
env_tmp="$(mktemp -d)"
marker="${env_tmp}/executed"
{
    printf '%s\n' "PLAIN='hello world'"
    printf '%s\n' "APOSTROPHE='Jake'\\''s server'"
    printf '%s\n' "BACKSLASH='C:\server\path'"
    printf '%s\n' "SHELL_TEXT='\$(touch ${marker})'"
    printf '%s\n' "UNQUOTED=\$(touch ${marker})"
    printf '%s\n' "INVALID;KEY='ignored'"
} >"${env_tmp}/.env"
(
    unset PLAIN APOSTROPHE BACKSLASH SHELL_TEXT UNQUOTED
    unset UNRAID_MCP_ENV_FILE UNRAID_MCP_CONFIG_DIR UNRAID_MCP_APPDATA_DIR
    export UNRAID_MCP_CONFIG_DIR="${env_tmp}"
    export UNRAID_MCP_APPDATA_DIR="${env_tmp}/appdata"
    # shellcheck source=/dev/null
    source "$env_script" 2>"${env_tmp}/parser.err"
    test "$PLAIN" = "hello world"
    test "$APOSTROPHE" = "Jake's server"
    test "$BACKSLASH" = "C:\server\path"
    test "$SHELL_TEXT" = "\$(touch ${marker})"
    test "$UNQUOTED" = "\$(touch ${marker})"
)
test ! -e "$marker"
grep -Fq 'ignoring invalid env key INVALID;KEY' "${env_tmp}/parser.err"
rm -rf "$env_tmp"

unsafe_output="$(php "$plugin_dir/tests/config-endpoint.php" unsafe-noauth)"
grep -Fq 'Disabling HTTP auth on a non-loopback bind' <<<"$unsafe_output"
oauth_output="$(php "$plugin_dir/tests/config-endpoint.php" incomplete-oauth)"
grep -Fq 'UNRAID_RMCP_PUBLIC_URL must use https:' <<<"$oauth_output"
redirect_output="$(php "$plugin_dir/tests/config-endpoint.php" invalid-redirect)"
grep -Fq 'UNRAID_RMCP_AUTH_ALLOWED_REDIRECT_URIS entries must use https:' <<<"$redirect_output"
wildcard_output="$(php "$plugin_dir/tests/config-endpoint.php" invalid-host-wildcard)"
grep -Fq 'host wildcards must occupy a complete DNS label' <<<"$wildcard_output"
api_key_output="$(php "$plugin_dir/tests/config-endpoint.php" missing-api-key)"
grep -Fq 'UNRAID_API_KEY is required before the service can start' <<<"$api_key_output"
projection_output="$(php "$plugin_dir/tests/config-endpoint.php" invalid-projection)"
grep -Fq 'UNRAID_RMCP_PROJECTION must be legacy, atomic, or both' <<<"$projection_output"

switch_output="$(php "$plugin_dir/tests/config-endpoint.php" invalid-switch)"
grep -Fq 'HOST_HELPER must be true or false' <<<"$switch_output"
key_output="$(php "$plugin_dir/tests/config-endpoint.php" key-already-there)"
grep -Fq 'already in the SSH keys of root' <<<"$key_output"
# Another server's request has to arrive as the user that the helper answers.
grep -Fq -- "$(. "$plugin_dir/source/usr/local/emhttp/plugins/unraid-mcp/scripts/unraid-mcp-paths.sh" \
    && echo "--reuid=${UNRAID_MCP_SERVER_UID} --regid=${UNRAID_MCP_SERVER_GID}")" \
    "$plugin_dir/source/usr/local/emhttp/plugins/unraid-mcp/include/config.php"

# Sourcing the environment must select the exact persistent directory without
# creating /mnt/user paths merely for status/stop operations.
appdata=/mnt/user/appdata/unraid-mcp
existed=false
[ -e "$appdata" ] && existed=true
(
    unset UNRAID_HOME HOME
    # shellcheck source=/dev/null
    source "$env_script"
    test "$UNRAID_HOME" = "$appdata/state"
    unraid_mcp_is_true yes
    unraid_mcp_is_true 1
    unraid_mcp_is_false no
    unraid_mcp_is_false 0
)
if [ "$existed" = false ]; then
    test ! -e "$appdata" || { echo "env script created appdata while the array was unavailable" >&2; exit 1; }
fi

# An override loaded from .env must update UNRAID_HOME after parsing, not leave
# the runtime using the pre-parse default while rc and the updater use another
# directory.
override_tmp="$(mktemp -d)"
printf "UNRAID_MCP_APPDATA_DIR='%s'\n" "${override_tmp}/custom" >"${override_tmp}/.env"
(
    unset UNRAID_HOME UNRAID_MCP_APPDATA_DIR UNRAID_MCP_ENV_FILE
    export UNRAID_MCP_CONFIG_DIR="${override_tmp}"
    # shellcheck source=/dev/null
    source "$env_script"
    test "$UNRAID_HOME" = "${override_tmp}/custom/state"
    test "$UNRAID_MCP_APPDATA_DIR" = "${override_tmp}/custom"
)
rm -rf "$override_tmp"

# Exercise the shared preparation boundary used by both rc.unraid-mcp and the
# updater. A configured named-pool target succeeds and creates the requested
# directories; unsafe targets fail before writing anything.
# shellcheck source=/dev/null
source "$paths_script"
test_persistent_path_preparation() {
    local fixture share appdata overlay mounts pools target
    fixture="$(mktemp -d)"
    mounts="${fixture}/mounts"
    pools="${fixture}/pools"
    mkdir -p "${fixture}/user" "${fixture}/cache/appdata" "${pools}"
    {
        printf 'shfs %s/user fuse.shfs rw 0 0\n' "${fixture}"
        printf '/dev/cache %s/cache btrfs rw 0 0\n' "${fixture}"
    } >"${mounts}"
    : >"${pools}/cache.cfg"
    share="${fixture}/user/appdata"
    appdata="${share}/unraid-mcp"
    overlay="${appdata}/bin"

    ln -s ../cache/appdata "${share}"
    unraid_mcp_prepare_persistent_paths \
        "${appdata}" "${overlay}" "${fixture}" "${pools}" "${mounts}"
    test -d "${appdata}"
    test -d "${overlay}"

    # Pool configuration alone is insufficient: an unavailable pool can leave
    # a stale directory in the RAM rootfs that must never receive appdata.
    rm -rf "${share}" "${fixture}/cache/appdata/unraid-mcp"
    ln -s ../cache/appdata "${share}"
    printf 'shfs %s/user fuse.shfs rw 0 0\n' "${fixture}" >"${mounts}"
    if unraid_mcp_prepare_persistent_paths \
        "${appdata}" "${overlay}" "${fixture}" "${pools}" "${mounts}" 2>/dev/null; then
        echo "configured but unmounted pool was accepted" >&2
        return 1
    fi
    test ! -e "${appdata}"
    printf '/dev/cache %s/cache btrfs rw 0 0\n' "${fixture}" >>"${mounts}"

    for target in \
        ../cache/nested/appdata \
        ../disk1/appdata \
        ../remotes/appdata \
        ../arbitrary/appdata \
        /etc \
        ../missing/appdata; do
        rm -rf "${share}" "${fixture}/cache/appdata/unraid-mcp"
        mkdir -p "${fixture}/cache/nested/appdata" \
            "${fixture}/disk1/appdata" "${fixture}/remotes/appdata" \
            "${fixture}/arbitrary/appdata"
        ln -s "${target}" "${share}"
        if unraid_mcp_prepare_persistent_paths \
            "${appdata}" "${overlay}" "${fixture}" "${pools}" "${mounts}" 2>/dev/null; then
            echo "unsafe appdata target was accepted: ${target}" >&2
            return 1
        fi
        test ! -e "${appdata}"
    done
    rm -rf "${fixture}"
}
test_persistent_path_preparation

# The server's own user gets a folder of its own, and root's side stays root's.
test_state_folder() {
    local appdata me group outside
    appdata="$(mktemp -d)"
    outside="$(mktemp -d)"
    me="$(id -u)"
    group="$(id -g)"
    printf db >"${appdata}/auth.db"
    printf key >"${appdata}/auth-jwt.pem"
    ln -s "${outside}" "${appdata}/.env"
    mkdir -m 700 "${appdata}/bin"
    unraid_mcp_prepare_state "${appdata}" "${me}" "${group}"
    # Copied, so an older release still finds them, and never through a link.
    test "$(cat "${appdata}/state/auth.db")" = db
    test "$(cat "${appdata}/auth.db")" = db
    test ! -e "${appdata}/state/.env"
    test "$(stat -c %a "${appdata}/state")" = 700
    # A binary self-updated under an older release stays usable.
    test "$(stat -c %a "${appdata}/bin")" = 711
    # A later start keeps what the server has written since.
    printf newer >"${appdata}/state/auth.db"
    unraid_mcp_prepare_state "${appdata}" "${me}" "${group}"
    test "$(cat "${appdata}/state/auth.db")" = newer

    if [ "${me}" = 0 ]; then
        # The server could plant names for files that aren't its own. None of
        # them may be handed to it.
        printf secret >"${outside}/file"
        ln "${outside}/file" "${appdata}/state/second-name" 2>/dev/null || cp "${outside}/file" "${outside}/other"
        ln -s "${outside}/file" "${appdata}/state/link"
        unraid_mcp_prepare_state "${appdata}" 40010 40010
        test "$(stat -c %u "${appdata}/state/auth.db")" = 40010
        test "$(stat -c %u "${outside}/file")" = 0
        test "$(stat -c %u "${outside}")" = 0
    fi

    rm -rf "${appdata}/state"
    ln -s "${outside}" "${appdata}/state"
    if unraid_mcp_prepare_state "${appdata}" "${me}" "${group}" 2>/dev/null; then
        echo "a linked state folder was accepted" >&2
        return 1
    fi
    rm -rf "${appdata}" "${outside}"
}
test_state_folder

# A self-updated binary is used only while it is newer than the plugin's own, and
# neither root nor a stale copy may get in the way of a plugin update.
test_active_binary() (
    unraid_mcp_overlay_valid() { [ -e "$1" ]; }
    unraid_mcp_version() { cat "$1"; }
    fixture="$(mktemp -d)"
    bundled="${fixture}/bundled" overlay="${fixture}/overlay"
    active() { echo "$2" >"${overlay}"; echo "$1" >"${bundled}"; unraid_mcp_active_binary "${bundled}" "${overlay}"; }
    test "$(active 0.9.0 0.10.0)" = "${overlay}"
    test "$(active 0.10.0 0.9.0)" = "${bundled}"
    test "$(active 0.9.0 0.9.0)" = "${bundled}"
    test "$(active 0.9.0 unknown)" = "${bundled}"
    rm "${overlay}"
    test "$(unraid_mcp_active_binary "${bundled}" "${overlay}")" = "${bundled}"
    rm -rf "${fixture}"
)
test_active_binary
# Root may start a binary only through the two functions that give up its rights.
if grep -nE '"?\$\{?\(?(bin|candidate|active_binary|OVERLAY_BIN)[)}]?"?\)?"? --version' "$rc_script" "$update_script"; then
    echo "a script runs a binary from appdata as root" >&2
    exit 1
fi
grep -Fq 'choose_server_user "${bin}" || return 1' "$rc_script"
if [ "$(id -u)" = 0 ] && command -v setpriv >/dev/null; then
    test "$(unraid_mcp_as_server id -u)" = 40010
fi

# The helper is off without its switch, and only the exact word turns it on.
test_helper_switch() {
    local fixture
    fixture="$(mktemp -d)"
    eval "$(sed -n '/^switched_on() {/,/^}/p' "$helper_rc")"
    # Read by the function above.
    # shellcheck disable=SC2034
    local SWITCHES_FILE="${fixture}/host-helper.cfg"
    if switched_on HELPER; then
        echo "the helper was on with no switches file" >&2
        return 1
    fi
    printf 'HELPER="enabled"\r\nDISK_USAGE="disabled"\r\n' >"${SWITCHES_FILE}"
    switched_on HELPER
    local off
    for off in 'HELPER="disabled"' 'HELPER="true"' '#HELPER="enabled"' 'DISK_USAGE="enabled"' \
        $'HELPER="enabled"\nHELPER="disabled"' 'HELPER="$(echo enabled)"'; do
        printf '%s\n' "${off}" >"${SWITCHES_FILE}"
        if switched_on HELPER; then
            echo "the helper was switched on by: ${off}" >&2
            return 1
        fi
    done
    rm -rf "${fixture}"
}

# Each right comes with the switch of the feature that needs it, and goes with it.
test_helper_rights() {
    local fixture
    fixture="$(mktemp -d)"
    eval "$(sed -n '/^switched_on() {/,/^}/p;/^rights() {/,/^}/p' "$helper_rc")"
    local SWITCHES_FILE="${fixture}/host-helper.cfg"
    printf 'HELPER="enabled"\nDISK_USAGE="enabled"\nSMART="disabled"\n' >"${SWITCHES_FILE}"
    test "$(rights)" = "+dac_read_search"
    printf 'SNAPSHOTS="enabled"\n' >>"${SWITCHES_FILE}"
    test "$(rights)" = "+dac_read_search,+sys_admin,+fowner"
    rm -rf "$fixture"
}
test_helper_switch
test_helper_rights

# Root must run the packaged binary only, with nothing taken from the MCP
# server's settings.
if grep -Eq 'unraid-mcp-env\.sh|OVERLAY|appdata/' "$helper_rc"; then
    echo "the helper's script reaches for the MCP server's settings or binary" >&2
    exit 1
fi
grep -Fq -- '--bounding-set="-all,$(rights)"' "$helper_rc"
grep -Fq 'env -i' "$helper_rc"
grep -Fq 'host-helper.cfg' "$verifier"
grep -Fq 'rc.unraid-mcp-helper' "$verifier"
if grep -q 'host-helper.cfg' "$rc_script" "$env_script" "$update_script"; then
    echo "the MCP server's scripts touch the helper's switches" >&2
    exit 1
fi

# Both runtime entry points must use the shared boundary and the same override.
grep -Fq 'APPDATA_DIR="${UNRAID_MCP_APPDATA_DIR}"' "$rc_script"
grep -Fq 'APPDATA_DIR="${UNRAID_MCP_APPDATA_DIR}"' "$update_script"
grep -Fq 'unraid_mcp_prepare_persistent_paths' "$rc_script"
grep -Fq 'unraid_mcp_prepare_persistent_paths' "$update_script"

# CI runners have no Unraid FUSE mount. In that state update/reset must fail
# closed rather than constructing a convincing /mnt/user tree in RAM.
if ! grep -qsE '[[:space:]]/mnt/user[[:space:]]' /proc/mounts; then
    if "$update_script" reset >/tmp/unraid-mcp-reset.out 2>/tmp/unraid-mcp-reset.err; then
        echo "reset unexpectedly succeeded without /mnt/user mounted" >&2
        exit 1
    fi
    grep -Fq '/mnt/user is not mounted' /tmp/unraid-mcp-reset.err
    rm -f /tmp/unraid-mcp-reset.out /tmp/unraid-mcp-reset.err
fi

# The Python server overloaded UNRAID_VERIFY_SSL as boolean OR CA bundle path.
# A readable path must migrate onto runraid's UNRAID_API_CA_BUNDLE; a boolean must
# not, and an unreadable path must not invent a bundle.
ca_tmp="$(mktemp -d)"
mkdir -p "${ca_tmp}/appdata"
printf '%s\n' '-----BEGIN CERTIFICATE-----' > "${ca_tmp}/ca.pem"
run_env_case() {
    # $1 = UNRAID_VERIFY_SSL value; echoes the resulting UNRAID_API_CA_BUNDLE
    printf "UNRAID_VERIFY_SSL='%s'\n" "$1" >"${ca_tmp}/.env"
    (
        unset UNRAID_API_CA_BUNDLE UNRAID_VERIFY_SSL UNRAID_MCP_ENV_FILE
        unset UNRAID_MCP_CONFIG_DIR UNRAID_MCP_APPDATA_DIR
        export UNRAID_MCP_CONFIG_DIR="${ca_tmp}"
        export UNRAID_MCP_APPDATA_DIR="${ca_tmp}/appdata"
        # shellcheck source=/dev/null
        source "$env_script" >/dev/null 2>&1
        printf '%s' "${UNRAID_API_CA_BUNDLE:-}"
    )
}
test "$(run_env_case "${ca_tmp}/ca.pem")" = "${ca_tmp}/ca.pem"
test -z "$(run_env_case true)"
test -z "$(run_env_case false)"
test -z "$(run_env_case /nonexistent/ca.pem)"
rm -rf "$ca_tmp"

# The server's own user can't read the flash drive, so it gets a copy of every CA
# bundle: the default server's and each named server's.
(
    eval "$(sed -n '/^publish_ca_bundles() {/,/^}/p' "$rc_script")"
    log() { echo "$*"; }
    bundles="$(mktemp -d)"
    trap 'rm -rf "$bundles"' EXIT
    UNRAID_MCP_RUNTIME_DIR="$bundles/run"
    mkdir "$UNRAID_MCP_RUNTIME_DIR"
    echo default >"$bundles/default.pem"
    echo attic >"$bundles/attic.pem"
    touch "$UNRAID_MCP_RUNTIME_DIR/ca-bundle-old.pem"
    export UNRAID_API_CA_BUNDLE="$bundles/default.pem"
    export UNRAID_SERVER_ATTIC_API_CA_BUNDLE="$bundles/attic.pem"
    export UNRAID_SERVER_SHED_API_CA_BUNDLE=""
    publish_ca_bundles
    test "$(dirname "$UNRAID_API_CA_BUNDLE")" = "$UNRAID_MCP_RUNTIME_DIR"
    test "$(dirname "$UNRAID_SERVER_ATTIC_API_CA_BUNDLE")" = "$UNRAID_MCP_RUNTIME_DIR"
    test "$(cat "$UNRAID_API_CA_BUNDLE")" = default
    test "$(cat "$UNRAID_SERVER_ATTIC_API_CA_BUNDLE")" = attic
    test "$(stat -c %a "$UNRAID_SERVER_ATTIC_API_CA_BUNDLE")" = 640
    test "$(find "$UNRAID_MCP_RUNTIME_DIR" -type f | wc -l)" = 2
    export UNRAID_API_CA_BUNDLE=""
    export UNRAID_SERVER_ATTIC_API_CA_BUNDLE="$bundles/missing.pem"
    said="$(publish_ca_bundles 2>/dev/null)"
    grep -Fq 'WARNING: UNRAID_SERVER_ATTIC_API_CA_BUNDLE is not readable' <<<"$said"
    export UNRAID_API_CA_BUNDLE="$bundles/missing.pem"
    if said="$(publish_ca_bundles 2>/dev/null)"; then exit 1; fi
    grep -Fq 'FATAL: UNRAID_API_CA_BUNDLE is not readable' <<<"$said"
)
grep -Fq 'publish_ca_bundles || return 1' "$rc_script"

# An unmappable legacy value must be reported, not silently dropped.
grep -Fq 'warn_legacy_ca_bundle' "$rc_script"
grep -Fq 'UNRAID_API_CA_BUNDLE' "$plugin_dir/source/usr/local/emhttp/plugins/unraid-mcp/include/config.php"
grep -Fq 'UNRAID_API_CA_BUNDLE' "$plugin_dir/web/src/fields.ts"
grep -Fq 'UNRAID_RMCP_AUTH_ALLOWED_REDIRECT_URIS' "$plugin_dir/web/src/fields.ts"

# The co-uploaded .sha256 only proves transit integrity; provenance must be
# checked against GitHub's attestation store before a binary is installed.
grep -Fq 'verify_attestation' "$update_script"
grep -Fq 'attestations/sha256:' "$update_script"
grep -Fq 'verify_attestation "${actual}" || exit 1' "$update_script"

grep -Fq "curl -fsS --noproxy '*' --max-time 2" "$rc_script"
grep -Fq 'TAILSCALE_PORT_FILE=' "$rc_script"
grep -Fq 'validate_required_config || return 1' "$rc_script"

# Startup liveness must not mistake a child that has not exec'd runraid yet for
# an exited server (#498), but must still notice a child that really exited.
(
    eval "$(sed -n '/^startup_alive() {/,/^}/p' "$rc_script")"
    eval "$(sed -n '/^pid_matches() {/,/^}/p' "$rc_script")"
    sleep 30 &
    not_yet_execd=$!
    startup_alive "$not_yet_execd"
    ! pid_matches "$not_yet_execd"
    kill "$not_yet_execd"
    true &
    exited=$!
    for _ in $(seq 1 50); do
        startup_alive "$exited" || break
        sleep 0.1
    done
    ! startup_alive "$exited"
    wait "$exited" 2>/dev/null || true
    ! startup_alive "$exited"
    ! startup_alive ""
)
grep -Fq 'if ! startup_alive "${pid}"; then' "$rc_script"
grep -Fq 'process_is_runraid_server' "$plugin_dir/source/usr/local/emhttp/plugins/unraid-mcp/include/config.php"
grep -Fq 'runraid +serve' "$nchan_script"
grep -Fq 'unraid-mcp-widget.js' "$verifier"
grep -Fq 'nchan/unraid_mcp' "$verifier"
grep -Fq 'stage-update) do_update' "$update_script"
grep -Fq 'update) do_update "${2:-}"; do_commit' "$update_script"
grep -Fq 'rollback) do_rollback' "$update_script"
grep -Fq "command_result(\$updateCommand . ' rollback')" "$plugin_dir/source/usr/local/emhttp/plugins/unraid-mcp/include/config.php"
grep -Fq 'objdump -T' "$verifier"
grep -Fq 'JSON_HEX_TAG' "$plugin_dir/source/usr/local/emhttp/plugins/unraid-mcp/UnraidMCP.page"
grep -Fq 'REVEALABLE_SECRET_KEYS' "$plugin_dir/source/usr/local/emhttp/plugins/unraid-mcp/include/config.php"

echo 'Unraid MCP runtime contract tests passed'
