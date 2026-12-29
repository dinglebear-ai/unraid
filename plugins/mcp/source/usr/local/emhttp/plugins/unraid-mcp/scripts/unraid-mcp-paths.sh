#!/bin/bash
# Shared persistent-path validation for the runraid service and updater.

unraid_mcp_array_mounted() {
    local mount_root="${1:-/mnt}" mounts_file="${2:-/proc/mounts}"
    grep -qsE "[[:space:]]${mount_root}/user[[:space:]]" "${mounts_file}"
}

unraid_mcp_appdata_share_safe() {
    local path="$1" mount_root="${2:-/mnt}" pools_dir="${3:-/boot/config/pools}"
    local mounts_file="${4:-/proc/mounts}" resolved relative pool
    [ -L "${path}" ] || return 0
    resolved="$(readlink -f -- "${path}" 2>/dev/null)" || return 1
    [ -d "${resolved}" ] || return 1

    # An Unraid exclusive share resolves directly into a configured named pool.
    case "${resolved}" in
        "${mount_root}"/*/appdata) ;;
        *) return 1 ;;
    esac
    relative="${resolved#"${mount_root}"/}"
    pool="${relative%%/*}"
    [ -n "${pool}" ] && [ "${relative}" = "${pool}/appdata" ] \
        && [ -f "${pools_dir}/${pool}.cfg" ] \
        && [ ! -L "${pools_dir}/${pool}.cfg" ] \
        && grep -qsE "[[:space:]]${mount_root}/${pool}[[:space:]]" "${mounts_file}"
}

unraid_mcp_prepare_persistent_paths() {
    local appdata_dir="$1" leaf_dir="${2:-}" mount_root="${3:-/mnt}"
    local pools_dir="${4:-/boot/config/pools}" mounts_file="${5:-/proc/mounts}"
    local share="${mount_root}/user/appdata" path

    if ! unraid_mcp_array_mounted "${mount_root}" "${mounts_file}"; then
        echo "${mount_root}/user is not mounted; refusing to create appdata in the RAM rootfs" >&2
        return 1
    fi
    if ! unraid_mcp_appdata_share_safe \
        "${share}" "${mount_root}" "${pools_dir}" "${mounts_file}"; then
        echo "refusing unsafe symlinked appdata share ${share}" >&2
        return 1
    fi
    for path in "${appdata_dir}" ${leaf_dir:+"${leaf_dir}"}; do
        if [ -L "${path}" ]; then
            echo "refusing symlinked persistent path ${path}" >&2
            return 1
        fi
    done

    mkdir -p "${leaf_dir:-${appdata_dir}}"
    for path in "${appdata_dir}" ${leaf_dir:+"${leaf_dir}"}; do
        if [ ! -d "${path}" ] || [ -L "${path}" ]; then
            echo "persistent path is not a real directory: ${path}" >&2
            return 1
        fi
        chown 0:0 "${path}" 2>/dev/null || true
        # Others may pass through but not list: the server's own user has to reach
        # the state folder, and the binary when it has been self-updated.
        chmod 711 "${path}" 2>/dev/null || true
    done
}

# ── the server's own user ─────────────────────────────────────────────────────
#
# The server faces the network, so it runs as a user that owns nothing on the
# box. It is a bare number with no account: nothing can log in as it, and the
# Users page doesn't list it.
# shellcheck disable=SC2034 # read by the scripts that source this file
UNRAID_MCP_SERVER_UID=40010
UNRAID_MCP_SERVER_GID=40010
# The helper has this path built in, so it isn't a setting.
UNRAID_MCP_RUNTIME_DIR="/var/run/unraid-mcp"

# The folder the server may write to. Its parent stays root's, because the binary
# that root starts lives beside it, in bin.
unraid_mcp_prepare_state() {
    local appdata_dir="$1" uid="${2:-${UNRAID_MCP_SERVER_UID}}" gid="${3:-${UNRAID_MCP_SERVER_GID}}"
    local state="${appdata_dir}/state" fresh="${appdata_dir}/state.new" name
    if [ -L "${state}" ] || { [ -e "${state}" ] && [ ! -d "${state}" ]; }; then
        echo "refusing unsafe state folder ${state}" >&2
        return 1
    fi
    if [ ! -d "${state}" ]; then
        # Earlier releases ran as root and kept these in the parent. They are
        # copied, not moved, so going back to such a release still works.
        rm -rf "${fresh}"
        mkdir -m 700 "${fresh}" || return 1
        for name in auth.db auth.db-wal auth.db-shm auth-jwt.pem .env; do
            [ -f "${appdata_dir}/${name}" ] && [ ! -L "${appdata_dir}/${name}" ] || continue
            chmod 600 "${appdata_dir}/${name}"
            cp -p "${appdata_dir}/${name}" "${fresh}/${name}" || return 1
        done
        mv -T "${fresh}" "${state}" || return 1
    fi
    # Earlier releases closed the folder of a self-updated binary to everyone but
    # root, and the server's user has to be able to run it.
    if [ -d "${appdata_dir}/bin" ] && [ ! -L "${appdata_dir}/bin" ]; then
        chmod 711 "${appdata_dir}/bin"
    fi
    # Tools that reset permissions on appdata take these files away from the
    # server. Files with a second name are left alone, because giving one of
    # those away could give away a file somewhere else.
    find "${state}" -xdev \( -type d -o \( -type f -links 1 \) \) ! -user "${uid}" \
        -exec chown -h "${uid}:${gid}" {} +
    chmod 700 "${state}"
}

# Holds the helper's socket. Root owns it, the server's group may enter it, and
# the setgid bit gives the socket that group.
unraid_mcp_prepare_runtime_dir() {
    local dir="${1:-${UNRAID_MCP_RUNTIME_DIR}}" gid="${2:-${UNRAID_MCP_SERVER_GID}}"
    if [ -L "${dir}" ]; then
        echo "refusing symlinked runtime folder ${dir}" >&2
        return 1
    fi
    mkdir -p "${dir}" && chown "0:${gid}" "${dir}" && chmod 2750 "${dir}"
}
