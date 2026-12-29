//! Friendly names for the IDs in a destructive call.
//!
//! Unraid identifies containers, VMs, disks and API keys by long IDs that nobody
//! recognizes. The form shows the name next to them. A name only helps the person
//! decide: the approval still covers the ID, and the ID is what runs.

use std::time::Duration;

use serde_json::Value;

use super::{confirmation_details::visible_json, server_selection::ServerContext};

/// How long the form may wait for a name before it is shown without one.
const LOOKUP_TIMEOUT: Duration = Duration::from_secs(5);
const MAX_NAME_CHARS: usize = 120;

#[derive(Clone, Copy)]
enum Target {
    ApiKey,
    Container,
    Disk,
    DockerEntry,
    Vm,
}

impl Target {
    /// The kind of thing an action's IDs point at, and the argument holding them.
    fn of(action: &str) -> Option<(Self, &'static str)> {
        Some(match action {
            "api_key_add_role" => (Self::ApiKey, "api_key_id"),
            "api_key_delete" => (Self::ApiKey, "ids"),
            "api_key_update" => (Self::ApiKey, "id"),
            "array_clear_array_disk_statistics" | "array_unmount_array_disk" => (Self::Disk, "id"),
            // array_remove_disk_from_array is left out: Unraid removes whatever is in
            // the given slot and ignores the ID, so its name could mislead.
            "docker_delete_entries" => (Self::DockerEntry, "entry_ids"),
            "docker_remove_container" => (Self::Container, "id"),
            "vm_force_stop" | "vm_reset" | "vm_stop" => (Self::Vm, "id"),
            _ => return None,
        })
    }

    fn noun(self) -> &'static str {
        match self {
            Self::ApiKey => "API key",
            Self::Container => "container",
            Self::Disk => "disk",
            Self::DockerEntry => "Docker page entry",
            Self::Vm => "VM",
        }
    }

    async fn list(self, state: ServerContext<'_>) -> anyhow::Result<Value> {
        match self {
            Self::ApiKey => state.service.api_keys().await,
            Self::Container => state.service.docker().await,
            Self::Disk => state.service.array().await,
            Self::DockerEntry => state.service.docker_organizer_names().await,
            Self::Vm => state.service.vms().await,
        }
    }
}

/// One line per ID saying which thing it is, or that the server could not tell.
/// Empty when the action does not take an ID.
pub(super) async fn confirmation_names(
    state: ServerContext<'_>,
    action: &str,
    arguments: &Value,
) -> String {
    let Some((target, argument)) = Target::of(action) else {
        return String::new();
    };
    let ids: Vec<&str> = match arguments.get(argument) {
        Some(Value::String(id)) => vec![id],
        Some(Value::Array(ids)) => ids.iter().filter_map(Value::as_str).collect(),
        _ => return String::new(),
    };
    state.counters.inc_upstream();
    let list = match tokio::time::timeout(LOOKUP_TIMEOUT, target.list(state)).await {
        Ok(Ok(list)) => Some(list),
        Ok(Err(_)) | Err(_) => {
            state.counters.inc_upstream_err();
            tracing::warn!(action, "could not look up names for a confirmation");
            None
        }
    };
    describe(target, &ids, list.as_ref())
}

fn describe(target: Target, ids: &[&str], list: Option<&Value>) -> String {
    let noun = target.noun();
    let Some(list) = list else {
        return format!("\n- {noun} name unknown: Unraid did not answer the lookup");
    };
    let mut candidates = Vec::new();
    collect(list, &mut candidates);
    ids.iter()
        .map(|id| match resolve(target, &candidates, id) {
            Some(name) => format!("\n- {noun} {name}"),
            None => format!(
                "\n- unknown {noun}: the server lists no clear match for {}, but it may still act on it",
                visible_json(&Value::from(*id))
            ),
        })
        .collect()
}

/// Something in an API response that has both an ID and a name.
struct Candidate<'a> {
    id: &'a str,
    name: &'a str,
    device: Option<&'a str>,
}

fn collect<'a>(value: &'a Value, found: &mut Vec<Candidate<'a>>) {
    match value {
        Value::Object(map) => {
            let name = map
                .get("name")
                .or_else(|| value.pointer("/names/0"))
                .and_then(Value::as_str);
            if let (Some(id), Some(name)) = (map.get("id").and_then(Value::as_str), name) {
                found.push(Candidate {
                    id,
                    name: name.trim_start_matches('/'),
                    device: map.get("device").and_then(Value::as_str),
                });
            }
            map.values().for_each(|child| collect(child, found));
        }
        Value::Array(items) => items.iter().for_each(|item| collect(item, found)),
        _ => {}
    }
}

/// Find what an ID points at the way Unraid would, exact matches first. More than
/// one match counts as none, because naming the wrong thing is worse than naming
/// nothing.
fn resolve(target: Target, candidates: &[Candidate<'_>], id: &str) -> Option<String> {
    let exact = |candidate: &Candidate<'_>| candidate.id == id;
    // The API accepts IDs with or without the `<server>:` prefix it returns.
    let unprefixed = |candidate: &Candidate<'_>| local_id(candidate.id) == local_id(id);
    // Docker also accepts a container's name or the start of its ID.
    let named = |candidate: &Candidate<'_>| candidate.name == id.trim_start_matches('/');
    let abbreviated = |candidate: &Candidate<'_>| local_id(candidate.id).starts_with(local_id(id));
    let rules: &[&dyn Fn(&Candidate<'_>) -> bool] = match target {
        Target::Container => &[&exact, &unprefixed, &named, &abbreviated],
        Target::DockerEntry => &[&exact],
        Target::ApiKey | Target::Disk | Target::Vm => &[&exact, &unprefixed],
    };
    for rule in rules {
        let mut matches: Vec<_> = candidates
            .iter()
            .filter(|candidate| rule(candidate))
            .map(render)
            .collect();
        matches.sort();
        matches.dedup();
        match matches.len() {
            0 => {}
            1 => return matches.pop(),
            _ => return None,
        }
    }
    None
}

fn local_id(id: &str) -> &str {
    id.split_once(':').map_or(id, |(_, local)| local)
}

fn render(candidate: &Candidate<'_>) -> String {
    let mut name: String = candidate.name.chars().take(MAX_NAME_CHARS).collect();
    if name.len() < candidate.name.len() {
        name.push('…');
    }
    let mut shown = visible_json(&Value::from(name));
    if let Some(device) = candidate.device {
        shown.push_str(&format!(", device {}", visible_json(&Value::from(device))));
    }
    shown
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::mcp::{
        action_params::ACTION_PARAMETERS, elicitation::DESTRUCTIVE_ACTIONS,
        schemas::legacy_tool_definitions,
    };

    #[test]
    fn every_destructive_action_that_takes_an_id_looks_up_its_name() {
        for action in DESTRUCTIVE_ACTIONS {
            let id_argument = ACTION_PARAMETERS
                .iter()
                .find(|(candidate, _)| candidate == action)
                .into_iter()
                .flat_map(|(_, names)| names.iter())
                .find(|name| **name == "id" || name.ends_with("_id") || name.ends_with("ids"));
            match (id_argument, Target::of(action)) {
                (None, None) => {}
                (Some(_), None) if *action == "array_remove_disk_from_array" => {}
                (Some(name), Some((_, argument))) => {
                    assert_eq!(*name, argument, "{action} looks at the wrong argument");
                    let schema = legacy_tool_definitions(&[action]);
                    assert!(!schema[0]["inputSchema"]["properties"][argument].is_null());
                }
                (name, _) => panic!("{action}: ID argument {name:?} and its lookup disagree"),
            }
        }
    }

    #[test]
    fn names_are_found_with_and_without_the_server_prefix() {
        let containers = json!({"docker": {"containers": [
            {"id": "srv:aaa", "names": ["/plex"]},
            {"id": "srv:bbb", "names": ["/sonarr"]},
        ]}});
        for id in ["srv:bbb", "bbb"] {
            assert_eq!(
                describe(Target::Container, &[id], Some(&containers)),
                "\n- container \"sonarr\""
            );
        }
        let disks = json!({"array": {"id": "srv:array", "disks": [
            {"id": "srv:SERIAL", "name": "disk1", "device": "sdb"},
        ]}});
        assert_eq!(
            describe(Target::Disk, &["srv:SERIAL"], Some(&disks)),
            "\n- disk \"disk1\", device \"sdb\""
        );
    }

    #[test]
    fn an_unknown_id_or_a_failed_lookup_is_said_out_loud() {
        let keys = json!({"apiKeys": [{"id": "srv:1", "name": "one"}]});
        assert_eq!(
            describe(Target::ApiKey, &["srv:1", "srv:2"], Some(&keys)),
            "\n- API key \"one\"\n- unknown API key: the server lists no clear match for \"srv:2\", but it may still act on it"
        );
        assert!(describe(Target::Vm, &["x"], None).contains("name unknown"));
    }

    #[test]
    fn a_container_is_found_by_every_reference_docker_accepts() {
        let containers = json!({"docker": {"containers": [
            {"id": "srv:abc123", "names": ["/plex"]},
            {"id": "srv:abd456", "names": ["/abc123"]},
        ]}});
        for (id, name) in [
            ("srv:abc123", "\"plex\""),
            ("abc123", "\"plex\""),
            ("plex", "\"plex\""),
            ("srv:abd", "\"abc123\""),
        ] {
            let shown = describe(Target::Container, &[id], Some(&containers));
            assert_eq!(shown, format!("\n- container {name}"), "{id}");
        }
        let shown = describe(Target::Container, &["ab"], Some(&containers));
        assert!(shown.contains("no clear match"), "{shown}");
    }

    #[test]
    fn similar_ids_are_never_mixed_up() {
        let folders = json!({"views": [{"flatEntries": [
            {"id": "TV:Old", "name": "Production"},
            {"id": "Old", "name": "Old"},
        ]}]});
        assert_eq!(
            describe(Target::DockerEntry, &["Old"], Some(&folders)),
            "\n- Docker page entry \"Old\""
        );
        let disks = json!([
            {"id": "srv:A:0", "name": "disk1"},
            {"id": "srv:B:0", "name": "disk2"},
            {"id": "x:0", "name": "disk3"},
            {"id": "y:0", "name": "disk4"},
        ]);
        assert_eq!(
            describe(Target::Disk, &["srv:B:0"], Some(&disks)),
            "\n- disk \"disk2\""
        );
        assert!(describe(Target::Disk, &["z:0"], Some(&disks)).contains("no clear match"));
    }

    #[test]
    fn a_name_cannot_rewrite_the_form() {
        let vms = json!({"vms": {"domains": [
            {"id": "v", "name": format!("a\"\n- VM \"safe\u{202e}{}", "x".repeat(500))},
        ]}});
        let shown = describe(Target::Vm, &["v"], Some(&vms));
        assert_eq!(shown.lines().count(), 2, "{shown}");
        assert!(!shown.contains('\u{202e}'));
        assert!(shown.chars().count() < 200);
    }
}
