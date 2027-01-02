# Risky actions

26 of the `unraid` tool's 179 subactions, across 11 topics, can delete
something, stop something or cut off access. This page says what each can do and how to try it without harm.

## How they are guarded

A risky subaction runs only with `confirm=True`, or after you say yes in your app. Without either, nothing is sent
to Unraid.

`confirm=True` is the only thing between a request and your server, and your AI app can add it on its own. There is
no setting that turns risky actions off. To limit what can happen:

- Give the server an API key with only the permissions you need. Unraid turns down everything else.
- Have your app ask you before each use of this tool.
- If other people use your server, block `plugin/install` and `plugin/install_language` in front of it.

## The list

| Topic | Subaction | What it does | How to try it |
|---|---|---|---|
| `array` | `stop_array` | Stops the array. Shares go away, and containers and VMs that use them can break | Don't, unless every container and VM is stopped |
| `array` | `remove_disk` | Takes a disk out of the array. Stop the array first | Only with a disk you mean to remove |
| `array` | `clear_disk_stats` | Erases a disk's read and write counts for good | With [a disk's ID](#clear-a-disks-counts) |
| `disk` | `flash_backup` | Backs up the flash drive, and overwrites what is at the destination | With [a location made for the test](#back-up-the-flash-drive) |
| `docker` | `remove_container` | Removes a container, and its image if you ask for that | With [a container you don't need](#remove-a-container) |
| `docker` | `reset_template_mappings` | Forgets which template belongs to which container, for all of them | Don't |
| `docker` | `delete_entries` | Deletes folders or entries from the Docker page, not the containers | With a folder made for the test |
| `vm` | `force_stop` | Cuts a VM's power. Unsaved work can be lost and files can be damaged | With [a test VM](#stop-or-reset-a-vm) |
| `vm` | `reset` | Restarts a VM the hard way, with the same dangers | With [a test VM](#stop-or-reset-a-vm) |
| `notification` | `delete` | Deletes a notification for good | With [a notification made for the test](#delete-a-notification) |
| `notification` | `delete_archived` | Deletes **all** archived notifications for good | On a test server, if you care about the archive |
| `key` | `delete` | Deletes an API key. Everything that uses it stops working at once | With [a key made for the test](#delete-an-api-key) |
| `plugin` | `remove` | Uninstalls a plugin. To get it back you have to install it again | Only with a plugin you mean to remove |
| `plugin` | `install` | Downloads a file and runs it with full control of your server | Only on a test server. See [below](#installing-a-plugin-is-the-riskiest) |
| `plugin` | `install_language` | The same, for a language pack | Only on a test server |
| `rclone` | `delete_remote` | Removes a backup location from Unraid. What is stored there stays | With [a location made for the test](#remove-a-backup-location) |
| `setting` | `configure_ups` | Replaces the UPS settings. Wrong ones can stop a safe shutdown in a power cut | By [sending the current settings back](#settings) |
| `setting` | `update_ssh` | Changes SSH. You can lock yourself out of the command line | By [sending the current settings back](#settings) |
| `setting` | `update_system_time` | Changes the clock. A wrong time breaks secure connections, schedules and the order of logs | Don't, unless you mean to |
| `connect` | `sign_in` | Signs the server in to Unraid Connect | Only on a test server |
| `connect` | `sign_out` | Signs the server out of Unraid Connect | Only on a test server |
| `connect` | `update_api_settings` | Changes Connect settings, including whether the internet can reach your server | Only on a test server |
| `connect` | `setup_remote_access` | Sets up remote access. Can open your server to the internet | Only on a test server |
| `connect` | `enable_dynamic_remote_access` | Turns remote access on or off for an address | Only on a test server |
| `onboarding` | `reset` | Starts Unraid's first setup over | Don't |
| `onboarding` | `create_internal_boot_pool` | **Formats disks** and may restart the server | Only when you set up a new server and mean to |

Other changes aren't on this list and run right away, such as restarting or updating containers, starting the array
and changing general settings.

## Installing a plugin is the riskiest

`plugin/install` and `plugin/install_language` make your Unraid server **download a file from a web address and run it
as root**, which means with full control of everything.

Besides asking, the server turns down addresses that:

- don't start with `http://` or `https://`
- have no host name
- point into your own network or to the server itself, such as `http://169.254.169.254/`

That check helps, but it isn't full protection. Your Unraid server looks the address up again when it downloads the
file, and by then it can lead somewhere else. And nothing checks what the file does.

**If several people use your server, block both subactions in front of it.** Don't rely on the question and the
address check alone.

## Try them safely

These use [mcporter](https://www.npmjs.com/package/mcporter), a command-line tool for MCP. Run them from `unraid-py/`,
with your address and key [in a file](../README.md#keep-your-settings-in-a-file). Define this helper first:

```bash
u() {
  UNRAID_MCP_TRANSPORT=stdio npx -y mcporter call \
    --stdio "uv run unraid-mcp-server" --tool unraid --args "$1" --output json
}
```

These steps change your real Unraid server.

### Clear a disk's counts

```bash
# Find the disk's ID
u '{"action":"disk","subaction":"disks"}'

u '{"action":"array","subaction":"clear_disk_stats","disk_id":"<DISK_ID>","confirm":true}'
```

### Remove a disk

Stop the array first. Only older Unraid APIs can do this.

```bash
u '{"action":"array","subaction":"remove_disk","disk_id":"<DISK_ID>","confirm":true}'
```

### Stop or reset a VM

In Unraid, make a small VM with "mcp-test" in its name, such as Alpine Linux with 512 MB of memory and no disk. Start
it, then:

```bash
VM=$(u '{"action":"vm","subaction":"list"}' | python3 -c "
import json, sys
vms = json.load(sys.stdin)['result']['vms']
print(next(v['id'] for v in vms if 'mcp-test' in v['name']))")

u "{\"action\":\"vm\",\"subaction\":\"force_stop\",\"vm_id\":\"$VM\",\"confirm\":true}"

# It should be stopped now
u "{\"action\":\"vm\",\"subaction\":\"details\",\"vm_id\":\"$VM\"}"
```

For a reset, use `"subaction":"reset"`.

### Delete a notification

```bash
u '{"action":"notification","subaction":"create","title":"mcp-test-delete","subject":"safe to delete","description":"A test","importance":"INFO"}'

# The ID in that answer isn't the one Unraid saves, so look it up
ID=$(u '{"action":"notification","subaction":"list","list_type":"UNREAD"}' | python3 -c "
import json, sys
found = json.load(sys.stdin)['result']['notifications']
print(next(n['id'] for n in reversed(found) if n['title'] == 'mcp-test-delete'))")

u "{\"action\":\"notification\",\"subaction\":\"delete\",\"notification_id\":\"$ID\",\"notification_type\":\"UNREAD\",\"confirm\":true}"
```

List them again to check that it is gone.

### Delete all archived notifications

This deletes **every** archived notification, not only test ones:

```bash
u '{"action":"notification","subaction":"delete_archived","confirm":true}'
```

### Delete an API key

```bash
# Key names can't have hyphens
KEY=$(u '{"action":"key","subaction":"create","name":"mcp test key","roles":["VIEWER"]}' | python3 -c "
import json, sys
print(json.load(sys.stdin)['result']['key']['id'])")

u "{\"action\":\"key\",\"subaction\":\"delete\",\"key_id\":\"$KEY\",\"confirm\":true}"

# It should be gone from the list
u '{"action":"key","subaction":"list"}'
```

### Remove a backup location

```bash
u '{"action":"rclone","subaction":"create_remote","name":"mcp-test-remote","provider_type":"local","config_data":{"root":"/tmp"}}'
u '{"action":"rclone","subaction":"delete_remote","name":"mcp-test-remote","confirm":true}'

# It should be gone from the list
u '{"action":"rclone","subaction":"list_remotes"}'
```

### Back up the flash drive

Make a location only for this test, such as `mcp-test-remote` above. **Never use the destination of your real flash
backup**, because this overwrites it.

```bash
u '{"action":"disk","subaction":"flash_backup","remote_name":"mcp-test-remote","source_path":"/boot","destination_path":"/flash-backup-test","confirm":true}'
```

### Remove a container

```bash
u '{"action":"docker","subaction":"remove_container","container_id":"<NAME_OR_FULL_ID>","confirm":true}'
```

### Settings

Read the settings you have now, save them, and send the same values back. Nothing should change. For a UPS, they come
from `system/ups_config`.

## How the tests check this

The tests never touch a server. They check that:

- every risky subaction stops with an error without `confirm=True`, and with `confirm=False`
- nothing is sent to Unraid when it stops (`TestNoGraphQLCallsWhenUnconfirmed`)
- other subactions never ask for `confirm` (`TestNonDestructiveActionsNeverRequireConfirm`)
- the list in the code matches the one in `tests/safety/test_destructive_guards.py`

```bash
uv run pytest tests/safety/ -v
```

No test reads this page. When you add a risky subaction, change `KNOWN_DESTRUCTIVE` in that test, the set in the topic's
own file (such as `_ARRAY_DESTRUCTIVE`) and this page.

`tests/mcporter/test-destructive.sh` runs some of the steps above for you. It only shows what it would do unless you add
`--confirm`.
