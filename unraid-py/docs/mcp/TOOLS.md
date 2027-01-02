# Everything the `unraid` tool can do

The server gives your AI app one tool, `unraid`. Every request names an `action`, which is a topic, and a
`subaction`, which is what to do:

```python
unraid(action="docker", subaction="restart", container_id="plex")
```

There are 19 actions with 179 subactions between them. `unraid(action="help")` lists them for the version you
have.

**Needs** says what you must add to the request. Anything marked "can take" is optional. Subactions marked
**risky** need `confirm=True`, or a yes from you in your app. See [Risky subactions](#risky-subactions).

Jump to: [`system`](#system) · [`health`](#health) · [`array`](#array) · [`disk`](#disk) · [`docker`](#docker) ·
[`vm`](#vm) · [`notification`](#notification) · [`key`](#key) · [`plugin`](#plugin) · [`rclone`](#rclone) ·
[`setting`](#setting) · [`connect`](#connect) · [`customization`](#customization) · [`oidc`](#oidc) ·
[`onboarding`](#onboarding) · [`user`](#user) · [`live`](#live) · [`subscriptions`](#subscriptions) ·
[`help`](#help)

## `system`

The server itself: version, load, network, license and UPS. 25 subactions, all read-only.

| Subaction | What you get | Needs |
| --- | --- | --- |
| `overview` | The best place to start: operating system, CPU, memory, versions and machine ID | |
| `server` | Short summary: name, uptime, Unraid version and array state | |
| `server_details` | The server's own record, with owner and addresses. Its API key is left out | |
| `servers` | All servers Unraid knows about, with their addresses | |
| `online` | Whether the server answers | |
| `array` | Array state, space and disk health | |
| `metrics` | CPU and memory use right now | |
| `network` | Web addresses, ports, and home and internet IP addresses | |
| `network_access_urls` | Every address you can reach the server at, with its type, name, IPv4 and IPv6 | |
| `network_interfaces` | Each network card, with its IPv4 and IPv6 addresses | |
| `network_metrics` | How much data is going over the network right now | |
| `services` | Running services, whether each is up, and its version | |
| `registration` | License type, key file and when it runs out | |
| `variables` | Unraid's own settings, such as time zone and shares | |
| `settings` | All settings, by name and value | |
| `config` | Whether the configuration is valid, and what is wrong if it isn't | |
| `display` | The name of the theme in use | |
| `display_details` | Case picture, theme, temperature units and limits, and language | |
| `owner` | The owner's name, picture and profile address | |
| `flash` | Who made the flash drive, and its model | |
| `ups_devices` | Every UPS, with battery and power readings | |
| `ups_device` | One UPS | `device_id` |
| `ups_config` | How UPS monitoring is set up | |
| `server_time` | The server's time, time zone and time servers | |
| `timezones` | Time zones you can choose. Long lists are cut short | |

## `health`

Whether everything works. 4 subactions, all read-only.

| Subaction | What you get | Needs |
| --- | --- | --- |
| `check` | A full check: how fast Unraid answers, array state, alerts and containers | |
| `test_connection` | Whether your address and key work, and how long the answer took in milliseconds | |
| `diagnose` | The state of live readings, error counts and reconnects | |
| `setup` | Whether your address and key are set, and how to set them | |

## `array`

The array, its disks and parity checks. 14 subactions.

| Subaction | What it does | Needs | Risky |
| --- | --- | --- | --- |
| `parity_status` | Shows how far a parity check is, its speed and its errors | | |
| `parity_history` | Shows past parity checks | | |
| `assignable_disks` | Lists disks that aren't in the array yet, for use with `add_disk` | | |
| `parity_start` | Starts a parity check | `correct`: `True` fixes errors, `False` only reports them | |
| `parity_pause` | Pauses a parity check | | |
| `parity_resume` | Carries on with a paused check | | |
| `parity_cancel` | Cancels a check | | |
| `start_array` | Starts the array | | |
| `stop_array` | Stops the array. Shares go away until you start it again | | Yes |
| `add_disk` | Adds a disk | `disk_id`, can take `slot` | |
| `remove_disk` | Removes a disk. Only older Unraid APIs can do this. Newer ones say it isn't supported | `disk_id` | Yes |
| `mount_disk` | Mounts a disk | `disk_id` | |
| `unmount_disk` | Unmounts a disk | `disk_id` | |
| `clear_disk_stats` | Erases a disk's read and write counts for good | `disk_id` | Yes |

## `disk`

Shares, physical disks, log files and flash backups. 6 subactions.

| Subaction | What it does | Needs | Risky |
| --- | --- | --- | --- |
| `shares` | Lists shares with their size, settings and encryption state | | |
| `disks` | Lists physical disks with their ID, device and name | | |
| `disk_details` | Shows one disk's serial number, size and temperature | `disk_id` | |
| `log_files` | Lists log files with their path, size and date | | |
| `logs` | Reads a log file | `log_path`, can take `tail_lines` (100 if you leave it out, at most 10000), `level` and `context` | |
| `flash_backup` | Backs up the flash drive with rclone. Overwrites what is at the destination | `remote_name`, `source_path` (must start with `/boot`), `destination_path`, can take `backup_options` | Yes |

Set up the backup location first with `rclone/create_remote`. The backup runs on the Unraid server and the
answer has its `status` and `jobId`. To restore, copy the files back with rclone.

Log files must be under `/var/log/` or `/boot/logs/`.

## `docker`

Containers, updates, folders and networks. 27 subactions.

| Subaction | What it does | Needs | Risky |
| --- | --- | --- | --- |
| `list` | Lists containers with ID, names, image, state and whether they start on their own | | |
| `details` | Shows one container: ports, folders, labels and network | `container_id` | |
| `logs` | Reads a container's log, with times and a marker to read on from | `container_id`, can take `tail_lines` (100 if you leave it out, at most 10000) | |
| `check_updates` | Shows which containers have an update | | |
| `ports` | Lists the server's ports that running containers use, in order | | |
| `start` | Starts a container | `container_id` | |
| `stop` | Stops a container | `container_id` | |
| `restart` | Stops a container, then starts it | `container_id` | |
| `unpause` | Carries on with a paused container | `container_id` | |
| `remove_container` | Removes a container, and its image with `with_image=True` | `container_id` | Yes |
| `update_container` | Updates one container | `container_id` | |
| `update_containers` | Updates several containers | `container_ids` | |
| `update_all_containers` | Updates every container that has an update | | |
| `update_autostart` | Sets which containers start on their own | `autostart_entries`: `[{id, autoStart, wait?}]` | |
| `refresh_digests` | Looks for new updates | | |
| `sync_template_paths` | Matches containers with their Unraid templates again | | |
| `reset_template_mappings` | Forgets which template belongs to which container | | Yes |
| `create_folder` | Makes a folder on the Docker page | `organizer_input`: `{name, …}` | |
| `create_folder_with_items` | Makes a folder with containers in it | `organizer_input` | |
| `rename_folder` | Renames a folder | `organizer_input`: `{folderId, newName}` | |
| `set_folder_children` | Sets what is in a folder | `organizer_input`: `{childrenIds, …}` | |
| `delete_entries` | Deletes folders or entries from the Docker page, not the containers | `organizer_input`: `{entryIds}` | Yes |
| `move_entries_to_folder` | Moves entries into a folder | `organizer_input` | |
| `move_items_to_position` | Changes the order of entries | `organizer_input` | |
| `update_view_preferences` | Changes how the Docker page looks | `organizer_input`: `{prefs, …}` | |
| `networks` | Lists Docker networks | | |
| `network_details` | Shows one network: its containers, options, labels and IPv6 | `network_id` | |

To read about a container, give its name, its ID or the start of either, as long as only one fits. To change
one, give its exact name or full ID.

Folder subactions read everything from `organizer_input`. Its fields are `name`, `parentId`, `childrenIds`,
`folderId`, `newName`, `entryIds`, `sourceEntryIds`, `destinationFolderId`, `position`, `viewId` and `prefs`.
They answer with a version number, not the new layout. Look at the Docker page to see that.

## `vm`

Virtual machines. 9 subactions.

| Subaction | What it does | Needs | Risky |
| --- | --- | --- | --- |
| `list` | Lists VMs with their name, ID and state | | |
| `details` | Shows one VM | `vm_id` | |
| `start` | Starts a VM | `vm_id` | |
| `stop` | Shuts a VM down the normal way | `vm_id` | |
| `pause` | Pauses a VM | `vm_id` | |
| `resume` | Carries on with a paused VM | `vm_id` | |
| `reboot` | Restarts a VM the normal way | `vm_id` | |
| `force_stop` | Cuts a VM's power. Unsaved work can be lost | `vm_id` | Yes |
| `reset` | Presses a VM's reset button. Unsaved work can be lost | `vm_id` | Yes |

`vm_id` can be the VM's name or ID.

## `notification`

Unraid's notifications. 13 subactions.

| Subaction | What it does | Needs | Risky |
| --- | --- | --- | --- |
| `overview` | Counts unread and archived notifications by importance | | |
| `list` | Lists notifications | Can take `list_type` (`UNREAD` or `ARCHIVE`, `UNREAD` if you leave it out), `importance`, `limit`, `offset` | |
| `create` | Makes a notification | `title` (up to 200 characters), `subject` (500), `description` (2000), `importance` (`INFO`, `WARNING` or `ALERT`) | |
| `notify_if_unique` | Makes one only if there isn't the same one already | Same as `create` | |
| `archive` | Archives one | `notification_id` | |
| `mark_unread` | Moves one from the archive back to unread | `notification_id` | |
| `recalculate` | Counts them again | | |
| `archive_all` | Archives all unread ones | Can take `importance` | |
| `archive_many` | Archives several | `notification_ids` | |
| `unarchive_many` | Moves several back to unread | `notification_ids` | |
| `unarchive_all` | Moves the whole archive back to unread | Can take `importance` | |
| `delete` | Deletes one for good | `notification_id`, `notification_type` (`UNREAD` or `ARCHIVE`) | Yes |
| `delete_archived` | Deletes the whole archive for good | | Yes |

## `key`

Unraid API keys and what they may do. 13 subactions.

| Subaction | What it does | Needs | Risky |
| --- | --- | --- | --- |
| `list` | Lists keys with their roles and permissions | | |
| `get` | Shows one key | `key_id` | |
| `possible_roles` | Lists the roles a key can have | | |
| `possible_permissions` | Lists the permissions a key can have | | |
| `permissions_for_roles` | Shows what roles allow | `roles` | |
| `preview_permissions` | Shows what a mix of roles and permissions would allow | `roles`, `permissions_input` (`[{resource, actions}]`) or both | |
| `auth_actions` | Lists every kind of permission | | |
| `creation_form_schema` | Describes the form for making a key | | |
| `create` | Makes a key | `name`, can take `roles` and `permissions` | |
| `update` | Changes a key's name, roles or permissions | `key_id`, can take `name`, `roles` and `permissions` | |
| `delete` | Deletes a key. Everything that uses it stops working at once | `key_id` | Yes |
| `add_role` | Gives a key one more role | `key_id`, `roles` (only the first is used) | |
| `remove_role` | Takes a role from a key | `key_id`, `roles` (only the first is used) | |

`create` answers with the new key itself, so your AI app sees it. Anyone who has the key can do what it allows. `list`
and `get` leave it out.

## `plugin`

Unraid plugins. 8 subactions.

| Subaction | What it does | Needs | Risky |
| --- | --- | --- | --- |
| `list` | Lists installed plugins with their version | | |
| `installed_unraid` | Lists the `.plg` file names of installed plugins | | |
| `install_operations` | Lists installs that are running or done | | |
| `install_operation` | Shows how one install is going | `operation_id` | |
| `add` | Installs plugins by name | `names`, can take `bundled` and `restart` | |
| `remove` | Uninstalls plugins | `names`, can take `bundled` and `restart` | Yes |
| `install` | Installs a plugin from a web address. **It runs with full control of your server** | `url`, can take `plugin_name` and `forced` | Yes |
| `install_language` | Installs a language pack the same way, **also with full control** | `url` | Yes |

`install` and `install_language` answer before they are done. Follow them with `install_operation` or
`live/plugin_install_updates`.

## `rclone`

Backup locations in the cloud. 4 subactions.

| Subaction | What it does | Needs | Risky |
| --- | --- | --- | --- |
| `list_remotes` | Lists the locations you set up | | |
| `config_form` | Shows what a kind of location needs | Can take `provider_type` | |
| `create_remote` | Adds a location | `name`, `provider_type`, `config_data` (up to 50 simple values) | |
| `delete_remote` | Removes a location from Unraid. What is stored there stays | `name` | Yes |

## `setting`

System settings. 6 subactions.

| Subaction | What it does | Needs | Risky |
| --- | --- | --- | --- |
| `update` | Changes settings | `settings_input` (up to 100 simple values) | |
| `configure_ups` | Replaces the UPS settings | `ups_config` | Yes |
| `update_ssh` | Changes SSH. Turning it off or changing the port can lock you out of the command line | `config_input`: `{enabled, port}` | Yes |
| `update_temperature` | Changes the temperature sensor settings | `config_input` | |
| `update_system_time` | Changes the time, time zone or time servers. A wrong time can break secure connections | `config_input` | Yes |
| `update_server_identity` | Changes the server's name, comment and model | `name`, can take `comment` and `sys_model` | |

## `connect`

Unraid Connect and reaching your server from outside. 8 subactions.

| Subaction | What it does | Needs | Risky |
| --- | --- | --- | --- |
| `remote_access` | Shows the remote access settings | | |
| `cloud` | Shows the connection to Unraid Connect, and whether the key is valid | | |
| `status` | Shows remote access and which settings there are. Their values are left out | | |
| `update_api_settings` | Changes Connect settings, including whether your server can be reached from the internet | `connect_input`: `{accessType?, forwardType?, port?}` | Yes |
| `sign_in` | Signs the server in to Unraid Connect | `connect_input`: `{apiKey, userInfo?}` | Yes |
| `sign_out` | Signs the server out of Unraid Connect | | Yes |
| `setup_remote_access` | Sets up remote access. This can open your server to the internet | `connect_input` | Yes |
| `enable_dynamic_remote_access` | Turns remote access on or off for one address | `connect_input`: `{url, enabled}` | Yes |

## `customization`

Theme and language. 6 subactions.

| Subaction | What it does | Needs |
| --- | --- | --- |
| `public_theme` | Shows the theme on the sign-in page, which is also the server's theme | |
| `is_initial_setup` | Shows whether this is a new install | |
| `sso_enabled` | Shows whether sign-in through another service is on | |
| `details` | Shows setup and language details. Activation codes are left out | |
| `set_theme` | Changes the theme | `theme_name` |
| `set_locale` | Changes the language | `locale` |

## `oidc`

Sign-in through other services, such as Google or your own sign-in server. 5 subactions, all read-only.

| Subaction | What you get | Needs |
| --- | --- | --- |
| `providers` | Every service, with its client ID, scopes and rules | |
| `provider` | One service | `provider_id` |
| `configuration` | The settings, with the web addresses allowed by default | |
| `public_providers` | What the sign-in page shows: button text, icon and style | |
| `validate_session` | Whether a sign-in is still valid | `token` |

## `onboarding`

The first setup of a new server. 11 subactions. A server that is already set up rarely needs these.

| Subaction | What it does | Needs | Risky |
| --- | --- | --- | --- |
| `internal_boot_context` | Shows what Unraid knows about starting from an internal disk | | |
| `refresh_internal_boot_context` | Works that out again | | |
| `open` | Opens the setup | | |
| `close` | Closes it | | |
| `resume` | Carries on with it | | |
| `bypass` | Skips it | | |
| `complete` | Marks it as done | | |
| `reset` | Starts the setup over | | Yes |
| `set_override` | Replaces what the setup found with your own values | `onboarding_input` | |
| `clear_override` | Goes back to what it found | | |
| `create_internal_boot_pool` | Makes a pool to start from. **It formats disks and may restart the server** | `onboarding_input` | Yes |

## `user`

| Subaction | What you get | Needs |
| --- | --- | --- |
| `me` | Who your API key belongs to: ID, name, description and roles | |

## `live`

Live readings. 17 subactions, all read-only.

Most give you one reading:

| Subaction | What you get |
| --- | --- |
| `cpu` | CPU use, in total and for each core |
| `memory` | Memory and swap in use and free |
| `cpu_telemetry` | CPU power and temperature |
| `array_state` | Array state, space and parity check |
| `docker_container_stats` | CPU, memory, network and disk use of each container |
| `temperature` | Temperature sensors |
| `network_metrics` | Data going over the network |

These only send something when it changes. If nothing comes in time, nothing changed recently:

| Subaction | What you get |
| --- | --- |
| `parity_progress` | How far a parity check is, its speed and its errors |
| `ups_status` | UPS battery, time left and load |
| `notifications_overview` | Notification counts by importance |
| `notifications_warnings` | Warnings and alerts |
| `owner` | Changes to the owner's profile |
| `server_status` | The server's registration and connection |
| `display` | Changes to the theme and display |

These collect everything that comes in for a while:

| Subaction | What you get | Needs |
| --- | --- | --- |
| `log_tail` | New lines in a log file | `path`, under `/var/log/` or `/boot/logs/`, can take `level` and `context` |
| `notification_feed` | New notifications | |
| `plugin_install_updates` | How a plugin install is going | `operation_id`, from `plugin/install` |

The first reading can answer `{"status": "connecting"}`. Ask again a moment later.

You can set how long to wait, in seconds:

- `collect_for` is how long the last three collect. It is `5.0` if you leave it out and can be up to
  `UNRAID_SUBSCRIPTION_COLLECT_MAX_SECONDS`, which is 30 unless you change it.
- `timeout` is how long to wait for an answer. It is `10.0` if you leave it out and can be up to
  `UNRAID_SUBSCRIPTION_TIMEOUT_MAX_SECONDS`, which is 60 unless you change it.

Collecting stops early when there is enough:

- The number of events reaches `limit`, or `UNRAID_SUBSCRIPTION_COLLECT_MAX_EVENTS` (100) if that is lower.
- The size reaches `UNRAID_SUBSCRIPTION_COLLECT_MAX_BYTES` (1 MiB), or half of the largest answer the server may
  send if that is lower. That half is 20,000 bytes unless you change it.

The answer's `page` part says how many events you got (`returned`), how many there were (`total`) and whether some
were left out (`truncated`).

## `subscriptions`

For finding out why live readings don't come in. 2 subactions, both read-only.

| Subaction | What it does | Needs |
| --- | --- | --- |
| `diagnose` | Shows the state of every live reading, its last error and what to try | |
| `test_query` | Sends your own GraphQL subscription to Unraid and shows the answer | `subscription_query` |

```python
unraid(action="subscriptions", subaction="test_query", subscription_query="subscription { cpu { used idle system } }")
```

`test_query` takes one subscription with one field. Changes and normal queries are turned down. The fields it
allows are `array`, `arraySubscription`, `containerStats`, `cpu`, `displaySubscription`, `docker`,
`dockerContainerStats`, `memory`, `network`, `notificationsOverview`, `notificationsWarningsAndAlerts`,
`ownerSubscription`, `parityHistorySubscription`, `pluginInstallUpdates`, `serversSubscription`,
`systemMetricsCpu`, `systemMetricsCpuTelemetry`, `systemMetricsMemory`, `systemMetricsNetwork`,
`systemMetricsTemperature`, `upsUpdates` and `vm`. Your version of Unraid may not have all of them.

## `help`

`unraid(action="help")` gives the list of actions and subactions as Markdown text. It has no subaction.

## Risky subactions

26 subactions across 11 topics need `confirm=True`. Without it, nothing is sent to Unraid. The server asks you
through your app first. If the app can't show the question, the request stops with an error.

| Topic | Subaction | What can go wrong |
| --- | --- | --- |
| `array` | `stop_array` | Shares go away, and containers and VMs that use them can break. Stop those first |
| `array` | `remove_disk` | The disk leaves the array. Stop the array first |
| `array` | `clear_disk_stats` | The disk's counts are gone for good |
| `disk` | `flash_backup` | Overwrites what is at the destination |
| `docker` | `remove_container` | The container is gone, and its image if you ask for that |
| `docker` | `reset_template_mappings` | Containers lose the link to their templates |
| `docker` | `delete_entries` | Folders and entries on the Docker page are gone |
| `vm` | `force_stop` | Unsaved work in the VM can be lost |
| `vm` | `reset` | Unsaved work in the VM can be lost |
| `notification` | `delete` | The notification is gone for good |
| `notification` | `delete_archived` | The whole archive is gone for good |
| `key` | `delete` | Everything that uses the key stops working at once |
| `plugin` | `remove` | You have to install the plugin again to get it back |
| `plugin` | `install`, `install_language` | Runs a file from the web with full control of your server |
| `rclone` | `delete_remote` | Unraid forgets the location. What is stored there stays |
| `setting` | `configure_ups` | The old UPS settings are gone |
| `setting` | `update_ssh` | You can lock yourself out of the command line |
| `setting` | `update_system_time` | A wrong time can break secure connections and schedules |
| `connect` | `sign_in` | Registers the server with Unraid Connect |
| `connect` | `sign_out` | Unraid Connect can no longer reach the server |
| `connect` | `update_api_settings` | Can open your server to the internet |
| `connect` | `setup_remote_access` | Can open your server to the internet |
| `connect` | `enable_dynamic_remote_access` | Can open your server to the internet |
| `onboarding` | `reset` | The setup starts over |
| `onboarding` | `create_internal_boot_pool` | Formats disks and may restart the server |

[Risky actions](../DESTRUCTIVE_ACTIONS.md) says how to try them safely.

## Values you can send

| Name | Type | If you leave it out | Used by |
| --- | --- | --- | --- |
| `action` | text | You must set it | Everything |
| `subaction` | text | | Everything except `help` |
| `confirm` | true or false | `False` | Risky subactions |
| `limit` | number | `20` | Lists, and `live` subactions that collect |
| `offset` | number | `0` | `notification/list` |
| `device_id` | text | | `system/ups_device` |
| `disk_id` | text | | `array`, `disk` |
| `slot` | number | | `array/add_disk` |
| `correct` | true or false | | `array/parity_start` |
| `log_path` | text | | `disk/logs` |
| `tail_lines` | number | `100`, at most 10000 | `disk/logs`, `docker/logs` |
| `level` | text | No filter | `disk/logs`, `live/log_tail`. Keeps lines this serious or worse: `debug`, `info`, `notice`, `warning`, `error` or `critical` |
| `context` | number | `2` | With `level`: how many lines to keep around each match |
| `remote_name`, `source_path`, `destination_path` | text | | `disk/flash_backup` |
| `backup_options` | object | | `disk/flash_backup` |
| `container_id` | text | | `docker` |
| `container_ids` | list of text | | `docker/update_containers` |
| `with_image` | true or false | `False` | `docker/remove_container` |
| `autostart_entries` | list of objects | | `docker/update_autostart` |
| `organizer_input` | object | | `docker` folder subactions |
| `network_id` | text | | `docker/network_details` |
| `vm_id` | text | | `vm`, all except `list` |
| `notification_id` | text | | `notification/archive`, `mark_unread`, `delete` |
| `notification_ids` | list of text | | `notification/archive_many`, `unarchive_many` |
| `notification_type` | `UNREAD` or `ARCHIVE` | | `notification/delete` |
| `list_type` | `UNREAD` or `ARCHIVE` | `UNREAD` | `notification/list` |
| `importance` | `INFO`, `WARNING` or `ALERT` | | `notification` |
| `title`, `subject`, `description` | text | | `notification/create`, `notify_if_unique` |
| `key_id` | text | | `key` |
| `name` | text | | `key/create`, `key/update`, `rclone`, `setting/update_server_identity` |
| `roles` | list of text | | `key` |
| `permissions` | list of text | | `key/create`, `key/update` |
| `permissions_input` | list of objects | | `key/preview_permissions` |
| `names` | list of text | | `plugin/add`, `plugin/remove` |
| `bundled` | true or false | `False` | `plugin/add`, `plugin/remove` |
| `restart` | true or false | `True` | `plugin/add`, `plugin/remove` |
| `url` | text | | `plugin/install`, `plugin/install_language` |
| `plugin_name` | text | | `plugin/install` |
| `forced` | true or false | `False` | `plugin/install` |
| `operation_id` | text | | `plugin/install_operation`, `live/plugin_install_updates` |
| `provider_type` | text | | `rclone/config_form`, `rclone/create_remote` |
| `config_data` | object | | `rclone/create_remote` |
| `settings_input` | object | | `setting/update` |
| `ups_config` | object | | `setting/configure_ups` |
| `config_input` | object | | `setting/update_ssh`, `update_temperature`, `update_system_time` |
| `comment`, `sys_model` | text | | `setting/update_server_identity` |
| `connect_input` | object | | `connect` subactions that change something |
| `onboarding_input` | object | | `onboarding/set_override`, `create_internal_boot_pool` |
| `theme_name` | text | | `customization/set_theme` |
| `locale` | text | | `customization/set_locale` |
| `provider_id` | text | | `oidc/provider` |
| `token` | text | | `oidc/validate_session` |
| `path` | text | | `live/log_tail` |
| `collect_for` | seconds | `5.0` | `live` subactions that collect |
| `timeout` | seconds | `10.0` | `live` |
| `subscription_query` | text | | `subscriptions/test_query` |

## Secrets it leaves out

`system/server_details` leaves out the server's API key. `connect/status` leaves out the values of Connect
settings. `customization/details` leaves out activation codes.

## When a request fails

The answer says what went wrong:

- The action, the subaction or something it needs isn't right. The message names it.
- Your address or key is missing. The message says how to set them.
- Unraid didn't answer in time.
- Unraid turned the request down. The message passes on Unraid's reason.

## More

- [Risky actions](../DESTRUCTIVE_ACTIONS.md)
- [How the question before a risky action works](ELICITATION.md)
- [Live readings as resources](RESOURCES.md)
- [Settings](ENV.md)
