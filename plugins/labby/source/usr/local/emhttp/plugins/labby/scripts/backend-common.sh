#!/bin/bash
# Host backend helpers. The real entrypoint initializes these absolute paths.
# Never source an operator-controlled config file.
config_read() {
  SERVICE=disabled RUNTIME=managed HTTP_HOST=127.0.0.1 HTTP_PORT=8765
  [[ -e "$config" ]] || return 0
  [[ -f "$config" && ! -L "$config" ]] || return 1
  local line key value seen=" "
  while IFS= read -r line || [[ -n "$line" ]]; do
    [[ -z "$line" || "$line" == \#* ]] && continue
    [[ "$line" =~ ^([A-Z_]+)=([A-Za-z0-9.]+)$ ]] || return 1
    key="${BASH_REMATCH[1]}" value="${BASH_REMATCH[2]}"
    [[ "$seen" != *" $key "* ]] || return 1
    seen+="$key "
    case "$key" in
      SERVICE) [[ "$value" == enabled || "$value" == disabled ]] || return 1; SERVICE="$value" ;;
      RUNTIME) [[ "$value" == managed || "$value" == external ]] || return 1; RUNTIME="$value" ;;
      HTTP_HOST) [[ "$value" == 127.0.0.1 ]] || return 1; HTTP_HOST="$value" ;;
      HTTP_PORT) [[ "$value" =~ ^[1-9][0-9]{0,4}$ && "$value" -le 65535 ]] || return 1; HTTP_PORT="$value" ;;
      *) return 1 ;;
    esac
  done < "$config"
}

provider_read() {
  local payload="$1"
  jq -e --arg root "$root" '
    .owner == "labby" and (.mode == "external" or .mode == "managed") and
    .client == ($root + "/usr/local/incus/bin/incus") and
    ((.incus_dir|type) == "string" and (.incus_dir|startswith($root + "/"))) and
    .socket == (.incus_dir + "/unix.socket") and
    (.storage_pool|test("^[A-Za-z0-9_-]+$")) and
    (.network|test("^[A-Za-z0-9_-]+$"))
  ' <<< "$payload" >/dev/null || return 1
  runtime_mode="$(jq -r .mode <<< "$payload")"
  client="$(jq -r .client <<< "$payload")"
  incus_dir="$(jq -r .incus_dir <<< "$payload")"
  pool="$(jq -r .storage_pool <<< "$payload")"
  network="$(jq -r .network <<< "$payload")"
  [[ -x "$client" && -d "$incus_dir" && ! -L "$incus_dir" ]] || return 1
  [[ -S "$incus_dir/unix.socket" || ( -n "$root" && -f "$incus_dir/unix.socket" ) ]] || return 1
}

incus() {
  # Explicit local socket, private client configuration. No implicit user
  # remotes or project, and no host socket inside the guest.
  INCUS_CONF="$client_conf" INCUS_DIR="$incus_dir" LD_LIBRARY_PATH="$root/usr/local/incus/lib" \
    timeout 300 "$client" "$@" </dev/null
}

project_record() {
  local projects
  projects="$(incus project list local: --format json)" || return 1
  jq -c --arg name "$project" '
    if type != "array" then error("unexpected project list") else
      [.[]|select(.name == $name)] | if length == 0 then null elif length == 1 then .[0] else error("ambiguous project") end
    end
  ' <<< "$projects"
}

instance_record() {
  local instances
  instances="$(incus list local: --project "$project" --format json)" || return 1
  jq -c --arg name "$instance" '
    if type != "array" then error("unexpected instance list") else
      [.[]|select(.name == $name)] | if length == 0 then null elif length == 1 then .[0] else error("ambiguous instance") end
    end
  ' <<< "$instances"
}

owned_project() {
  [[ -f "$owner_file" && ! -L "$owner_file" ]] || return 1
  local owner
  owner="$(cat "$owner_file")"
  [[ "$owner" =~ ^[a-f0-9]{64}$ ]] || return 1
  jq -e --arg owner "$owner" '.config["user.labby.owner"] == $owner and .config["features.profiles"] == "true" and .config["features.images"] == "true"' <<< "$1" >/dev/null
}

owned_instance() {
  local owner
  [[ -f "$owner_file" && ! -L "$owner_file" ]] || return 1
  owner="$(cat "$owner_file")"
  [[ "$owner" =~ ^[a-f0-9]{64}$ ]] || return 1
  jq -e --arg owner "$owner" --arg pool "$pool" --arg network "$network" '
    .type == "container" and .config["user.labby.owner"] == $owner and
    (.profiles|length) == 0 and
    (.expanded_config["security.privileged"] // "false") == "false" and
    (.expanded_config["security.nesting"] // "false") == "false" and
    (.expanded_config["raw.idmap"] // "") == "" and
    (.expanded_config["raw.lxc"] // "") == "" and
    (.expanded_config["raw.apparmor"] // "") == "" and
    (.expanded_config["security.idmap.isolated"] // "false") == "true" and
    .expanded_devices.root.type == "disk" and
    .expanded_devices.root.path == "/" and .expanded_devices.root.pool == $pool and
    (.expanded_devices.root.source // "") == "" and
    .expanded_devices.eth0.type == "nic" and .expanded_devices.eth0.network == $network and
    (.expanded_devices|keys|all(. == "root" or . == "eth0" or . == "labby-http")) and
    (if .expanded_devices["labby-http"] then
      .expanded_devices["labby-http"] | .type == "proxy" and
      (.bind // "host") == "host" and
      (.listen|test("^tcp:127\\.0\\.0\\.1:[1-9][0-9]{0,4}$")) and
      (.connect|test("^tcp:127\\.0\\.0\\.1:[1-9][0-9]{0,4}$")) and
      .listen == .connect
    else true end)
  ' <<< "$1" >/dev/null
}

read_pins() {
  [[ -f "$pins" && ! -L "$pins" ]] || return 1
  version="$(jq -er '.labby.version|select(test("^[0-9]+\\.[0-9]+\\.[0-9]+$"))' "$pins")" || return 1
  labby_url="$(jq -er .labby.url "$pins")" || return 1
  labby_sha="$(jq -er '.labby.sha256|select(test("^[a-f0-9]{64}$"))' "$pins")" || return 1
  image_url="$(jq -er .image.url "$pins")" || return 1
  image_sha="$(jq -er '.image.sha256|select(test("^[a-f0-9]{64}$"))' "$pins")" || return 1
  rootfs_url="$(jq -er .image.rootfs_url "$pins")" || return 1
  rootfs_sha="$(jq -er '.image.rootfs_sha256|select(test("^[a-f0-9]{64}$"))' "$pins")" || return 1
  [[ "$labby_url" == "https://github.com/dinglebear-ai/labby/releases/download/v$version/lab-x86_64-unknown-linux-gnu.tar.gz" ]] || return 1
  [[ "$image_url" =~ ^https://cloud-images\.ubuntu\.com/releases/26\.04/release-[0-9]{8}/ubuntu-26\.04-server-cloudimg-amd64-lxd\.tar\.xz$ ]] || return 1
  [[ "$rootfs_url" == "${image_url%-lxd.tar.xz}-root.tar.xz" ]] || return 1
  node_version="$(jq -er '.node.version|select(test("^[0-9]+\\.[0-9]+\\.[0-9]+$"))' "$pins")" || return 1
  node_url="$(jq -er .node.url "$pins")" || return 1
  node_sha="$(jq -er '.node.sha256|select(test("^[a-f0-9]{64}$"))' "$pins")" || return 1
  uv_version="$(jq -er '.uv.version|select(test("^[0-9]+\\.[0-9]+\\.[0-9]+$"))' "$pins")" || return 1
  uv_url="$(jq -er .uv.url "$pins")" || return 1
  uv_sha="$(jq -er '.uv.sha256|select(test("^[a-f0-9]{64}$"))' "$pins")" || return 1
  [[ "$node_url" == "https://nodejs.org/dist/v$node_version/node-v$node_version-linux-x64.tar.xz" ]] || return 1
  [[ "$uv_url" == "https://github.com/astral-sh/uv/releases/download/$uv_version/uv-x86_64-unknown-linux-gnu.tar.gz" ]] || return 1
}

verified_download() {
  local url="$1" digest="$2" file="$3" max="$4"
  [[ "$digest" =~ ^[a-f0-9]{64}$ ]] || return 1
  curl --fail --silent --show-error --location --proto '=https' --proto-redir '=https' \
    --connect-timeout 15 --max-time 240 --max-filesize "$max" -o "$file" "$url" || return 1
  printf '%s  %s\n' "$digest" "$file" | sha256sum -c - >/dev/null
}

status_json() {
  local health="$1" message="$2" current_version="${3:-}" active_port="${4:-}"
  jq -n --arg service "$SERVICE" --arg runtime "$RUNTIME" --arg host "$HTTP_HOST" --arg port "$HTTP_PORT" \
    --arg health "$health" --arg message "$message" --arg version "$current_version" --arg active_port "$active_port" \
    '{service:$service,runtime:$runtime,health:$health,message:$message,
      version:(if $version=="" then null else $version end),
      endpoint:(if $health=="ready" and $active_port!="" then "http://127.0.0.1:"+$active_port else null end),
      configured:{SERVICE:$service,RUNTIME:$runtime,HTTP_HOST:$host,HTTP_PORT:$port},
      active:(if $active_port=="" then null else {HTTP_HOST:"127.0.0.1",HTTP_PORT:$active_port} end)}'
}
