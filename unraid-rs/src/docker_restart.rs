//! Restarting a container, also on Unraid before 7.4, whose API has no restart.
//!
//! There it takes a stop and a start, and whatever goes wrong in between leaves the
//! container stopped. So look before stopping, never stop the container this server
//! runs in, and say plainly when a start didn't follow.

use std::fs;

use anyhow::{Context, Result};
use serde_json::{Value, json};
use tokio::sync::RwLock;

use crate::graphql::{UnraidClient, UpstreamError};

/// Held for reading by every restart that is between its stop and its start.
static RESTARTS: RwLock<()> = RwLock::const_new(());

/// Wait for those before this program ends, which would leave them stopped.
pub async fn finish_restarts() {
    let limit = std::time::Duration::from_secs(60);
    if tokio::time::timeout(limit, RESTARTS.write()).await.is_err() {
        tracing::warn!("ending while a container is being restarted, so it may stay stopped");
    }
}

impl UnraidClient {
    pub async fn docker_restart(&self, id: &str) -> Result<Value> {
        use crate::gql_typed::{DockerIdVars, DockerRestartMutation, PrefixedID};
        use cynic::MutationBuilder;
        let restarted = self
            .run_typed(DockerRestartMutation::build(DockerIdVars {
                id: PrefixedID(id.to_string()),
            }))
            .await;
        match restarted {
            Err(error) if matches!(error.downcast_ref(), Some(UpstreamError::MissingAction(_))) => {
            }
            result => return result,
        }
        // On its own task: a caller who gives up now must not leave the container stopped.
        let client = self.clone();
        let id = id.to_string();
        let mounts = fs::read_to_string("/proc/self/mountinfo").unwrap_or_default();
        tokio::spawn(async move {
            let _running = RESTARTS.read().await;
            client.stop_then_start(&id, own_container(&mounts)).await
        })
        .await
        .context("restarting the container was interrupted")?
    }

    async fn stop_then_start(&self, id: &str, own: Option<String>) -> Result<Value> {
        let listed = self.docker().await?;
        let Some((id, state)) = find(&listed, id) else {
            return Err(failed(
                "Unraid lists no single container for that ID, so nothing was stopped",
            ));
        };
        if own.as_deref() == Some(local_id(id)) {
            return Err(failed(
                "this server runs in that container. Before Unraid 7.4 a restart is a stop and \
                 then a start, and nothing would be left to start it again — restart it on \
                 Unraid's Docker page",
            ));
        }
        if state != "EXITED" {
            self.docker_stop(id)
                .await
                .map_err(|error| match error.downcast_ref() {
                    Some(UpstreamError::Timeout(reason)) => UpstreamError::Timeout(format!(
                        "{reason}. The container was told to stop and not started again, so it may \
                     be stopped: check docker, then use docker_start"
                    ))
                    .into(),
                    Some(UpstreamError::MissingAction(_)) => error,
                    // An answer can also get lost, such as when the container is the
                    // proxy that leads to Unraid.
                    _ => failed(&format!(
                        "stopping it failed ({error}), and it was not started again, so it may be \
                         stopped: check docker, then use docker_start"
                    )),
                })?;
        }
        let started = self.docker_start(id).await.map_err(|error| {
            failed(&format!(
                "the container was stopped, and starting it again failed ({error}) — check \
                 docker, then use docker_start"
            ))
        })?;
        Ok(json!({ "docker": { "restart": started["docker"]["start"] } }))
    }
}

fn failed(reason: &str) -> anyhow::Error {
    UpstreamError::ContainerNotRestarted(reason.to_string()).into()
}

/// The one container a reference points at, with its state. Docker accepts an ID,
/// the start of one, or a name.
fn find<'a>(listed: &'a Value, id: &str) -> Option<(&'a str, &'a str)> {
    let containers: Vec<(&str, &str, Vec<&str>)> = listed["docker"]["containers"]
        .as_array()?
        .iter()
        .filter_map(|container| {
            let names = container["names"].as_array()?.iter();
            Some((
                container["id"].as_str()?,
                container["state"].as_str()?,
                names
                    .filter_map(Value::as_str)
                    .map(|name| name.trim_start_matches('/'))
                    .collect(),
            ))
        })
        .collect();
    let exact = containers.iter().find(|(candidate, _, names)| {
        local_id(candidate) == local_id(id) || names.contains(&id.trim_start_matches('/'))
    });
    let mut abbreviated = containers
        .iter()
        .filter(|(candidate, ..)| local_id(candidate).starts_with(local_id(id)));
    let (id, state, _) = match (exact, abbreviated.next(), abbreviated.next()) {
        (Some(container), ..) | (None, Some(container), None) => container,
        _ => return None,
    };
    Some((id, state))
}

/// Unraid puts `<server>:` in front of Docker's own ID.
fn local_id(id: &str) -> &str {
    id.rsplit(':').next().unwrap_or(id)
}

/// The container this process runs in. Docker mounts `/etc/hostname` from a folder
/// named after the container. An Unraid host lists its containers' other mounts too,
/// so only that one counts.
fn own_container(mountinfo: &str) -> Option<String> {
    mountinfo.lines().find_map(|line| {
        let mut fields = line.split(' ').skip(3);
        let (root, mount_point) = (fields.next()?, fields.next()?);
        let (folder, id) = root.strip_suffix("/hostname")?.rsplit_once('/')?;
        (mount_point == "/etc/hostname" && folder.ends_with("/containers")).then(|| id.to_string())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_mounted_hostname_names_our_own_container() {
        let inside = "\
612 598 0:33 / /sys ro - sysfs sysfs ro
620 598 0:45 /system/docker/containers/abc123/hostname /etc/hostname rw - btrfs /dev/sdb1 rw";
        let host = "\
90 25 0:60 / /var/lib/docker/containers/abc123/mounts/shm rw - tmpfs shm rw
91 25 0:45 /system/docker /var/lib/docker rw - btrfs /dev/sdb1 rw";
        assert_eq!(own_container(inside).as_deref(), Some("abc123"));
        assert_eq!(own_container(host), None);
        assert_eq!(own_container(""), None);
    }

    #[test]
    fn a_container_is_found_by_id_name_or_the_start_of_its_id() {
        let listed = json!({ "docker": { "containers": [
            { "id": "srv:abc123", "names": ["/plex"], "state": "RUNNING" },
            { "id": "srv:abd456", "names": ["/web"], "state": "EXITED" },
        ] } });
        let plex = Some(("srv:abc123", "RUNNING"));
        for id in ["srv:abc123", "abc123", "plex", "/plex", "abc"] {
            assert_eq!(find(&listed, id), plex, "{id}");
        }
        assert_eq!(find(&listed, "ab"), None);
        assert_eq!(find(&listed, "nope"), None);
    }
}
