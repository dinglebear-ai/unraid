# The Tool's Parameters

## Overview

The schema of the `unraid` tool tells an app which parameters it takes. It comes from Python type hints, and FastMCP checks every call against it.

## Actions

```python
UNRAID_ACTIONS = Literal[
    "array",
    "connect",
    "customization",
    "disk",
    "docker",
    "health",
    "help",
    "key",
    "live",
    "notification",
    "oidc",
    "onboarding",
    "plugin",
    "rclone",
    "setting",
    "subscriptions",
    "system",
    "user",
    "vm",
]
```

An app sees this as a fixed list, so it can only send one of these.

## All parameters

Only `action` is always needed. Each subaction uses the ones it needs and says so when one is missing:

```python
async def unraid(
    action: UNRAID_ACTIONS,
    subaction: str = "",
    ctx: Context | None = None,
    confirm: bool = False,
    # system
    device_id: str | None = None,
    # array + disk
    disk_id: str | None = None,
    correct: bool | None = None,
    slot: int | None = None,
    # disk
    log_path: str | None = None,
    tail_lines: int = 100,
    remote_name: str | None = None,
    source_path: str | None = None,
    destination_path: str | None = None,
    backup_options: dict[str, Any] | None = None,
    # docker
    container_id: str | None = None,
    network_id: str | None = None,
    container_ids: list[str] | None = None,
    with_image: bool = False,
    autostart_entries: list[dict[str, Any]] | None = None,
    organizer_input: dict[str, Any] | None = None,
    # vm
    vm_id: str | None = None,
    # notification
    notification_id: str | None = None,
    notification_ids: list[str] | None = None,
    notification_type: str | None = None,
    importance: str | None = None,
    offset: int = 0,
    limit: int = 20,
    list_type: str = "UNREAD",
    title: str | None = None,
    subject: str | None = None,
    description: str | None = None,
    # key
    key_id: str | None = None,
    name: str | None = None,
    roles: list[str] | None = None,
    permissions: list[str] | None = None,
    permissions_input: list[dict[str, Any]] | None = None,
    # plugin
    names: list[str] | None = None,
    bundled: bool = False,
    restart: bool = True,
    url: str | None = None,
    plugin_name: str | None = None,
    forced: bool = False,
    operation_id: str | None = None,
    # rclone
    provider_type: str | None = None,
    config_data: dict[str, Any] | None = None,
    # setting
    settings_input: dict[str, Any] | None = None,
    ups_config: dict[str, Any] | None = None,
    config_input: dict[str, Any] | None = None,
    comment: str | None = None,
    sys_model: str | None = None,
    # connect
    connect_input: dict[str, Any] | None = None,
    # onboarding
    onboarding_input: dict[str, Any] | None = None,
    # customization
    theme_name: str | None = None,
    locale: str | None = None,
    # oidc
    provider_id: str | None = None,
    token: str | None = None,
    # subscriptions
    subscription_query: str | None = None,
    # live
    path: str | None = None,
    collect_for: float = 5.0,
    timeout: float = 10.0,
    # log filtering (disk/logs + live/log_tail)
    level: str | None = None,
    context: int = 2,
) -> dict[str, Any] | str:
```

## The question before risky actions

The server only asks a question before an action that can lose data or stop things. Your Unraid address
and key are set in the plugin's form or the settings file.

```python
class _ConfirmAction(BaseModel):
    confirmed: bool = Field(False, description="Check the box to confirm and proceed")
```

`elicit_destructive_confirmation()` shows it as a check box.

## GraphQL Query Organization

Each area keeps its GraphQL requests in dicts:

```python
# Example from _docker.py
_DOCKER_QUERIES = {
    "list": "{ docker { containers { ... } } }",
    "details": "query ($id: String!) { docker { container(id: $id) { ... } } }",
    "networks": "{ docker { networks { ... } } }",
}

_DOCKER_MUTATIONS = {
    "start": "mutation ($id: String!) { dockerContainerStart(id: $id) { ... } }",
}
```

Mutations (requests that change something) are handled first and return before the lookup in the query dict. Otherwise they would fail with a `KeyError`.

## Risky actions

Each area lists its risky subactions in a set:

```python
_ARRAY_DESTRUCTIVE = {"stop_array", "remove_disk", "clear_disk_stats"}
_VM_DESTRUCTIVE = {"force_stop", "reset"}
_NOTIFICATION_DESTRUCTIVE = {"delete", "delete_archived"}
```

## Which part of Unraid's API each subaction uses

| Root | Used by |
| --- | --- |
| `info` | `system/overview`, `system/display`, health check |
| `array` | `system/array`, `array/*` |
| `vars` | `system/network`, `system/variables` |
| `metrics` | `system/metrics` |
| `services` | `system/services` |
| `display` | `system/display_details` (safe direct root) |
| `servers` | `system/servers`, `system/network` |
| `network` | `system/network_access_urls` (safe direct root) |
| `server` | `system/server_details` (safe direct root; API key omitted) |
| `registration` | `system/registration` |
| `online` | `system/online`, `health/test_connection` |
| `owner` | `system/owner` |
| `settings` | `system/settings` |
| `flash` | `system/flash` |
| `upsDevices` / `upsDeviceById` | `system/ups_devices`, `system/ups_device` |
| `upsConfiguration` | `system/ups_config` |
| `parityHistory` | `array/parity_history` |
| `disk` / `disks` | `disk/disk_details`, `disk/disks` |
| `shares` | `disk/shares` |
| `logFiles` / `logFile` | `disk/log_files`, `disk/logs` |
| `docker.containers` / `docker.networks` | `docker/*` |
| `vms` | `vm/*` |
| `notifications` | `notification/*` |
| `apiKeys` / `apiKey` | `key/*` |
| `plugins` | `plugin/list` |
| `rclone` | `rclone/*` |
| `connect` | `connect/status` (safe direct root; settings values omitted), `connect/*` |
| `customization` | `customization/details` (safe direct root; activation-code values omitted), `customization/*` |
| `oidcProviders` / `oidcConfiguration` | `oidc/*` |
| `me` | `user/me` |

## See Also

- [TOOLS.md](TOOLS.md): every action and subaction
- [PATTERNS.md](PATTERNS.md): how the code is written
- [../upstream/CLAUDE.md](../upstream/CLAUDE.md): Unraid's GraphQL schema
