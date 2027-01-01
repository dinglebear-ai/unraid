//! Questions for Docker, over its local socket.
//!
//! That socket can do anything as root, so this only ever sends GET.

use std::path::Path;

use serde::de::DeserializeOwned;
use tokio::time::Duration;

use super::protocol::{ErrorCode, HostError};

const TIMEOUT: Duration = Duration::from_secs(20);

pub(super) struct Docker {
    client: reqwest::Client,
    runtime: tokio::runtime::Runtime,
}

impl Docker {
    pub fn new(socket: &Path) -> Result<Self, HostError> {
        let internal = |error: String| HostError::new(ErrorCode::Internal, error);
        Ok(Self {
            client: reqwest::Client::builder()
                .unix_socket(socket)
                .no_proxy()
                .timeout(TIMEOUT)
                .build()
                .map_err(|error| internal(error.to_string()))?,
            // The helper answers on a blocking thread, which has no runtime to borrow.
            runtime: tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .map_err(|error| internal(error.to_string()))?,
        })
    }

    pub fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T, HostError> {
        let answer = self.runtime.block_on(async {
            self.client
                .get(format!("http://docker{path}"))
                .send()
                .await?
                .error_for_status()?
                .json()
                .await
        });
        answer.map_err(|error: reqwest::Error| {
            tracing::warn!(%error, path, "Docker gave no usable answer");
            HostError::new(
                ErrorCode::Unavailable,
                "Docker didn't answer. It may be off",
            )
        })
    }
}
