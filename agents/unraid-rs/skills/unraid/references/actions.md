# Action reference

Every action of the Rust server. **Required** arguments are bold. With more than one server
configured, every action except `app_search`, `servers_configured`, `status` and `help` also
takes `server`, and every change requires it.

- **R**: read, needs `unraid:read`
- **W**: change, needs `unraid:admin`
- **W!**: change that the server confirms with the user first
- **H**: runs in the host helper, needs `unraid:host`, and is listed only while the owner has it switched on. With a paired box it is always listed. With several servers, name one: each box needs its own helper
- **H!**: the same, confirmed with the user first

Contents: [Array, disks and parity](#array-disks-and-parity), [Disk usage](#disk-usage), [Security](#security), [Maintenance](#maintenance), [App backups and cleanup](#app-backups-and-cleanup), [User scripts](#user-scripts), [Docker](#docker), [Docker folders](#docker-folders), [Virtual machines](#virtual-machines), [Notifications](#notifications), [System](#system), [UPS](#ups), [Apps](#apps), [Plugins](#plugins), [API keys and permissions](#api-keys-and-permissions), [Backup](#backup), [Remote access and Unraid Connect](#remote-access-and-unraid-connect), [Single sign-on](#single-sign-on), [Look and first setup](#look-and-first-setup)

## Array, disks and parity

| Action | | Arguments | What it does |
| --- | --- | --- | --- |
| `array` | R |  | Array state, capacity, parity check progress, and each data, parity and cache disk with errors and temperature |
| `disks` | R |  | Physical disks: model, serial, size, temperature, SMART status, partitions |
| `disk` | R | **`id`** | One physical disk |
| `assignable_disks` | R |  | Disks that aren't part of the array yet |
| `parity_history` | R | `limit`, `offset` | Past parity checks: date, duration, speed, errors |
| `shares` | R | `name`, `limit`, `offset` | User shares: size, free, used, cache setting |
| `array_set_state` | W! | **`desired_state`**, `decryption_password`, `decryption_keyfile` | `desired_state` is `START` or `STOP`. Only `STOP` is confirmed. After a stop, Unraid's API can go on saying `STARTED` until it is restarted (`unraid-api restart`), so trust the Main page. Starting an encrypted array takes `decryption_password` or `decryption_keyfile`: have the user unlock it on the Unraid page rather than send a passphrase through chat |
| `array_add_disk_to_array` | W | **`id`**, `slot` | Add a disk, optionally to a given `slot` |
| `array_remove_disk_from_array` | W! | **`id`**, `slot` | Remove a disk. Unraid removes whatever is in `slot`, whichever `id` you send, so check both in `array`. The array must be stopped. Unraid 7.4 dropped this from its API: use the Main page there |
| `array_mount_array_disk` | W | **`id`** | Always an error, like the next two: Unraid's API reports success for them but does nothing (seen up to 7.4.1), so nothing is sent. Array disks mount only when the array starts |
| `array_unmount_array_disk` | W | **`id`** | Always an error. Array disks unmount only when the array stops |
| `array_clear_array_disk_statistics` | W | **`id`** | Always an error. **Clear Stats** on Unraid's Main page clears the counters of every disk |
| `parity_check_start` | W | `correct` | `correct=true` writes corrections, `false` (default) only reports |
| `parity_check_pause` | W |  | Pause the running check |
| `parity_check_resume` | W |  | Resume a paused check |
| `parity_check_cancel` | W |  | Cancel the running check; its progress is lost |

## Disk usage

| Action | | Arguments | What it does |
| --- | --- | --- | --- |
| `disk_usage` | H | `shares`, `disks`, `wake_disks`, `max_minutes`, `dry_run` | Start a background scan. The reply's `plan` says which disks it reads and skips. `dry_run=true` only returns the plan |
| `disk_usage_result` | H | `id`, `share`, `depth`, `limit` | Progress, or totals in bytes by disk, share and folder. The newest scan if `id` is left out. `depth` is 1 (shares) to 3, `limit` up to 100 |
| `disk_usage_cancel` | H | `id` | Stop the scan and keep what it has counted |

## Security

| Action | | Arguments | What it does |
| --- | --- | --- | --- |
| `security_check` | H |  | What is exposed: open shares, a missing root password, Telnet, an unencrypted web page, remote access, and apps that are privileged, control Docker or listen on the network. `not_checked` lists the gaps |

## Maintenance

| Action | | Arguments | What it does |
| --- | --- | --- | --- |
| `mover_status` | H |  | Whether the mover runs. `disks_to_empty` lists disks it would also empty |
| `mover_start` | H! |  | Start the mover |
| `mover_stop` | H! |  | Stop it. Files not moved yet stay where they are |
| `smart_report` | H | **`disk`**, `wake_disk` | SMART health, attributes, error log and self-test results of one disk, as text |
| `smart_test` | H! | **`disk`**, `long`, `wake_disk` | Start a self-test on the disk itself. Short unless `long=true`, which takes hours. Only the long one is confirmed |
| `smart_test_stop` | H | **`disk`** | End a self-test |
| `snapshot_list` | H |  | Snapshots, and `shares_that_can_have_them` |
| `snapshot_take` | H | **`disk`**, **`share`** | Snapshot one share on one disk or pool. Not a backup |
| `snapshot_delete` | H! | **`disk`**, **`share`**, **`snapshot`** | Delete a snapshot this server took |
| `share_create` | H! | **`new_share`** | New share with default settings. Unraid chooses its disk or pool, which the answer names |

## App backups and cleanup

| Action | | Arguments | What it does |
| --- | --- | --- | --- |
| `app_backups` | H |  | Backups of this server and of the Appdata Backup plugin |
| `app_backup` | H! | **`app`**, **`share`**, `dry_run` | Back up an app's appdata and template to a share. Stops the app meanwhile. `dry_run=true` only returns the plan |
| `app_backup_check` | H | **`backup`** | Unpack a backup and test it |
| `app_restore` | H! | **`backup`** | Replace an app's data with a backup. The old data is kept beside it |
| `cleanup_find` | H |  | Look for what removed apps left behind |
| `cleanup_set_aside` | H! | **`folder`** | Move an unused folder out of appdata. Frees no space yet |
| `cleanup_put_back` | H! | **`set_aside`** | Undo that |
| `cleanup_delete` | H! | **`set_aside`** | Delete a folder set aside at least a day ago |
| `task_status` | H |  | Progress, then the result, of the last backup, check, restore or cleanup job |
| `task_cancel` | H | `id` | Stop that job. Give the `id` from `task_status`, so that a newer job isn't stopped by mistake |

## User scripts

| Action | | Arguments | What it does |
| --- | --- | --- | --- |
| `script_list` | H |  | User scripts and which ones the owner allowed |
| `script_run` | H! | **`script_name`** | Run an allowed script as root |
| `script_log` | H | **`script_name`** | The end of what it printed |

## Docker

`id` is the container's ID from `docker`.

| Action | | Arguments | What it does |
| --- | --- | --- | --- |
| `docker` | R | `state`, `limit`, `offset` | All containers: state, status, ports, autostart, update available. Leave `state` out: it matches names |
| `docker_logs` | R | **`id`**, `tail` | Log lines, last 100 unless `tail` says otherwise |
| `docker_start` | W | **`id`** | Start |
| `docker_stop` | W | **`id`** | Stop |
| `docker_restart` | W | **`id`** | Restart. Before Unraid 7.4 this is a stop and then a start, so never use it there on a container this connection runs through, such as a reverse proxy or a tunnel. If the start fails, the error says so: the container is then stopped |
| `docker_pause` | W | **`id`** | Pause |
| `docker_unpause` | W | **`id`** | Resume a paused container |
| `docker_update_container` | W | **`id`** | Pull and apply the update for one container. Can take longer than the 30 second timeout |
| `docker_update_containers` | W | **`ids`** | The same for several |
| `docker_update_all_containers` | W |  | Update everything that `docker` lists with an update. Unraid (up to at least 7.4.1) never lists Docker's official images, such as `nginx`: update those by ID |
| `docker_remove_container` | W! | **`id`**, `with_image` | Remove a container, and its image with `with_image=true`. App data stays |
| `docker_update_autostart_configuration` | W | **`entries`**, `persist_user_preferences` | Replace the whole autostart list; see SKILL.md |
| `refresh_docker_digests` | W |  | Check again which containers have updates |
| `sync_docker_template_paths` | W |  | Match containers to their saved templates |
| `reset_docker_template_mappings` | W! |  | Forget all template matches, custom ones included |

## Docker folders

Folders on Unraid's Docker page. They change the layout, not the containers. No action lists the current layout; each of these returns it.

| Action | | Arguments | What it does |
| --- | --- | --- | --- |
| `docker_create_folder` | W | **`name`**, `parent_id`, `children_ids` | New folder |
| `docker_create_folder_with_items` | W | **`name`**, `parent_id`, `source_entry_ids`, `position` | New folder that takes in existing entries |
| `docker_set_folder_children` | W | `folder_id`, **`children_ids`** | Replace a folder's contents; leave `folder_id` out for the top level |
| `docker_move_entries_to_folder` | W | **`source_entry_ids`**, **`destination_folder_id`** | Move entries into a folder |
| `docker_move_items_to_position` | W | **`source_entry_ids`**, **`destination_folder_id`**, **`position`** | Move entries to a position in a folder |
| `docker_rename_folder` | W | **`folder_id`**, **`new_name`** | Rename |
| `docker_delete_entries` | W! | **`entry_ids`** | Delete layout entries |
| `docker_update_view_preferences` | W | `view_id`, `prefs` | Save view settings: `prefs` is free-form JSON |

## Virtual machines

`id` is the VM's ID from `vms`.

| Action | | Arguments | What it does |
| --- | --- | --- | --- |
| `vms` | R | `limit`, `offset` | All VMs and their state |
| `vm_start` | W | **`id`** | Start |
| `vm_stop` | W! | **`id`** | Ask the guest to shut down. Unraid cuts its power if it is still running after about 10 seconds, so for a slow guest have the user shut it down from inside |
| `vm_pause` | W | **`id`** | Pause |
| `vm_resume` | W | **`id`** | Resume |
| `vm_reboot` | W | **`id`** | Ask the guest to shut down, then start it. Fails, leaving the VM as it is, if the guest takes longer than about 10 seconds |
| `vm_force_stop` | W! | **`id`** | Cut the power; unsaved data is lost |
| `vm_reset` | W! | **`id`** | Press the reset button; unsaved data is lost |

## Notifications

`importance` is `INFO`, `WARNING` or `ALERT`.

| Action | | Arguments | What it does |
| --- | --- | --- | --- |
| `notifications` | R | `limit`, `offset` | Counts, plus the unread warnings and alerts |
| `create_notification` | W | **`title`**, **`subject`**, **`description`**, **`importance`**, `link` | Post a notification on the server |
| `notify_if_unique` | W | **`title`**, **`subject`**, **`description`**, **`importance`**, `link` | The same, unless an identical unread one exists |
| `archive_notification` | W | **`id`** | Archive one |
| `archive_notifications` | W | **`ids`** | Archive several |
| `archive_all` | W | `importance` | Archive all, or all of one importance |
| `unread_notification` | W | **`id`** | Mark one unread |
| `unarchive_notifications` | W | **`ids`** | Bring several back from the archive |
| `unarchive_all` | W | `importance` | Bring back all, or all of one importance |
| `recalculate_overview` | W |  | Recount |
| `delete_archived_notifications` | W! |  | Delete the entire archive for good |

## System

| Action | | Arguments | What it does |
| --- | --- | --- | --- |
| `health_check` | R |  | One report on what's wrong, most serious first, with evidence, likely causes and what couldn't be checked |
| `upgrade_check` | R | `version` | What is known that a newer Unraid would break: plugins by strength of evidence, disks to see to first, known issues, rollback notes. Other changes in the release notes aren't shown. The newest release if `version` is left out |
| `metric_history` | R | `metric`, `hours` | CPU, memory, and each disk's temperature, free space and errors over time. `metric` is the start of a name, such as `temp_c:` or `free_bytes:disk1`. Up to three series come with points |
| `config_changes` | R | `days` | What changed in settings, shares, apps, plugins and disks, and between which hours |
| `info` | R |  | OS, CPU, memory layout, Unraid and kernel versions |
| `metrics` | R |  | CPU, memory and temperature sensors right now. `unit` is `CELSIUS`, `FAHRENHEIT`, `KELVIN` or `RANKINE` |
| `server` | R |  | Name, addresses, online status |
| `servers` | R |  | Servers on the same Unraid account |
| `servers_configured` | R |  | The servers this install manages, the default one, and whether each answers |
| `online` | R |  | Whether the Unraid API answers |
| `status` | R |  | The MCP server's own version and counters. Doesn't contact Unraid |
| `help` | R |  | The names of the enabled actions |
| `services` | R | `limit`, `offset` | System services and uptime |
| `log_files` | R | `limit`, `offset` | Log files with exact paths |
| `log_file` | R | **`path`**, `lines`, `start_line` | Lines from one log file |
| `network` | R |  | Access URLs |
| `network_interfaces` | R |  | Interfaces, addresses, link state |
| `registration` | R |  | License type, state, expiry |
| `flash` | R |  | USB boot drive |
| `vars` | R |  | System variables: name, time zone, ports, SSL, SSH |
| `config` | R |  | Whether the configuration is valid |
| `settings` | R |  | Unified settings, with the schema of their keys |
| `system_time` | R |  | Time, time zone, NTP |
| `time_zone_options` | R |  | Valid time zones |
| `update_server_identity` | W! | **`name`**, `comment`, `sys_model` | Change the name, comment or model. `name` is always required, so pass the current one to keep it. A new name needs the array stopped. A new comment or model restarts Unraid's services: every container and VM stops, and only those set to autostart come back |
| `update_system_time` | W! | `input` | Time zone, NTP or manual time; shape in SKILL.md |
| `update_temperature_config` | W | `input` | `input` keys, all optional: `enabled`, `polling_interval`, `default_unit`, `sensors` {`lm_sensors` {`enabled`, `config_path`}, `smartctl` {`enabled`}, `ipmi` {`enabled`, `args`}}, `thresholds` {`cpu_warning`, `cpu_critical`, `disk_warning`, `disk_critical`, `warning`, `critical`}, `history` {`max_readings`, `retention_ms`} |
| `update_settings` | W! | **`input`** | `input` is a JSON object of settings. Read `settings` first for the keys, and send only what changes |
| `update_ssh_settings` | W! | **`enabled`**, **`port`** | Turn SSH on or off and set its port. Can cut off the user's shell access |

## UPS

| Action | | Arguments | What it does |
| --- | --- | --- | --- |
| `ups` | R | `limit`, `offset` | Battery, runtime, load, voltage |
| `ups_device_by_id` | R | **`id`** | One UPS |
| `ups_config` | R |  | Shutdown thresholds and connection settings |
| `configure_ups` | W! | `config` | Change them. Unraid (up to at least 7.4.1) refuses every value, so use Settings > UPS Settings. `ups_cable`: `USB`, `SIMPLE`, `SMART`, `ETHER`, `CUSTOM` (with `custom_ups_cable`). `ups_type`: `USB`, `APCSMART`, `NET`, `SNMP`, `DUMB`, `PCNET`, `MODBUS`. Other keys: `device`, `override_ups_capacity` |

## Apps

| Action | | Arguments | What it does |
| --- | --- | --- | --- |
| `app_search` | R | **`query`**, `kind`, `limit`, `offset` | Search Community Applications for Docker apps and plugins. `kind` is `docker` or `plugin`. Installs nothing. No CLI command |

## Plugins

| Action | | Arguments | What it does |
| --- | --- | --- | --- |
| `installed_unraid_plugins` | R |  | Installed `.plg` plugins, names only |
| `plugins` | R | `name`, `limit`, `offset` | Modules of the Unraid API, with versions |
| `unraid_plugins_install_plugin` | W! | `name`, **`url`**, `forced` | Install a `.plg` from a URL. Runs as root, in the background |
| `unraid_plugins_install_language` | W! | `name`, **`url`**, `forced` | The same for a language pack |
| `plugin_install_operations` | R |  | Running and finished installs |
| `plugin_install_operation` | R | **`id`** | One install and its output |
| `add_plugin` | W! | `input` | Add Unraid API modules by package name; shape in SKILL.md. `unraid-api-plugin-connect` stays only if the Unraid Connect plugin is installed |
| `remove_plugin` | W! | `input` | Remove Unraid API modules. It can't uninstall a `.plg` plugin, and no action does |

## API keys and permissions

Roles are `ADMIN`, `CONNECT`, `GUEST` and `VIEWER`. `permissions` is `[{"resource": "DOCKER", "actions": ["READ_ANY"]}]`.

| Action | | Arguments | What it does |
| --- | --- | --- | --- |
| `api_keys` | R |  | All keys with their roles and permissions, without the secrets |
| `api_key` | R | **`id`** | One key, without its secret |
| `api_key_possible_roles` | R |  | Valid roles |
| `api_key_possible_permissions` | R |  | Valid resources and actions |
| `get_permissions_for_roles` | R | **`roles`** | What roles allow |
| `preview_effective_permissions` | R | `roles`, `permissions` | What roles plus extra permissions would allow |
| `get_available_auth_actions` | R |  | Valid permission verbs |
| `get_api_key_creation_form_schema` | R |  | The web form's schema |
| `api_key_create` | W! | **`name`**, `description`, `roles`, `permissions`, `overwrite` | New key, at least one role or permission. Returns the secret once, and only for a new name. `overwrite=true` replaces the access of a key with that name |
| `api_key_update` | W! | **`id`**, `name`, `description`, `roles`, `permissions` | Change a key. `roles` or `permissions` is needed every time, and replaces that list |
| `api_key_add_role` | W! | **`api_key_id`**, **`role`** | Add a role |
| `api_key_remove_role` | W | **`api_key_id`**, **`role`** | Remove a role |
| `api_key_delete` | W! | **`ids`** | Delete keys. Whatever uses them loses access, possibly this server too |
| `me` | R |  | The account behind the server's own key, and its roles |

## Backup

| Action | | Arguments | What it does |
| --- | --- | --- | --- |
| `rclone` | R |  | Rclone remotes and drives. The three `rclone` actions fail on Unraid up to at least 7.4.1: its API can't reach rclone |
| `rclone_create_r_clone_remote` | W | **`name`**, **`type`**, `parameters` | New remote. `parameters` depends on `type`; let the user enter secrets on the Unraid page |
| `rclone_delete_r_clone_remote` | W! | **`name`** | Delete a remote |
| `initiate_flash_backup` | W! | **`remote_name`**, **`source_path`**, **`destination_path`**, `options` | Copy the boot drive to a remote. Unraid (up to at least 7.4.1) refuses every call. Overwrites what is at the destination. `options` takes rclone flags, such as `{"--dry-run": true}` |

## Remote access and Unraid Connect

The changes here affect whether the server can be reached from the internet.

| Action | | Arguments | What it does |
| --- | --- | --- | --- |
| `remote_access` | R |  | WAN access type, forwarding, port |
| `connect` | R |  | Dynamic remote access state |
| `cloud` | R |  | Connection to Unraid's cloud |
| `owner` | R |  | The Unraid account that owns the server |
| `setup_remote_access` | W! | **`access_type`**, `forward_type`, `port` | Set access type, forwarding and port; values in SKILL.md |
| `update_api_settings` | W! | `access_type`, `forward_type`, `port` | The same settings, each optional |
| `enable_dynamic_remote_access` | W! | **`enabled`**, **`access_url`** | `access_url` is `{"type": "WAN", "name": ..., "ipv4": ..., "ipv6": ...}`; `type` is required: `LAN`, `WAN`, `WIREGUARD`, `MDNS`, `OTHER` or `DEFAULT` |
| `connect_sign_in` | W! | **`api_key`**, `user_info` | Link the server to Unraid Connect. Takes a secret, so have the user sign in on the Unraid page |
| `connect_sign_out` | W! |  | Unlink it. Remote access through Connect stops |

## Single sign-on

| Action | | Arguments | What it does |
| --- | --- | --- | --- |
| `is_sso_enabled` | R |  | Whether SSO is on |
| `oidc_providers` | R |  | Configured providers |
| `oidc_provider` | R | **`id`** | One provider |
| `oidc_configuration` | R |  | Providers and allowed origins |
| `public_oidc_providers` | R |  | What the login page shows |
| `validate_oidc_session` | R | **`token`** | Check a session token |

## Look and first setup

Rarely needed on a server that is already set up.

| Action | | Arguments | What it does |
| --- | --- | --- | --- |
| `display` | R |  | Theme, units and dashboard display settings |
| `customization` | R |  | Setup status and languages |
| `public_theme` | R |  | Login page theme |
| `customization_set_theme` | W | **`theme`** | `azure`, `black`, `gray` or `white` |
| `customization_set_locale` | W | **`locale`** | Language code, such as `en_US` |
| `is_fresh_install` | R |  | Whether setup is still to be done |
| `internal_boot_context` | R |  | Whether the server can boot from an internal drive |
| `onboarding_refresh_internal_boot_context` | W |  | Recompute that |
| `onboarding_create_internal_boot_pool` | W! | **`pool_name`**, **`devices`**, **`boot_size_mib`**, **`update_bios`**, `reboot` | Create a boot pool. **Erases the listed `devices`** and can reboot the server |
| `onboarding_open_onboarding` | W |  | Open the setup guide |
| `onboarding_close_onboarding` | W |  | Close it |
| `onboarding_resume_onboarding` | W |  | Undo a skip |
| `onboarding_complete_onboarding` | W |  | Mark it finished |
| `onboarding_bypass_onboarding` | W |  | Skip it for now |
| `onboarding_reset_onboarding` | W! |  | Start it over |
| `onboarding_set_onboarding_override` | W | `input` | Test override. `input` keys, all optional: `onboarding` {`completed`, `completed_at_version`, `force_open`}, `activation_code`, `partner_info`, `registration_state` |
| `onboarding_clear_onboarding_override` | W |  | Remove the test override |
