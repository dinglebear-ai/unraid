//! What Unraid publishes about its releases: the list, each one's notes, and the
//! start-up script that removes plugins the release can't live with.

use serde::Deserialize;

use super::{FeedError, download};

const LIST_URL: &str = "https://releases.unraid.net/json";
const SCRIPT_URL: &str = "https://raw.githubusercontent.com/unraid/webgui";
/// Several times the size of each file at the end of 2026.
const MAX_BYTES: usize = 2 * 1024 * 1024;

/// Where to ask. Tests serve all of it from one place.
#[derive(Debug)]
pub(super) struct Addresses {
    pub list: String,
    pub scripts: String,
}

impl Default for Addresses {
    fn default() -> Self {
        Self {
            list: LIST_URL.to_owned(),
            scripts: SCRIPT_URL.to_owned(),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Release {
    pub version: String,
    #[serde(default)]
    pub date: String,
    /// Address of the notes, as Markdown.
    #[serde(default)]
    pub changelog: String,
    /// The same notes as a web page.
    #[serde(default, rename = "changelog_pretty")]
    pub page: String,
}

impl super::AppCatalog {
    /// Every release Unraid lists, in its own order.
    pub async fn releases(&self) -> Result<Vec<Release>, FeedError> {
        let text = self.text(&self.releases.list).await?;
        serde_json::from_str(&text).map_err(|_| FeedError::Format)
    }

    /// A release's notes. The address comes from the list, so it has to be on the
    /// same site as the list.
    pub async fn notes(&self, release: &Release) -> Result<String, FeedError> {
        let site = url::Url::parse(&self.releases.list).map(|url| url.origin());
        match (url::Url::parse(&release.changelog), site) {
            (Ok(url), Ok(site)) if url.origin() == site => self.text(url.as_str()).await,
            _ => Err(FeedError::Format),
        }
    }

    /// The script a release runs at start-up. `version` must come from the list.
    pub async fn startup_script(&self, version: &str) -> Result<String, FeedError> {
        let url = format!("{}/{version}/etc/rc.d/rc.local", self.releases.scripts);
        self.text(&url).await
    }

    async fn text(&self, url: &str) -> Result<String, FeedError> {
        let client = self
            .client
            .as_ref()
            .ok_or_else(|| FeedError::Download("no HTTPS client".to_string()))?;
        let response = client
            .get(url)
            .send()
            .await
            .map_err(super::download_error)?;
        String::from_utf8(download(response, MAX_BYTES).await?).map_err(|_| FeedError::Format)
    }
}
