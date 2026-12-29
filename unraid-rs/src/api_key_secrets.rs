//! Decides when the secret of an Unraid API key may be returned.
//!
//! Unraid answers `apiKey.create` with the existing key, secret included, when
//! the name is already taken. Without a check, creating a key would be a way to
//! read the secret of someone else's.

use std::{collections::HashSet, sync::Arc};

use anyhow::{Context, Result, ensure};
use serde_json::Value;
use tokio::sync::Mutex;

use crate::graphql::UnraidClient;

/// What to create. Mirrors the arguments of `apiKey.create`.
pub(crate) struct NewApiKey<'a> {
    pub name: &'a str,
    pub description: Option<&'a str>,
    pub roles: Option<&'a [String]>,
    pub permissions: &'a Value,
    pub overwrite: Option<bool>,
}

/// Creates keys one at a time and remembers their IDs. Unraid reloads its key
/// list a moment after a create, so the list alone can miss a key made just now.
#[derive(Clone, Default)]
pub(crate) struct ApiKeyCreator {
    created: Arc<Mutex<HashSet<String>>>,
}

impl ApiKeyCreator {
    /// Create a key. Its secret is included only if the key did not exist before.
    pub(crate) async fn create(&self, client: &UnraidClient, key: NewApiKey<'_>) -> Result<Value> {
        let mut created = self.created.lock().await;
        let mut known = key_ids(&client.api_keys().await?)?;
        // Unraid just accepted this server's own key, so the list can't be empty.
        ensure!(
            !known.is_empty(),
            "Unraid returned an empty API key list, which happens while it reloads. No key was created. Try again."
        );
        known.extend(created.iter().cloned());

        let mut response = client
            .api_key_create(
                key.name,
                key.description,
                key.roles,
                key.permissions,
                key.overwrite,
            )
            .await?;
        if let Some(id) = withhold_known_secret(&known, &mut response)? {
            created.insert(id);
        }
        Ok(response)
    }
}

fn key_ids(list: &Value) -> Result<HashSet<String>> {
    list.get("apiKeys")
        .and_then(Value::as_array)
        .context("unexpected API key list from Unraid")?
        .iter()
        .map(|key| {
            key.get("id")
                .and_then(Value::as_str)
                .map(str::to_owned)
                .context("Unraid listed an API key without an ID")
        })
        .collect()
}

/// Remove the secret unless the key is new. Returns the ID of a new key.
fn withhold_known_secret(known: &HashSet<String>, response: &mut Value) -> Result<Option<String>> {
    let key = response
        .pointer_mut("/apiKey/create")
        .and_then(Value::as_object_mut)
        .context("unexpected API key response from Unraid")?;
    let id = key.get("id").and_then(Value::as_str).map(str::to_owned);
    if let Some(id) = id
        && !known.contains(&id)
    {
        return Ok(Some(id));
    }
    key.remove("key");
    key.insert(
        "note".to_owned(),
        Value::from(
            "A key with this name already existed, so its secret is not shown. Use another name for a new key.",
        ),
    );
    Ok(None)
}
