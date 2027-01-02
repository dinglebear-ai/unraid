use serde_json::{Value, json};

use crate::config::McpProjectionMode;

use super::{
    action_params::{
        enabled_actions_for_parameter, required_parameter_names, visible_parameter_names,
    },
    elicitation::DESTRUCTIVE_ACTIONS,
    host_actions::{HOST_ACTIONS_THAT_CHANGE, is_host_action},
    server_selection::LOCAL_ACTIONS,
};

/// Canonical specification for one `unraid` tool action.
///
/// This is the SINGLE source of truth for the set of valid actions and their
/// scope requirements. Everything else — the JSON Schema enum, the error-message
/// action list, and the MCP scope gating — is derived from [`ACTIONS`]. To add
/// or remove an action, edit this slice only.
pub(super) struct ActionSpec {
    /// The action name as passed in the `action` argument.
    pub name: &'static str,
    /// The OAuth/JWT scope this action requires.
    pub scope: Scope,
}

/// Scope an action requires. `unraid:admin` satisfies `unraid:read`, so a
/// read-scoped token cannot reach a [`Scope::Write`] (mutating) action.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Scope {
    /// No scope required (the `help` meta action).
    None,
    /// `unraid:read` — every data *query* action, plus `status`.
    Read,
    /// `unraid:admin` — mutating actions that change server state.
    Write,
    /// `unraid:host` — actions the host helper runs on the box itself. No other
    /// scope implies it, `unraid:admin` included.
    Host,
}

/// The canonical action list. Order is preserved in the JSON Schema enum and the
/// error-message list, so it doubles as the documented action ordering.
pub(super) const ACTIONS: &[ActionSpec] = &[
    ActionSpec {
        name: "health_check",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "upgrade_check",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "metric_history",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "config_changes",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "app_search",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "array",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "disks",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "docker",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "docker_logs",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "vms",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "server",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "info",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "shares",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "notifications",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "log_files",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "log_file",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "services",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "network",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "ups",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "ups_config",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "metrics",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "plugins",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "parity_history",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "vars",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "registration",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "flash",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "rclone",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "remote_access",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "connect",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "online",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "system_time",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "installed_unraid_plugins",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "is_sso_enabled",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "public_oidc_providers",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "oidc_providers",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "oidc_configuration",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "api_keys",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "api_key_possible_roles",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "api_key_possible_permissions",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "get_available_auth_actions",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "get_api_key_creation_form_schema",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "config",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "settings",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "display",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "customization",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "internal_boot_context",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "me",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "owner",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "servers",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "is_fresh_install",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "public_theme",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "network_interfaces",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "time_zone_options",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "assignable_disks",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "plugin_install_operations",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "cloud",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "api_key",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "disk",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "oidc_provider",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "ups_device_by_id",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "plugin_install_operation",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "validate_oidc_session",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "get_permissions_for_roles",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "preview_effective_permissions",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "recalculate_overview",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "delete_archived_notifications",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "archive_notification",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "create_notification",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "vm_start",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "vm_stop",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "vm_pause",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "vm_resume",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "vm_force_stop",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "vm_reboot",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "vm_reset",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "docker_start",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "docker_stop",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "docker_restart",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "docker_pause",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "docker_unpause",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "docker_update_container",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "docker_remove_container",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "docker_update_containers",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "docker_update_all_containers",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "docker_create_folder",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "docker_create_folder_with_items",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "docker_set_folder_children",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "docker_delete_entries",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "docker_move_entries_to_folder",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "docker_move_items_to_position",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "docker_rename_folder",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "docker_update_view_preferences",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "docker_update_autostart_configuration",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "refresh_docker_digests",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "reset_docker_template_mappings",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "sync_docker_template_paths",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "customization_set_locale",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "customization_set_theme",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "array_set_state",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "array_add_disk_to_array",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "array_remove_disk_from_array",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "array_mount_array_disk",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "array_unmount_array_disk",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "array_clear_array_disk_statistics",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "parity_check_start",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "parity_check_pause",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "parity_check_resume",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "parity_check_cancel",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "api_key_create",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "api_key_add_role",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "api_key_remove_role",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "api_key_delete",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "api_key_update",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "rclone_create_r_clone_remote",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "rclone_delete_r_clone_remote",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "unraid_plugins_install_plugin",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "unraid_plugins_install_language",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "onboarding_complete_onboarding",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "onboarding_reset_onboarding",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "onboarding_bypass_onboarding",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "onboarding_clear_onboarding_override",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "onboarding_close_onboarding",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "onboarding_open_onboarding",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "onboarding_resume_onboarding",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "onboarding_refresh_internal_boot_context",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "onboarding_set_onboarding_override",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "onboarding_create_internal_boot_pool",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "archive_notifications",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "unarchive_notifications",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "unread_notification",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "archive_all",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "unarchive_all",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "update_server_identity",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "configure_ups",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "update_system_time",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "update_temperature_config",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "add_plugin",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "remove_plugin",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "connect_sign_out",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "connect_sign_in",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "setup_remote_access",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "enable_dynamic_remote_access",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "update_api_settings",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "update_settings",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "update_ssh_settings",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "initiate_flash_backup",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "notify_if_unique",
        scope: Scope::Write,
    },
    ActionSpec {
        name: "disk_usage",
        scope: Scope::Host,
    },
    ActionSpec {
        name: "disk_usage_result",
        scope: Scope::Host,
    },
    ActionSpec {
        name: "disk_usage_cancel",
        scope: Scope::Host,
    },
    ActionSpec {
        name: "security_check",
        scope: Scope::Host,
    },
    ActionSpec {
        name: "mover_status",
        scope: Scope::Host,
    },
    ActionSpec {
        name: "mover_start",
        scope: Scope::Host,
    },
    ActionSpec {
        name: "mover_stop",
        scope: Scope::Host,
    },
    ActionSpec {
        name: "smart_report",
        scope: Scope::Host,
    },
    ActionSpec {
        name: "smart_test",
        scope: Scope::Host,
    },
    ActionSpec {
        name: "smart_test_stop",
        scope: Scope::Host,
    },
    ActionSpec {
        name: "snapshot_list",
        scope: Scope::Host,
    },
    ActionSpec {
        name: "snapshot_take",
        scope: Scope::Host,
    },
    ActionSpec {
        name: "snapshot_delete",
        scope: Scope::Host,
    },
    ActionSpec {
        name: "app_backups",
        scope: Scope::Host,
    },
    ActionSpec {
        name: "app_backup",
        scope: Scope::Host,
    },
    ActionSpec {
        name: "app_backup_check",
        scope: Scope::Host,
    },
    ActionSpec {
        name: "app_restore",
        scope: Scope::Host,
    },
    ActionSpec {
        name: "task_status",
        scope: Scope::Host,
    },
    ActionSpec {
        name: "task_cancel",
        scope: Scope::Host,
    },
    ActionSpec {
        name: "cleanup_find",
        scope: Scope::Host,
    },
    ActionSpec {
        name: "cleanup_set_aside",
        scope: Scope::Host,
    },
    ActionSpec {
        name: "cleanup_put_back",
        scope: Scope::Host,
    },
    ActionSpec {
        name: "cleanup_delete",
        scope: Scope::Host,
    },
    ActionSpec {
        name: "script_list",
        scope: Scope::Host,
    },
    ActionSpec {
        name: "script_run",
        scope: Scope::Host,
    },
    ActionSpec {
        name: "script_log",
        scope: Scope::Host,
    },
    ActionSpec {
        name: "share_create",
        scope: Scope::Host,
    },
    ActionSpec {
        name: "servers_configured",
        scope: Scope::Read,
    },
    ActionSpec {
        name: "status",
        scope: Scope::Read,
    },
    // `help` is the only action that requires no scope.
    ActionSpec {
        name: "help",
        scope: Scope::None,
    },
];

/// Read actions that ask Unraid for more than one GraphQL query. They have their own tests.
const NOT_ONE_QUERY: &[&str] = &[
    "health_check",
    "upgrade_check",
    "metric_history",
    "config_changes",
];

/// The upstream-GraphQL-backed data actions (every read-only action that is one
/// query, so not the local ones or [`NOT_ONE_QUERY`]). Re-exported so
/// the scenario + schema-contract integration tests cover every action
/// automatically — adding an entry to `ACTIONS` is enough.
pub fn data_action_names() -> Vec<&'static str> {
    ACTIONS
        .iter()
        .filter(|a| a.scope == Scope::Read)
        .filter(|a| !LOCAL_ACTIONS.contains(&a.name) && !NOT_ONE_QUERY.contains(&a.name))
        .map(|a| a.name)
        .collect()
}

/// Every canonical action name, in declaration order — the full unfiltered
/// action enum. Re-exported so integration tests can pin the default
/// (no-policy) MCP surface against the canonical list.
pub fn all_action_names() -> Vec<&'static str> {
    ACTIONS.iter().map(|a| a.name).collect()
}

/// The mutating (write-scoped) actions. Re-exported for the same reason as
/// [`data_action_names`] — so the contract/scenario tests cover mutations too.
pub fn write_action_names() -> Vec<&'static str> {
    ACTIONS
        .iter()
        .filter(|a| a.scope == Scope::Write)
        .map(|a| a.name)
        .collect()
}

/// The actions the host helper runs. A client sees them only while it can use
/// them, so they are absent from the surface a plain install offers.
pub fn host_action_names() -> Vec<&'static str> {
    ACTIONS
        .iter()
        .filter(|a| a.scope == Scope::Host)
        .map(|a| a.name)
        .collect()
}

pub(super) fn legacy_tool_definitions(action_names: &[&str]) -> Vec<Value> {
    let help_hint = if action_names.contains(&"help") {
        " Use action=help for documentation."
    } else {
        ""
    };
    let host_hint = if action_names.iter().any(|name| is_host_action(name)) {
        " Host helper actions, such as disk_usage, need unraid:host."
    } else {
        ""
    };
    let description = format!(
        "Query and manage the Unraid server via its GraphQL API. Read actions need scope \
         unraid:read; mutating actions need unraid:admin.{host_hint}{help_hint}"
    );
    let visible_parameters = visible_parameter_names(action_names);
    let mut properties = json!({
                "action": {
                    "type": "string",
                    "description": "Operation to perform.",
                    "enum": action_names
                },
                "id": {
                    "type": "string",
                    "description": "Container ID (docker_logs) or UPS ID (ups_device)."
                },
                "query": {
                    "type": "string",
                    "description": "Words to look for in app names and descriptions (app_search)."
                },
                "kind": {
                    "type": "string",
                    "enum": ["docker", "plugin"],
                    "description": "Only Docker apps or only plugins (app_search)."
                },
                "path": {
                    "type": "string",
                    "description": "Log file path — required for action=log_file."
                },
                "lines": {
                    "type": "integer",
                    "description": "Number of lines to read (log_file)."
                },
                "start_line": {
                    "type": "integer",
                    "description": "Starting line number, 1-indexed (log_file)."
                },
                "tail": {
                    "type": "integer",
                    "description": "Number of log lines to return (docker_logs, default 100)."
                },
                "limit": {
                    "type": "integer",
                    "description": "Max items to return for list actions (default 50, max 200)."
                },
                "offset": {
                    "type": "integer",
                    "description": "Zero-based offset for pagination of list actions (default 0)."
                },
                "state": {
                    "type": "string",
                    "description": "Filter docker containers by state substring (e.g. \"running\", \"stopped\")."
                },
                "name": {
                    "type": "string",
                    "description": "Filter shares or plugins by name substring (case-insensitive); also folder name (docker_create_folder/docker_create_folder_with_items)."
                },
                "token": {
                    "type": "string",
                    "description": "Session token — required for action=validate_oidc_session."
                },
                "roles": {
                    "type": "array",
                    "items": { "type": "string" },
                    "description": "Role names — required for action=get_permissions_for_roles, optional filter for action=preview_effective_permissions."
                },
                "title": { "type": "string", "description": "Notification title (create_notification)." },
                "subject": { "type": "string", "description": "Notification subject (create_notification)." },
                "description": { "type": "string", "description": "Notification body (create_notification)." },
                "importance": { "type": "string", "enum": ["ALERT", "INFO", "WARNING"], "description": "Notification importance (create_notification)." },
                "link": { "type": "string", "description": "Optional notification link (create_notification)." },
                "desired_state": { "type": "string", "enum": ["START", "STOP"], "description": "Array target state (array_set_state)." },
                "decryption_password": { "type": "string", "description": "Optional password to unlock encrypted array disks when starting the array (array_set_state)." },
                "decryption_keyfile": { "type": "string", "description": "Optional keyfile contents (data URL or raw base64) to unlock encrypted array disks when starting the array (array_set_state)." },
                "slot": { "type": "integer", "description": "Array disk slot (array_add/remove_disk_from_array)." },
                "correct": { "type": "boolean", "description": "Whether the parity check should write corrections (parity_check_start)." },
                "with_image": { "type": "boolean", "description": "Also remove the image (docker_remove_container)." },
                "ids": { "type": "array", "items": { "type": "string" }, "description": "Container IDs (docker_update_containers) / API key IDs (api_key_delete)." },
                "api_key_id": { "type": "string", "description": "API key ID (api_key_add_role/remove_role)." },
                "role": { "type": "string", "description": "Role name (api_key_add_role/remove_role)." },
                "permissions": { "type": "array", "items": { "type": "object", "properties": {"resource": {"type": "string"}, "actions": {"type": "array", "items": {"type": "string"}}}, "required": ["resource"] }, "description": "Permissions [{resource, actions}] (api_key_create/update, preview_effective_permissions)." },
                "overwrite": { "type": "boolean", "description": "Overwrite existing key (api_key_create)." },
                "url": { "type": "string", "description": "Plugin .plg URL (unraid_plugins_install_*)." },
                "forced": { "type": "boolean", "description": "Force install (unraid_plugins_install_*)." },
                "type": { "type": "string", "description": "RClone remote type (rclone_create_r_clone_remote)." },
                "parameters": { "type": "object", "description": "RClone remote parameters JSON (rclone_create_r_clone_remote)." },
                "comment": { "type": "string", "description": "Server comment (update_server_identity)." },
                "sys_model": { "type": "string", "description": "Server model (update_server_identity)." },
                "config": { "type": "object", "description": "UPS config object (configure_ups)." },
                "input": { "type": "object", "description": "Input object for update_system_time / update_temperature_config / add_plugin / remove_plugin / update_settings / onboarding_set_onboarding_override." },
                "parent_id": { "type": "string", "description": "Parent folder ID, or omit for root (docker_create_folder, docker_create_folder_with_items)." },
                "children_ids": { "type": "array", "items": { "type": "string" }, "description": "Child entry IDs (docker_create_folder, docker_set_folder_children)." },
                "entry_ids": { "type": "array", "items": { "type": "string" }, "description": "Docker organizer entry IDs to delete (docker_delete_entries)." },
                "source_entry_ids": { "type": "array", "items": { "type": "string" }, "description": "Docker organizer entry IDs to move (docker_create_folder_with_items, docker_move_entries_to_folder, docker_move_items_to_position)." },
                "destination_folder_id": { "type": "string", "description": "Destination folder ID (docker_move_entries_to_folder, docker_move_items_to_position)." },
                "position": { "type": "number", "description": "Sort position (docker_create_folder_with_items, docker_move_items_to_position)." },
                "folder_id": { "type": "string", "description": "Folder ID, or omit for root (docker_set_folder_children, docker_rename_folder)." },
                "new_name": { "type": "string", "description": "New folder name (docker_rename_folder)." },
                "view_id": { "type": "string", "description": "Organizer view ID, default \"default\" (docker_update_view_preferences)." },
                "prefs": { "type": "object", "description": "Organizer view preferences JSON (docker_update_view_preferences)." },
                "entries": { "type": "array", "items": { "type": "object", "properties": {"id": {"type": "string"}, "auto_start": {"type": "boolean"}, "wait": {"type": ["integer", "null"]}}, "required": ["id", "auto_start"] }, "description": "Autostart entries [{id, auto_start, wait}] (docker_update_autostart_configuration)." },
                "persist_user_preferences": { "type": "boolean", "description": "Persist as user preference (docker_update_autostart_configuration)." },
                "locale": { "type": "string", "description": "Locale code (customization_set_locale)." },
                "theme": { "type": "string", "enum": ["azure", "black", "gray", "white"], "description": "Theme name (customization_set_theme)." },
                "api_key": { "type": "string", "description": "Connect API key (connect_sign_in)." },
                "user_info": { "type": "object", "description": "Connect user info {preferred_username, email, avatar} (connect_sign_in)." },
                "access_type": { "type": "string", "description": "WAN access type: DISABLED/DYNAMIC/STATIC/UPNP (setup_remote_access, update_api_settings)." },
                "forward_type": { "type": "string", "description": "WAN forward type: STATIC/UPNP (setup_remote_access, update_api_settings)." },
                "port": { "type": "integer", "description": "Port number (setup_remote_access, update_api_settings, update_ssh_settings)." },
                "access_url": { "type": "object", "description": "AccessUrl object {type, name, ipv4, ipv6} (enable_dynamic_remote_access)." },
                "enabled": { "type": "boolean", "description": "Enable/disable flag (enable_dynamic_remote_access, update_ssh_settings)." },
                "remote_name": { "type": "string", "description": "RClone remote name to back up to (initiate_flash_backup)." },
                "source_path": { "type": "string", "description": "Backup source path (initiate_flash_backup)." },
                "destination_path": { "type": "string", "description": "Backup destination path on the remote (initiate_flash_backup)." },
                "options": { "type": "object", "description": "Extra backup options, e.g. --dry-run/--transfers (initiate_flash_backup)." },
                "pool_name": { "type": "string", "description": "Pool name (onboarding_create_internal_boot_pool)." },
                "devices": { "type": "array", "items": { "type": "string" }, "description": "Device paths (onboarding_create_internal_boot_pool)." },
                "boot_size_mib": { "type": "integer", "description": "Boot partition size in MiB (onboarding_create_internal_boot_pool)." },
                "update_bios": { "type": "boolean", "description": "Whether to update BIOS boot order (onboarding_create_internal_boot_pool)." },
                "reboot": { "type": "boolean", "description": "Whether to reboot after creating the pool (onboarding_create_internal_boot_pool)." },
                "shares": { "type": "array", "items": { "type": "string" }, "description": "Share names, or omit for all (disk_usage)." },
                "disks": { "type": "array", "items": { "type": "string" }, "description": "Array disk and pool names, or omit for all (disk_usage)." },
                "wake_disks": { "type": "boolean", "description": "Also read sleeping disks, which wakes them (disk_usage)." },
                "max_minutes": { "type": "integer", "description": "Stop the scan after this long, 1-240, default 30 (disk_usage)." },
                "dry_run": { "type": "boolean", "description": "Only say what would be read or stopped (disk_usage, app_backup)." },
                "share": { "type": "string", "description": "A share's name: the one to show (disk_usage_result) or to work on (snapshot_*)." },
                "depth": { "type": "integer", "description": "Folder levels to show, 1-3, default 2 (disk_usage_result)." },
                "metric": { "type": "string", "description": "Start of a series name: cpu_percent, memory_percent, temp_c:<disk>, free_bytes:<disk> or errors:<disk>. Omit for all (metric_history)." },
                "hours": { "type": "integer", "minimum": 1, "maximum": 4320, "description": "How far back, default 24 (metric_history)." },
                "days": { "type": "integer", "minimum": 1, "maximum": 365, "description": "How far back, default 7 (config_changes)." },
                "disk": { "type": "string", "description": "A disk or pool by Unraid's name for it, such as disk1 or cache (smart_*, snapshot_*)." },
                "long": { "type": "boolean", "description": "Test the whole surface, which takes hours, not two minutes (smart_test)." },
                "wake_disk": { "type": "boolean", "description": "Go on if the disk is asleep, which wakes it (smart_report, smart_test)." },
                "app": { "type": "string", "description": "A Docker app's name (app_backup)." },
                "backup": { "type": "string", "description": "A backup's name from app_backups (app_backup_check, app_restore)." },
                "folder": { "type": "string", "description": "The name of an unused folder from cleanup_find (cleanup_set_aside)." },
                "set_aside": { "type": "string", "description": "The name that cleanup_find shows under set_aside (cleanup_put_back, cleanup_delete)." },
                "script_name": { "type": "string", "description": "A script's name from script_list (script_run, script_log)." },
                "new_share": { "type": "string", "description": "The name for a new share (share_create)." },
                "snapshot": { "type": "string", "description": "A snapshot's name from snapshot_list (snapshot_delete)." },
                "version": { "type": "string", "description": "Unraid release to compare with, or omit for the newest (upgrade_check)." }
    })
    .as_object()
    .expect("tool properties must be a JSON object")
    .clone();
    properties.retain(|name, _| name == "action" || visible_parameters.contains(name.as_str()));
    for (name, schema) in &mut properties {
        if name == "action" {
            continue;
        }
        let actions = enabled_actions_for_parameter(action_names, name);
        debug_assert!(
            !actions.is_empty(),
            "visible parameter without an enabled action: {name}"
        );
        if let Some(schema) = schema.as_object_mut() {
            schema.insert(
                "description".to_string(),
                Value::String(format!(
                    "Parameter for enabled action(s): {}.",
                    actions.join(", ")
                )),
            );
        }
    }

    vec![json!({
        "name": "unraid",
        "description": description,
        "outputSchema": super::output::output_schema(action_names),
        "inputSchema": {
            "type": "object",
            "properties": properties,
            "required": ["action"]
        }
    })]
}

pub(super) const ATOMIC_TOOL_PREFIX: &str = "unraid_";

pub(super) fn atomic_tool_name(action: &str) -> String {
    format!("{ATOMIC_TOOL_PREFIX}{action}")
}

pub(super) fn atomic_action_from_tool_name(tool_name: &str) -> Option<&'static str> {
    let action = tool_name.strip_prefix(ATOMIC_TOOL_PREFIX)?;
    ACTIONS
        .iter()
        .find(|spec| spec.name == action)
        .map(|spec| spec.name)
}

fn atomic_tool_definitions(action_names: &[&str]) -> Vec<Value> {
    action_names
        .iter()
        .map(|action| {
            let mut legacy = legacy_tool_definitions(&[*action])
                .into_iter()
                .next()
                .expect("single-action legacy schema");
            let input = legacy
                .get_mut("inputSchema")
                .and_then(Value::as_object_mut)
                .expect("legacy input schema");
            let properties = input
                .get_mut("properties")
                .and_then(Value::as_object_mut)
                .expect("legacy properties");
            properties.remove("action");

            input.insert(
                "required".to_string(),
                json!(required_parameter_names(action)),
            );
            input.insert("additionalProperties".to_string(), Value::Bool(false));

            let spec = ACTIONS
                .iter()
                .find(|spec| spec.name == *action)
                .expect("enabled action must be canonical");
            let scope = match spec.scope {
                Scope::None => "no OAuth scope",
                Scope::Read => "scope unraid:read",
                Scope::Write => "scope unraid:admin",
                Scope::Host => "scope unraid:host",
            };
            let read_only =
                spec.scope != Scope::Write && !HOST_ACTIONS_THAT_CHANGE.contains(action);
            let destructive = DESTRUCTIVE_ACTIONS.contains(action);

            json!({
                "name": atomic_tool_name(action),
                "description": format!(
                    "Run the Unraid {action} action. Requires {scope}. Atomic projection of unraid(action={action:?})."
                ),
                "inputSchema": input,
                "outputSchema": super::output::output_schema(&[action]),
                "annotations": {
                    "title": format!("Unraid: {action}"),
                    "readOnlyHint": read_only,
                    "destructiveHint": destructive,
                    "idempotentHint": idempotent_hint(spec),
                    "openWorldHint": matches!(*action, "app_search" | "upgrade_check")
                }
            })
        })
        .collect()
}

pub(super) fn projected_tool_definitions(
    action_names: &[&str],
    projection: McpProjectionMode,
) -> Vec<Value> {
    if action_names.is_empty() {
        return Vec::new();
    }

    match projection {
        McpProjectionMode::Legacy => legacy_tool_definitions(action_names),
        McpProjectionMode::Atomic => atomic_tool_definitions(action_names),
        McpProjectionMode::Both => {
            let mut tools = legacy_tool_definitions(action_names);
            tools.extend(atomic_tool_definitions(action_names));
            tools
        }
    }
}

/// Write actions whose repeated invocation with identical arguments does not
/// introduce additional state changes. The complementary non-idempotent set
/// below is exhaustive for write-scoped actions and pinned by tests.
const IDEMPOTENT_WRITE_ACTIONS: &[&str] = &[
    "delete_archived_notifications",
    "archive_notification",
    "vm_start",
    "vm_stop",
    "vm_pause",
    "vm_resume",
    "vm_force_stop",
    "docker_start",
    "docker_stop",
    "docker_pause",
    "docker_unpause",
    "docker_remove_container",
    "docker_set_folder_children",
    "docker_delete_entries",
    "docker_move_entries_to_folder",
    "docker_move_items_to_position",
    "docker_rename_folder",
    "docker_update_view_preferences",
    "docker_update_autostart_configuration",
    "reset_docker_template_mappings",
    "sync_docker_template_paths",
    "customization_set_locale",
    "customization_set_theme",
    "array_set_state",
    "array_add_disk_to_array",
    "array_remove_disk_from_array",
    "array_mount_array_disk",
    "array_unmount_array_disk",
    "parity_check_pause",
    "parity_check_resume",
    "parity_check_cancel",
    "api_key_add_role",
    "api_key_remove_role",
    "api_key_delete",
    "api_key_update",
    "rclone_delete_r_clone_remote",
    "onboarding_complete_onboarding",
    "onboarding_reset_onboarding",
    "onboarding_bypass_onboarding",
    "onboarding_clear_onboarding_override",
    "onboarding_close_onboarding",
    "onboarding_open_onboarding",
    "onboarding_resume_onboarding",
    "onboarding_set_onboarding_override",
    "archive_notifications",
    "unarchive_notifications",
    "unread_notification",
    "archive_all",
    "unarchive_all",
    "update_server_identity",
    "configure_ups",
    "update_system_time",
    "update_temperature_config",
    "remove_plugin",
    "connect_sign_out",
    "setup_remote_access",
    "enable_dynamic_remote_access",
    "update_api_settings",
    "update_settings",
    "update_ssh_settings",
    "notify_if_unique",
];

const NON_IDEMPOTENT_WRITE_ACTIONS: &[&str] = &[
    "recalculate_overview",
    "create_notification",
    "vm_reboot",
    "vm_reset",
    "docker_restart",
    "docker_update_container",
    "docker_update_containers",
    "docker_update_all_containers",
    "docker_create_folder",
    "docker_create_folder_with_items",
    "refresh_docker_digests",
    "array_clear_array_disk_statistics",
    "parity_check_start",
    "api_key_create",
    "rclone_create_r_clone_remote",
    "unraid_plugins_install_plugin",
    "unraid_plugins_install_language",
    "onboarding_refresh_internal_boot_context",
    "onboarding_create_internal_boot_pool",
    "add_plugin",
    "connect_sign_in",
    "initiate_flash_backup",
];

/// Host actions that do their work again when they are asked again.
const NON_IDEMPOTENT_HOST_ACTIONS: &[&str] = &[
    "app_backup",
    "app_restore",
    "mover_start",
    "script_run",
    "smart_test",
    "snapshot_take",
];

fn idempotent_hint(spec: &ActionSpec) -> bool {
    match spec.scope {
        Scope::None | Scope::Read => true,
        Scope::Host => !NON_IDEMPOTENT_HOST_ACTIONS.contains(&spec.name),
        Scope::Write => {
            if IDEMPOTENT_WRITE_ACTIONS.contains(&spec.name) {
                true
            } else {
                debug_assert!(
                    NON_IDEMPOTENT_WRITE_ACTIONS.contains(&spec.name),
                    "unclassified write action: {}",
                    spec.name
                );
                false
            }
        }
    }
}

/// Compatibility helper for legacy-only callers and tests.
#[cfg(test)]
pub(super) fn tool_definitions(action_names: &[&str]) -> Vec<Value> {
    legacy_tool_definitions(action_names)
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::mcp::action_params::{ACTION_PARAMETERS, REQUIRED_ACTION_PARAMETERS};

    fn schema_property_names(action_names: &[&str]) -> HashSet<String> {
        tool_definitions(action_names)[0]["inputSchema"]["properties"]
            .as_object()
            .expect("schema properties must be an object")
            .keys()
            .cloned()
            .collect()
    }

    /// `help` is the only unscoped action; query actions are read-scoped,
    /// mutating actions are write-scoped and host helper actions host-scoped. Guards against silently flipping scope.
    #[test]
    fn only_help_is_unscoped() {
        for spec in ACTIONS {
            match spec.name {
                "help" => assert!(spec.scope == Scope::None, "help must be unscoped"),
                _ => assert!(spec.scope != Scope::None, "{} must need a scope", spec.name),
            }
        }
    }

    /// The generated schema enum must agree with the canonical specs in the
    /// same order.
    #[test]
    fn schema_enum_matches_canonical() {
        let derived: Vec<&str> = ACTIONS.iter().map(|a| a.name).collect();
        let definitions = tool_definitions(&derived);
        assert_eq!(
            definitions[0]["inputSchema"]["properties"]["action"]["enum"],
            json!(derived)
        );
    }

    #[test]
    fn restricted_schema_exposes_only_enabled_action_parameters() {
        assert_eq!(
            schema_property_names(&["status", "help"]),
            HashSet::from(["action".to_string()])
        );
        assert_eq!(
            schema_property_names(&["docker_logs", "status"]),
            HashSet::from(["action".to_string(), "id".to_string(), "tail".to_string()])
        );

        let schema = tool_definitions(&["vm_reset"]);
        let description = schema[0]["inputSchema"]["properties"]["id"]["description"]
            .as_str()
            .unwrap();
        assert!(description.contains("vm_reset"));
        assert!(!description.contains("docker_logs"));
        assert!(!description.contains("ups_device"));
    }

    #[test]
    fn every_single_action_schema_is_minimal_and_action_specific() {
        for spec in ACTIONS {
            let schema = tool_definitions(&[spec.name]);
            let properties = schema[0]["inputSchema"]["properties"].as_object().unwrap();
            let mut expected = HashSet::from(["action".to_string()]);
            if let Some((_, parameters)) = ACTION_PARAMETERS
                .iter()
                .find(|(action, _)| *action == spec.name)
            {
                expected.extend(parameters.iter().map(|parameter| (*parameter).to_string()));
            }
            assert_eq!(
                properties.keys().cloned().collect::<HashSet<_>>(),
                expected,
                "schema property leak for action {}",
                spec.name
            );
            for (name, property) in properties {
                if name == "action" {
                    continue;
                }
                let expected_description =
                    format!("Parameter for enabled action(s): {}.", spec.name);
                assert_eq!(
                    property["description"].as_str(),
                    Some(expected_description.as_str()),
                    "description leak for {}.{name}",
                    spec.name
                );
            }
        }
    }

    #[test]
    fn parameter_catalog_matches_full_schema_property_catalog() {
        let action_names: Vec<&str> = ACTIONS.iter().map(|spec| spec.name).collect();
        let mut schema_parameters = schema_property_names(&action_names);
        schema_parameters.remove("action");
        let catalog_parameters: HashSet<String> = ACTION_PARAMETERS
            .iter()
            .flat_map(|(_, parameters)| parameters.iter().copied())
            .map(str::to_string)
            .collect();
        assert_eq!(schema_parameters, catalog_parameters);
    }

    #[test]
    fn schema_description_only_recommends_enabled_help() {
        let with_help = tool_definitions(&["status", "help"]);
        assert!(
            with_help[0]["description"]
                .as_str()
                .unwrap()
                .contains("action=help")
        );

        let without_help = tool_definitions(&["status"]);
        assert!(
            !without_help[0]["description"]
                .as_str()
                .unwrap()
                .contains("action=help")
        );
    }

    #[test]
    fn atomic_projection_has_one_unique_tool_per_enabled_action() {
        let enabled = ["docker_logs", "status", "help"];
        let tools = projected_tool_definitions(&enabled, McpProjectionMode::Atomic);
        assert_eq!(tools.len(), enabled.len());
        let names = tools
            .iter()
            .map(|tool| tool["name"].as_str().unwrap())
            .collect::<HashSet<_>>();
        assert_eq!(names.len(), enabled.len());
        assert!(names.contains("unraid_docker_logs"));
        assert!(names.contains("unraid_status"));
        assert!(names.contains("unraid_help"));
        assert!(!names.contains("unraid"));
    }

    #[test]
    fn both_projection_keeps_legacy_and_adds_atomic_tools() {
        let enabled = ["status", "help"];
        let tools = projected_tool_definitions(&enabled, McpProjectionMode::Both);
        assert_eq!(tools.len(), 3);
        assert_eq!(tools[0]["name"], "unraid");
        assert_eq!(tools[1]["name"], "unraid_status");
        assert_eq!(tools[2]["name"], "unraid_help");
    }

    #[test]
    fn atomic_schemas_are_minimal_and_required_fields_are_exact() {
        for spec in ACTIONS {
            let tool = projected_tool_definitions(&[spec.name], McpProjectionMode::Atomic)
                .pop()
                .unwrap();
            let properties = tool["inputSchema"]["properties"].as_object().unwrap();
            assert!(!properties.contains_key("action"));
            let expected: HashSet<String> = ACTION_PARAMETERS
                .iter()
                .find(|(action, _)| *action == spec.name)
                .map(|(_, params)| params.iter().map(|p| (*p).to_string()).collect())
                .unwrap_or_default();
            assert_eq!(
                properties.keys().cloned().collect::<HashSet<_>>(),
                expected,
                "atomic schema property drift for {}",
                spec.name
            );
            let expected_required = REQUIRED_ACTION_PARAMETERS
                .iter()
                .find(|(action, _)| *action == spec.name)
                .map(|(_, params)| json!(params))
                .unwrap_or_else(|| json!([]));
            assert_eq!(
                tool["inputSchema"]["required"], expected_required,
                "atomic required-field drift for {}",
                spec.name
            );
            assert_eq!(tool["inputSchema"]["additionalProperties"], false);
        }
    }

    #[test]
    fn atomic_names_round_trip_to_canonical_actions() {
        for spec in ACTIONS {
            let name = atomic_tool_name(spec.name);
            assert_eq!(atomic_action_from_tool_name(&name), Some(spec.name));
        }
        assert_eq!(atomic_action_from_tool_name("unraid_not_real"), None);
        assert_eq!(atomic_action_from_tool_name("status"), None);
    }

    #[test]
    fn atomic_annotations_follow_scope_and_elicitation_metadata() {
        for spec in ACTIONS {
            let tool = projected_tool_definitions(&[spec.name], McpProjectionMode::Atomic)
                .pop()
                .unwrap();
            assert_eq!(
                tool["annotations"]["readOnlyHint"],
                json!(spec.scope != Scope::Write && !HOST_ACTIONS_THAT_CHANGE.contains(&spec.name)),
                "{} readOnlyHint",
                spec.name
            );
            assert_eq!(
                tool["annotations"]["destructiveHint"],
                json!(DESTRUCTIVE_ACTIONS.contains(&spec.name)),
                "{} destructiveHint",
                spec.name
            );
            assert_eq!(
                tool["annotations"]["idempotentHint"],
                json!(idempotent_hint(spec)),
                "{} idempotentHint",
                spec.name
            );
        }
    }

    #[test]
    fn every_write_action_has_explicit_idempotency_classification() {
        let idempotent = IDEMPOTENT_WRITE_ACTIONS
            .iter()
            .copied()
            .collect::<HashSet<_>>();
        let non_idempotent = NON_IDEMPOTENT_WRITE_ACTIONS
            .iter()
            .copied()
            .collect::<HashSet<_>>();

        assert!(
            idempotent.is_disjoint(&non_idempotent),
            "write idempotency sets must not overlap"
        );

        let classified = idempotent
            .union(&non_idempotent)
            .copied()
            .collect::<HashSet<_>>();
        let writes = ACTIONS
            .iter()
            .filter(|spec| spec.scope == Scope::Write)
            .map(|spec| spec.name)
            .collect::<HashSet<_>>();
        assert_eq!(classified, writes, "every write action must be classified");
    }

    #[test]
    fn host_actions_that_repeat_their_work_say_so() {
        let hint = |name: &str| {
            let spec = ACTIONS.iter().find(|spec| spec.name == name);
            idempotent_hint(spec.expect(name))
        };
        for name in NON_IDEMPOTENT_HOST_ACTIONS {
            assert!(!hint(name), "{name}");
        }
        for name in ["security_check", "mover_stop", "snapshot_delete"] {
            assert!(hint(name), "{name}");
        }
    }

    /// help must be present in the canonical list (it is reachable with no scope).
    #[test]
    fn help_is_present() {
        assert!(ACTIONS.iter().any(|a| a.name == "help"));
    }
}
