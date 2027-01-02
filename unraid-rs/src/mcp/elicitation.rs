use std::{
    collections::HashMap,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    time::{Duration, Instant},
};

use rmcp::{
    ErrorData, Peer, RoleServer,
    model::{
        ClientCapabilities, ElicitRequest, ElicitRequestParams, ElicitResult, ElicitationAction,
        ElicitationSchema, InputRequest, InputRequests, InputRequiredResult, InputResponses,
        ProtocolVersion,
    },
    service::{ElicitationError, ElicitationMode, RequestContext},
};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;

use super::{
    confirmation_details::confirmation_details, confirmation_names::confirmation_names,
    server_selection::ServerContext,
};

/// Actions that need the user's explicit approval.
///
/// This is deliberately narrower than the write-scoped action set. Ordinary state
/// changes remain directly callable; only actions with destructive or
/// security-boundary impact require an MCP elicitation round trip.
pub(super) const DESTRUCTIVE_ACTIONS: &[&str] = &[
    "add_plugin",
    "api_key_add_role",
    "api_key_create",
    "api_key_delete",
    "api_key_update",
    "array_remove_disk_from_array",
    "array_set_state",
    "configure_ups",
    "connect_sign_in",
    "connect_sign_out",
    "delete_archived_notifications",
    "docker_delete_entries",
    "docker_remove_container",
    "enable_dynamic_remote_access",
    "app_backup",
    "app_restore",
    "cleanup_set_aside",
    "cleanup_put_back",
    "cleanup_delete",
    "script_run",
    "share_create",
    "initiate_flash_backup",
    "mover_start",
    "mover_stop",
    "onboarding_create_internal_boot_pool",
    "onboarding_reset_onboarding",
    "remove_plugin",
    "reset_docker_template_mappings",
    "rclone_delete_r_clone_remote",
    "setup_remote_access",
    "smart_test",
    "snapshot_delete",
    "unraid_plugins_install_language",
    "unraid_plugins_install_plugin",
    "update_api_settings",
    "update_server_identity",
    "update_settings",
    "update_ssh_settings",
    "update_system_time",
    "vm_force_stop",
    "vm_reset",
    "vm_stop",
];

#[derive(Debug, Deserialize, JsonSchema)]
struct DestructiveConfirmation {
    /// Check the box to confirm and proceed.
    confirmed: bool,
}

rmcp::elicit_safe!(DestructiveConfirmation);

fn string_arg<'a>(args: &'a Value, key: &str) -> Option<&'a str> {
    args.get(key).and_then(Value::as_str)
}

/// Return an elicitation description when this concrete request is destructive.
///
/// It says what the action does. The form lists the arguments separately, so no
/// argument is repeated here.
///
/// array_set_state is conditional: starting the array is an ordinary write,
/// while stopping it is destructive and therefore elicits.
pub(super) fn destructive_action_description(action: &str, args: &Value) -> Option<String> {
    if !DESTRUCTIVE_ACTIONS.contains(&action) {
        return None;
    }

    let description = match action {
        "vm_force_stop" => "Force stop a VM. Unsaved data may be lost.".to_string(),
        "vm_stop" => {
            "Shut down a VM. Unraid asks its guest first, then cuts the power if it is still running after about 10 seconds. Unsaved data may be lost."
                .to_string()
        }
        "app_backup" if args.get("dry_run").and_then(Value::as_bool) != Some(true) => {
            "Back up an app's data. The app is stopped until its data is packed, and then started again.".to_string()
        }
        "app_restore" => {
            "Replace an app's data with the data from a backup. The app is stopped meanwhile, which can take long if its folder is a ZFS dataset. Its data of today is kept.".to_string()
        }
        "app_backup" => return None,
        "cleanup_set_aside" => {
            "Move a folder out of the apps' data. Nothing is deleted, and it can be put back.".to_string()
        }
        "cleanup_put_back" => {
            "Move a folder that was set aside back into the apps' data. An empty folder of that name there is replaced.".to_string()
        }
        "cleanup_delete" => {
            "Delete a folder that was set aside. Its files are gone for good.".to_string()
        }
        "script_run" => {
            "Run one of this box's user scripts as root. What it does is up to the script.".to_string()
        }
        "share_create" => {
            "Make a new share with Unraid's default settings. Unraid chooses the disk or pool its files go on.".to_string()
        }
        "mover_start" => {
            "Start the mover. It moves files between pools and the array as the shares are set up, which can take hours and slow down apps."
                .to_string()
        }
        "mover_stop" => "Stop the mover. Files it hasn't moved stay where they are.".to_string(),
        "smart_test" if args.get("long").and_then(Value::as_bool) == Some(true) => {
            "Start a long self-test on a disk. It takes hours, and the disk may be slower meanwhile."
                .to_string()
        }
        "smart_test" => return None,
        "snapshot_delete" => {
            "Delete a snapshot. Files that are only in it are gone for good.".to_string()
        }
        "vm_reset" => "Hard reset a VM. Unsaved data may be lost.".to_string(),
        "docker_remove_container" => {
            let image = args
                .get("with_image")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            format!(
                "Remove a container{}. This cannot be undone.",
                if image { " and its image" } else { "" }
            )
        }
        "reset_docker_template_mappings" => {
            "Reset all Docker template path mappings to defaults. Custom path overrides will be lost."
                .to_string()
        }
        "docker_delete_entries" => {
            "Delete the specified Docker organizer entries from the layout.".to_string()
        }
        "array_set_state"
            if string_arg(args, "desired_state")
                .is_some_and(|state| state.eq_ignore_ascii_case("STOP")) =>
        {
            "Stop the Unraid array. Running containers and VMs may lose access to array shares."
                .to_string()
        }
        "array_set_state" => return None,
        "array_remove_disk_from_array" => {
            "Remove a disk from the array. Unraid removes whatever disk is in the given slot, whichever ID is sent. The array must be stopped first."
                .to_string()
        }
        "add_plugin" => {
            "Install Unraid API plugins. Their code runs on the server with the API's full access."
                .to_string()
        }
        "api_key_add_role" => {
            "Give an API key another role. Every client using that key gains the access.".to_string()
        }
        "api_key_create" => {
            let overwrite = args.get("overwrite").and_then(Value::as_bool);
            format!(
                "Create an Unraid API key with the roles and permissions below. The key's secret is returned once, to the client that asked.{}",
                if overwrite.unwrap_or(false) {
                    " If a key with this name exists, its access is replaced instead."
                } else {
                    " If a key with this name exists, nothing is created or changed."
                }
            )
        }
        "api_key_update" => {
            "Change an API key. New roles and permissions apply at once to every client using it."
                .to_string()
        }
        "update_settings" => {
            "Change Unraid API settings, which can include sign-in and remote access.".to_string()
        }
        "api_key_delete" => {
            "Delete the selected API key(s). Clients using them will immediately lose access."
                .to_string()
        }
        "rclone_delete_r_clone_remote" => {
            "Delete an rclone remote. This cannot be undone.".to_string()
        }
        "unraid_plugins_install_plugin" => {
            "Install a caller-supplied .plg file. The Unraid host will fetch and run it as root."
                .to_string()
        }
        "unraid_plugins_install_language" => {
            "Install a caller-supplied language .plg file. The Unraid host will fetch and run it as root."
                .to_string()
        }
        "remove_plugin" => {
            "Remove the selected Unraid API plugin configuration. Reinstallation may be required to restore it."
                .to_string()
        }
        "onboarding_reset_onboarding" => {
            "Reset the server's onboarding state and re-trigger the first-boot setup flow."
                .to_string()
        }
        "onboarding_create_internal_boot_pool" => {
            "Create an internal boot pool. This formats the specified devices and may reboot the server."
                .to_string()
        }
        "delete_archived_notifications" => {
            "Delete all archived notifications permanently. This cannot be undone.".to_string()
        }
        "configure_ups" => {
            "Overwrite the current UPS monitoring and daemon configuration.".to_string()
        }
        "update_server_identity" => {
            "Change the server's name, comment or model. Unraid restarts its services to apply it: if the array is running, every container and VM stops, and only those set to autostart come back."
                .to_string()
        }
        "update_ssh_settings" => {
            "Update the SSH daemon settings. Disabling SSH or changing its port can cut off remote shell access."
                .to_string()
        }
        "update_system_time" => {
            "Update system time or NTP configuration. Clock changes can disrupt TLS and time-sensitive services."
                .to_string()
        }
        "connect_sign_in" => {
            "Sign this server in to Unraid Connect, registering it with the cloud service and enabling remote management."
                .to_string()
        }
        "connect_sign_out" => {
            "Sign this server out of Unraid Connect. Connect-based remote access will stop working."
                .to_string()
        }
        "update_api_settings" => {
            "Change the Unraid Connect remote-access configuration, affecting internet reachability."
                .to_string()
        }
        "setup_remote_access" => {
            "Reconfigure Unraid Connect remote access. This can expose the server through UPnP or port forwarding."
                .to_string()
        }
        "enable_dynamic_remote_access" => {
            "Change dynamic remote access for Unraid Connect, altering how the server is reachable remotely."
                .to_string()
        }
        "initiate_flash_backup" => {
            "Start a flash-drive backup. Existing data at the configured backup destination may be overwritten."
                .to_string()
        }
        _ => return None,
    };
    Some(description)
}

/// Key of the single confirmation form inside `inputRequests`/`inputResponses`.
const CONFIRMATION_INPUT: &str = "confirmation";
/// How long a person has to answer a confirmation before it is asked again, and
/// how long an answered one is remembered.
const CONFIRMATION_TTL: Duration = Duration::from_secs(15 * 60);
/// Upper bound on confirmations remembered per caller. A caller's own oldest is
/// dropped to make room, so nobody can push out another caller's prompt.
const MAX_CONFIRMATIONS_PER_CALLER: usize = 64;

/// One `tools/call` as the caller made it. A confirmation approves exactly this.
#[derive(Clone, Copy)]
pub(super) struct GuardedCall<'a> {
    /// Authenticated subject, or `None` when auth is not mounted.
    pub principal: Option<&'a str>,
    pub tool_name: &'a str,
    pub action: &'a str,
    /// Name of the Unraid server the call goes to, if it has one.
    pub server: Option<&'a str>,
    pub arguments: &'a Value,
}

/// Outcome of the destructive-action gate.
#[derive(Debug)]
pub(super) enum Confirmation {
    /// Not destructive, or approved by the user: dispatch it.
    Proceed,
    /// Ask the client to show the form and retry the call with the answer.
    InputRequired(InputRequiredResult),
    /// Not approved. The message is safe to return to the agent.
    Refused(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ConfirmationState {
    /// The form is out and has not been answered.
    Waiting,
    /// Approved and handed to the dispatcher. The outcome may not have reached
    /// the client.
    Approved,
    /// Used without an approval.
    Closed,
}

/// What looking up a `requestState` found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Lookup {
    Valid,
    /// Expired, dropped, or issued before a restart: nothing was approved.
    Unknown,
}

#[derive(Debug)]
struct PendingConfirmation {
    state: ConfirmationState,
    created_at: Instant,
    principal: Option<String>,
    tool_name: String,
    server: Option<String>,
    arguments: Value,
}

impl PendingConfirmation {
    fn matches(&self, call: GuardedCall<'_>) -> bool {
        self.principal.as_deref() == call.principal
            && self.tool_name == call.tool_name
            && self.server.as_deref() == call.server
            && self.arguments == *call.arguments
    }
}

/// Confirmations that were asked for and not answered yet.
///
/// Protocol `2026-07-28` has no server-to-client requests, so the approval comes
/// back as a second, independent `tools/call`. The server remembers what it asked
/// about and hands out a random single-use handle as `requestState`; nothing the
/// client echoes back is trusted beyond looking that handle up. Clones share the
/// same storage because the HTTP transport builds one handler per request.
#[derive(Clone, Debug, Default)]
pub(super) struct PendingConfirmations {
    entries: Arc<Mutex<HashMap<String, PendingConfirmation>>>,
}

impl PendingConfirmations {
    fn lock(&self) -> MutexGuard<'_, HashMap<String, PendingConfirmation>> {
        // Every critical section leaves the map valid, so a poisoned lock is usable.
        self.entries.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn insert(&self, call: GuardedCall<'_>, now: Instant) -> Result<String, ErrorData> {
        let handle = random_handle()?;
        let mut entries = self.lock();
        entries.retain(|_, entry| !is_expired(entry, now));
        let own = |entry: &PendingConfirmation| entry.principal.as_deref() == call.principal;
        if entries.values().filter(|entry| own(entry)).count() >= MAX_CONFIRMATIONS_PER_CALLER {
            let oldest = entries
                .iter()
                .filter(|(_, entry)| own(entry))
                .min_by_key(|(_, entry)| entry.created_at)
                .map(|(handle, _)| handle.clone());
            if let Some(oldest) = oldest {
                entries.remove(&oldest);
            }
        }
        entries.insert(
            handle.clone(),
            PendingConfirmation {
                state: ConfirmationState::Waiting,
                created_at: now,
                principal: call.principal.map(str::to_owned),
                tool_name: call.tool_name.to_owned(),
                server: call.server.map(str::to_owned),
                arguments: call.arguments.clone(),
            },
        );
        Ok(handle)
    }

    /// Look a handle up and mark it used, so one approval can never run two
    /// actions. Using it for a different call spends it as well.
    fn take(
        &self,
        handle: &str,
        call: GuardedCall<'_>,
        approved: bool,
        now: Instant,
    ) -> Result<Lookup, ErrorData> {
        let mut entries = self.lock();
        let Some(entry) = entries
            .get_mut(handle)
            .filter(|entry| !is_expired(entry, now))
        else {
            return Ok(Lookup::Unknown);
        };
        let previous = entry.state;
        if !entry.matches(call) {
            if previous == ConfirmationState::Waiting {
                entry.state = ConfirmationState::Closed;
            }
            return Err(ErrorData::invalid_params(
                "requestState was issued for a different call, so nothing ran. Call the action again without it to ask for confirmation.",
                None,
            ));
        }
        match previous {
            ConfirmationState::Waiting => {
                entry.state = if approved {
                    ConfirmationState::Approved
                } else {
                    ConfirmationState::Closed
                };
                Ok(Lookup::Valid)
            }
            ConfirmationState::Approved => Err(ErrorData::invalid_params(
                "requestState was already used: this call was approved and may have run. Check the current state before calling the action again.",
                None,
            )),
            ConfirmationState::Closed => Err(ErrorData::invalid_params(
                "requestState was already used without an approval, so nothing ran. Call the action again without it to ask for confirmation.",
                None,
            )),
        }
    }

    /// Whether this exact call was approved recently. The caller may have lost the
    /// response and be about to run the action a second time.
    fn recently_approved(&self, call: GuardedCall<'_>, now: Instant) -> bool {
        self.lock().values().any(|entry| {
            entry.state == ConfirmationState::Approved
                && !is_expired(entry, now)
                && entry.matches(call)
        })
    }

    /// Settle the answer that came with a call, if it came with one. `None` means
    /// the form still has to be shown.
    fn settle(
        &self,
        call: GuardedCall<'_>,
        capabilities: Option<&ClientCapabilities>,
        request_state: Option<&str>,
        input_responses: Option<&InputResponses>,
        now: Instant,
    ) -> Result<Option<Confirmation>, ErrorData> {
        if !supports_form_elicitation(capabilities) {
            return Ok(Some(Confirmation::Refused(unsupported_message(
                call.action,
            ))));
        }
        match (request_state, input_responses) {
            (None, Some(_)) => {
                return Err(ErrorData::invalid_params(
                    "inputResponses requires the requestState from the preceding input_required result",
                    None,
                ));
            }
            (Some(handle), responses) => {
                let answer = responses
                    .and_then(|responses| responses.get(CONFIRMATION_INPUT))
                    .map(|answer| judge_answer(call.action, answer));
                let approved = matches!(answer, Some(Confirmation::Proceed));
                let lookup = self.take(handle, call, approved, now)?;
                if let (Lookup::Valid, Some(answer)) = (lookup, answer) {
                    if approved {
                        tracing::info!(
                            action = call.action,
                            "destructive action approved via MCP elicitation"
                        );
                    }
                    return Ok(Some(answer));
                }
                // Not answered, or answered too late to trust: ask again.
            }
            (None, None) => {}
        }
        Ok(None)
    }

    /// Show the form through the multi round trip used from protocol `2026-07-28` on.
    fn ask(
        &self,
        call: GuardedCall<'_>,
        description: &str,
        now: Instant,
    ) -> Result<Confirmation, ErrorData> {
        let requested_schema =
            ElicitationSchema::from_type::<DestructiveConfirmation>().map_err(|error| {
                ErrorData::internal_error(format!("confirmation schema error: {error}"), None)
            })?;
        let mut message = confirmation_message(call.action, call.server, description);
        if self.recently_approved(call, now) {
            message.push_str(
                "\n\nYou approved this same call in the last 15 minutes, so it may already have run.",
            );
        }
        let form = ElicitRequest::new(ElicitRequestParams::FormElicitationParams {
            meta: None,
            message,
            requested_schema,
        });
        let requests = InputRequests::from([(
            CONFIRMATION_INPUT.to_owned(),
            InputRequest::Elicitation(form),
        )]);
        let handle = self.insert(call, now)?;
        Ok(Confirmation::InputRequired(InputRequiredResult::new(
            Some(requests),
            Some(handle),
        )))
    }
}

fn is_expired(entry: &PendingConfirmation, now: Instant) -> bool {
    now.saturating_duration_since(entry.created_at) >= CONFIRMATION_TTL
}

fn random_handle() -> Result<String, ErrorData> {
    let mut bytes = [0_u8; 32];
    getrandom::fill(&mut bytes).map_err(|error| {
        ErrorData::internal_error(format!("could not create a confirmation: {error}"), None)
    })?;
    Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}

/// An `elicitation` capability naming neither mode means form support.
fn supports_form_elicitation(capabilities: Option<&ClientCapabilities>) -> bool {
    capabilities
        .and_then(|capabilities| capabilities.elicitation.as_ref())
        .is_some_and(|elicitation| elicitation.form.is_some() || elicitation.url.is_none())
}

fn judge_answer(action: &str, answer: &Value) -> Confirmation {
    let Ok(answer) = serde_json::from_value::<ElicitResult>(answer.clone()) else {
        return Confirmation::Refused(unconfirmed_message(action));
    };
    match answer.action {
        ElicitationAction::Accept => {
            let confirmed = answer
                .content
                .and_then(|content| serde_json::from_value::<DestructiveConfirmation>(content).ok())
                .is_some_and(|content| content.confirmed);
            if confirmed {
                Confirmation::Proceed
            } else {
                Confirmation::Refused(unconfirmed_message(action))
            }
        }
        ElicitationAction::Decline => Confirmation::Refused(declined_message(action)),
        ElicitationAction::Cancel => Confirmation::Refused(cancelled_message(action)),
        // Only an explicit accept may approve; unknown future answers refuse.
        _ => Confirmation::Refused(unconfirmed_message(action)),
    }
}

fn confirmation_message(action: &str, server: Option<&str>, description: &str) -> String {
    let on_server = server
        .map(|name| format!("\nOn server: {name}"))
        .unwrap_or_default();
    format!(
        "Confirm destructive Unraid action: {action}{on_server}\n\n{description}\n\nCheck the confirmation box to proceed."
    )
}

fn unconfirmed_message(action: &str) -> String {
    format!("Action '{action}' was not confirmed through MCP elicitation.")
}

fn declined_message(action: &str) -> String {
    format!("Action '{action}' was declined by the user.")
}

fn cancelled_message(action: &str) -> String {
    format!("Action '{action}' was cancelled by the user.")
}

fn unsupported_message(action: &str) -> String {
    format!(
        "Action '{action}' requires MCP form elicitation, but the connected client did not advertise support for it."
    )
}

/// Older protocols lose the client's capabilities on the stateless HTTP transport,
/// so the server cannot tell a missing capability from a missing connection.
fn unsupported_legacy_message(action: &str) -> String {
    format!(
        "Action '{action}' requires MCP form elicitation, which this connection cannot provide. Over HTTP the client must use MCP protocol 2026-07-28 or later and support form elicitation. Over stdio an older client works too, if it supports form elicitation."
    )
}

/// Require explicit user approval for destructive calls.
///
/// There is no tool argument bypass. If the client does not advertise form
/// elicitation, the user declines/cancels, or the response is malformed, the
/// destructive operation does not reach the Unraid API.
///
/// The answer comes from the client. MCP gives the server no way to check that a
/// person gave it, so this guards a client that shows the form, not one that
/// answers it by itself.
///
/// Clients on protocol `2026-07-28` or later get an `input_required` result and
/// retry the call with the answer. Older clients are asked with a server-sent
/// elicitation request, which needs a connection that stays open (stdio).
pub(super) async fn require_destructive_confirmation(
    pending: &PendingConfirmations,
    server: Option<ServerContext<'_>>,
    context: &RequestContext<RoleServer>,
    call: GuardedCall<'_>,
    request_state: Option<&str>,
    input_responses: Option<&InputResponses>,
) -> Result<Confirmation, ErrorData> {
    let Some(description) = destructive_action_description(call.action, call.arguments) else {
        return Ok(Confirmation::Proceed);
    };
    let Some(server) = server else {
        return Err(ErrorData::internal_error(
            format!(
                "action={} has no server to run on, so nothing ran.",
                call.action
            ),
            None,
        ));
    };
    let details = confirmation_details(call.action, call.arguments)?;

    let multi_round_trip = context
        .protocol_version()
        .is_some_and(|version| version >= ProtocolVersion::V_2026_07_28);
    if multi_round_trip {
        let settled = pending.settle(
            call,
            context.client_capabilities().as_ref(),
            request_state,
            input_responses,
            Instant::now(),
        )?;
        if let Some(outcome) = settled {
            return Ok(outcome);
        }
    } else if !context
        .peer
        .supported_elicitation_modes()
        .contains(&ElicitationMode::Form)
    {
        return Ok(Confirmation::Refused(unsupported_legacy_message(
            call.action,
        )));
    }

    let names = confirmation_names(server, call.action, call.arguments).await;
    let mut description = description;
    for (heading, lines) in [("It affects:", names), ("It will run with:", details)] {
        if !lines.is_empty() {
            description.push_str(&format!("\n\n{heading}{lines}"));
        }
    }
    if multi_round_trip {
        return pending.ask(call, &description, Instant::now());
    }
    Ok(elicit_from_peer(&context.peer, call, &description).await)
}

async fn elicit_from_peer(
    peer: &Peer<RoleServer>,
    call: GuardedCall<'_>,
    description: &str,
) -> Confirmation {
    let action = call.action;
    let message = confirmation_message(action, call.server, description);
    let refusal = match peer.elicit::<DestructiveConfirmation>(message).await {
        Ok(Some(response)) if response.confirmed => {
            tracing::info!(action, "destructive action approved via MCP elicitation");
            return Confirmation::Proceed;
        }
        Ok(Some(_)) | Ok(None) => unconfirmed_message(action),
        Err(ElicitationError::UserDeclined) => declined_message(action),
        Err(ElicitationError::UserCancelled) => cancelled_message(action),
        Err(ElicitationError::CapabilityNotSupported) => unsupported_legacy_message(action),
        Err(error) => {
            format!("Action '{action}' could not obtain MCP elicitation approval: {error}")
        }
    };
    Confirmation::Refused(refusal)
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use serde_json::json;

    use super::*;
    use crate::mcp::{
        host_actions::HOST_ACTIONS_THAT_CHANGE,
        schemas::{ACTIONS, Scope},
    };

    #[test]
    fn destructive_registry_is_unique_and_only_has_changes() {
        let unique: HashSet<_> = DESTRUCTIVE_ACTIONS.iter().copied().collect();
        assert_eq!(unique.len(), DESTRUCTIVE_ACTIONS.len());

        for action in DESTRUCTIVE_ACTIONS {
            let spec = ACTIONS
                .iter()
                .find(|candidate| candidate.name == *action)
                .unwrap_or_else(|| panic!("destructive action {action} is not registered"));
            assert!(
                spec.scope == Scope::Write || HOST_ACTIONS_THAT_CHANGE.contains(action),
                "{action} must be known to change something"
            );
        }
    }

    #[test]
    fn array_stop_elicits_but_start_does_not() {
        assert!(
            destructive_action_description("array_set_state", &json!({"desired_state": "STOP"}))
                .is_some()
        );
        assert!(
            destructive_action_description("array_set_state", &json!({"desired_state": "START"}))
                .is_none()
        );
    }

    #[test]
    fn ordinary_mutations_do_not_elicit() {
        assert!(destructive_action_description("vm_pause", &json!({"id": "vm-1"})).is_none());
        assert!(destructive_action_description("docker_restart", &json!({"id": "c-1"})).is_none());
        assert!(destructive_action_description("api_key_remove_role", &json!({})).is_none());
        assert!(destructive_action_description("smart_test", &json!({"disk": "disk1"})).is_none());
        assert!(destructive_action_description("snapshot_take", &json!({})).is_none());
    }

    #[test]
    fn every_static_destructive_action_has_a_prompt() {
        for action in DESTRUCTIVE_ACTIONS {
            let args = match *action {
                "array_set_state" => json!({"desired_state": "STOP"}),
                "smart_test" => json!({"long": true}),
                _ => json!({}),
            };
            assert!(
                destructive_action_description(action, &args).is_some(),
                "{action} has no elicitation description"
            );
        }
    }

    // ── multi round-trip confirmations (protocol 2026-07-28) ─────────────────

    fn call<'a>(principal: Option<&'a str>, arguments: &'a Value) -> GuardedCall<'a> {
        GuardedCall {
            principal,
            tool_name: "unraid",
            action: "vm_reset",
            server: None,
            arguments,
        }
    }

    fn form_client() -> ClientCapabilities {
        serde_json::from_value(json!({"elicitation": {"form": {}}})).unwrap()
    }

    fn answer(value: Value) -> InputResponses {
        InputResponses::from([(CONFIRMATION_INPUT.to_owned(), value)])
    }

    fn accept() -> InputResponses {
        answer(json!({"action": "accept", "content": {"confirmed": true}}))
    }

    impl PendingConfirmations {
        fn confirm(
            &self,
            call: GuardedCall<'_>,
            description: &str,
            capabilities: Option<&ClientCapabilities>,
            request_state: Option<&str>,
            input_responses: Option<&InputResponses>,
            now: Instant,
        ) -> Result<Confirmation, ErrorData> {
            match self.settle(call, capabilities, request_state, input_responses, now)? {
                Some(outcome) => Ok(outcome),
                None => self.ask(call, description, now),
            }
        }
    }

    fn ask(pending: &PendingConfirmations, call: GuardedCall<'_>, now: Instant) -> String {
        match pending
            .confirm(call, "Reset it.", Some(&form_client()), None, None, now)
            .unwrap()
        {
            Confirmation::InputRequired(result) => result.request_state.unwrap(),
            other => panic!("expected input_required, got {other:?}"),
        }
    }

    fn reply(
        pending: &PendingConfirmations,
        call: GuardedCall<'_>,
        handle: &str,
        responses: Option<&InputResponses>,
        now: Instant,
    ) -> Result<Confirmation, ErrorData> {
        pending.confirm(
            call,
            "Reset it.",
            Some(&form_client()),
            Some(handle),
            responses,
            now,
        )
    }

    #[test]
    fn approval_runs_the_call_once() {
        let pending = PendingConfirmations::default();
        let args = json!({"action": "vm_reset", "id": "vm-1"});
        let now = Instant::now();
        let handle = ask(&pending, call(Some("jacob"), &args), now);

        let first = reply(
            &pending,
            call(Some("jacob"), &args),
            &handle,
            Some(&accept()),
            now,
        );
        assert!(matches!(first, Ok(Confirmation::Proceed)));
        assert!(
            reply(
                &pending,
                call(Some("jacob"), &args),
                &handle,
                Some(&accept()),
                now
            )
            .is_err(),
            "a spent handle must not approve a second call"
        );
    }

    #[test]
    fn approval_is_bound_to_the_caller_tool_and_arguments() {
        let args = json!({"action": "vm_reset", "id": "vm-1"});
        let other_args = json!({"action": "vm_reset", "id": "vm-2"});
        let asked = call(Some("jacob"), &args);
        for attempt in [
            call(Some("someone-else"), &args),
            call(None, &args),
            call(Some("jacob"), &other_args),
            GuardedCall {
                tool_name: "unraid_vm_reset",
                ..asked
            },
        ] {
            let pending = PendingConfirmations::default();
            let now = Instant::now();
            let handle = ask(&pending, asked, now);
            assert!(reply(&pending, attempt, &handle, Some(&accept()), now).is_err());
            assert!(
                reply(&pending, asked, &handle, Some(&accept()), now).is_err(),
                "a mismatched attempt must spend the handle"
            );
        }
    }

    #[test]
    fn approval_expires() {
        let pending = PendingConfirmations::default();
        let args = json!({"action": "vm_reset", "id": "vm-1"});
        let asked = call(None, &args);
        let now = Instant::now();
        let handle = ask(&pending, asked, now);
        let late = now + CONFIRMATION_TTL;
        assert!(
            matches!(
                reply(&pending, asked, &handle, Some(&accept()), late),
                Ok(Confirmation::InputRequired(_))
            ),
            "a late approval must be asked for again, not run"
        );
    }

    #[test]
    fn anything_but_an_explicit_yes_is_refused() {
        let args = json!({"action": "vm_reset", "id": "vm-1"});
        let asked = call(None, &args);
        for value in [
            json!({"action": "decline"}),
            json!({"action": "cancel"}),
            json!({"action": "accept"}),
            json!({"action": "accept", "content": {"confirmed": false}}),
            json!({"action": "accept", "content": {"confirmed": "true"}}),
            json!("yes"),
        ] {
            let pending = PendingConfirmations::default();
            let now = Instant::now();
            let handle = ask(&pending, asked, now);
            let outcome = reply(&pending, asked, &handle, Some(&answer(value.clone())), now);
            assert!(
                matches!(outcome, Ok(Confirmation::Refused(_))),
                "{value} must not approve the call: {outcome:?}"
            );
        }
    }

    #[test]
    fn unanswered_form_is_asked_again_with_a_new_handle() {
        let pending = PendingConfirmations::default();
        let args = json!({"action": "vm_reset", "id": "vm-1"});
        let asked = call(None, &args);
        let now = Instant::now();
        let handle = ask(&pending, asked, now);
        match reply(&pending, asked, &handle, None, now).unwrap() {
            Confirmation::InputRequired(result) => {
                assert_ne!(result.request_state.as_deref(), Some(handle.as_str()));
            }
            other => panic!("expected input_required, got {other:?}"),
        }
    }

    #[test]
    fn answer_without_a_handle_is_rejected() {
        let pending = PendingConfirmations::default();
        let args = json!({"action": "vm_reset", "id": "vm-1"});
        let outcome = pending.confirm(
            call(None, &args),
            "Reset it.",
            Some(&form_client()),
            None,
            Some(&accept()),
            Instant::now(),
        );
        assert!(outcome.is_err());
    }

    #[test]
    fn client_without_form_support_is_refused() {
        let args = json!({"action": "vm_reset", "id": "vm-1"});
        let url_only: ClientCapabilities =
            serde_json::from_value(json!({"elicitation": {"url": {}}})).unwrap();
        for capabilities in [None, Some(ClientCapabilities::default()), Some(url_only)] {
            let outcome = PendingConfirmations::default().confirm(
                call(None, &args),
                "Reset it.",
                capabilities.as_ref(),
                None,
                None,
                Instant::now(),
            );
            assert!(matches!(outcome, Ok(Confirmation::Refused(_))));
        }
    }

    #[test]
    fn a_callers_oldest_confirmation_makes_room() {
        let pending = PendingConfirmations::default();
        let args = json!({"action": "vm_reset", "id": "vm-1"});
        let asked = call(Some("jacob"), &args);
        let start = Instant::now();
        let other = call(Some("someone-else"), &args);
        let other_handle = ask(&pending, other, start);
        let handles: Vec<_> = (0..=MAX_CONFIRMATIONS_PER_CALLER)
            .map(|index| ask(&pending, asked, start + Duration::from_millis(index as u64)))
            .collect();
        let now = start + Duration::from_secs(1);
        assert!(matches!(
            reply(&pending, asked, &handles[0], Some(&accept()), now),
            Ok(Confirmation::InputRequired(_))
        ));
        assert!(matches!(
            reply(
                &pending,
                asked,
                handles.last().unwrap(),
                Some(&accept()),
                now
            ),
            Ok(Confirmation::Proceed)
        ));
        assert!(
            matches!(
                reply(&pending, other, &other_handle, Some(&accept()), now),
                Ok(Confirmation::Proceed)
            ),
            "one caller must not push out another caller's prompt"
        );
    }

    #[test]
    fn a_spent_approval_warns_that_the_action_may_have_run() {
        let pending = PendingConfirmations::default();
        let args = json!({"action": "vm_reset", "id": "vm-1"});
        let asked = call(None, &args);
        let now = Instant::now();
        let handle = ask(&pending, asked, now);
        let form = |outcome: Result<Confirmation, ErrorData>| match outcome.unwrap() {
            Confirmation::InputRequired(result) => serde_json::to_string(&result).unwrap(),
            other => panic!("expected input_required, got {other:?}"),
        };
        let ask_again =
            |now| pending.confirm(asked, "Reset it.", Some(&form_client()), None, None, now);
        assert!(!form(ask_again(now)).contains("may already have run"));

        reply(&pending, asked, &handle, Some(&accept()), now).unwrap();
        let replay = reply(&pending, asked, &handle, Some(&accept()), now).unwrap_err();
        assert!(replay.message.contains("may have run"));
        assert!(form(ask_again(now)).contains("may already have run"));
        assert!(!form(ask_again(now + CONFIRMATION_TTL)).contains("may already have run"));
    }
}
