//! Questions for Docker, over its local socket.
//!
//! That socket can do anything as root, so this only ever sends GET, apart from
//! stopping and starting one container.

use std::path::Path;

use serde::{Deserialize, de::DeserializeOwned};
use tokio::time::Duration;

use super::protocol::{ErrorCode, HostError};

const TIMEOUT: Duration = Duration::from_secs(20);
/// An app gets the time it asks for to end by itself.
const STOP_TIMEOUT: Duration = Duration::from_secs(300);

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

    /// Whether nothing listens on the socket, so that no app can run.
    pub fn is_off(socket: &Path) -> bool {
        std::os::unix::net::UnixStream::connect(socket).is_err_and(|error| {
            use std::io::ErrorKind::{ConnectionRefused, NotFound};
            matches!(error.kind(), ConnectionRefused | NotFound)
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

    /// Stop or start a container from [`Docker::apps`], and make sure it did.
    pub fn set_running(&self, app: &str, running: bool) -> Result<(), HostError> {
        let verb = if running { "start" } else { "stop" };
        let failed = |error: String| {
            HostError::new(
                ErrorCode::Unavailable,
                format!("Docker couldn't {verb} the app: {error}"),
            )
        };
        ensure_id(app)?;
        let url = format!("http://docker/containers/{app}/{verb}");
        self.runtime
            .block_on(async {
                let request = self.client.post(url).timeout(STOP_TIMEOUT);
                request.send().await?.error_for_status()
            })
            .map_err(|error| failed(error.to_string()))?;
        let now: Inspected = self.get(&format!("/containers/{app}/json"))?;
        if now.state.running != running {
            return Err(failed("it didn't stay that way".to_owned()));
        }
        Ok(())
    }

    /// Every container. One that Docker can't describe is an error, because what
    /// it uses would be missing.
    pub fn apps(&self) -> Result<Vec<App>, HostError> {
        let listed: Vec<Listed> = self.get("/containers/json?all=true")?;
        listed
            .into_iter()
            .map(|listed| {
                ensure_id(&listed.id)?;
                let found: Inspected = self.get(&format!("/containers/{}/json", listed.id))?;
                Ok(App {
                    id: listed.id,
                    name: found.name.trim_start_matches('/').to_owned(),
                    running: found.state.running,
                    started_at: found.state.started_at,
                    image: found.image,
                    image_name: found.config.image,
                    mounts: found.mounts,
                    network_mode: found.host_config.network_mode,
                    removed_when_stopped: found.host_config.auto_remove,
                })
            })
            .collect()
    }
}

fn ensure_id(id: &str) -> Result<(), HostError> {
    if !id.is_empty() && id.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Ok(());
    }
    Err(HostError::new(
        ErrorCode::Internal,
        "Docker gave an odd container ID",
    ))
}

#[derive(Debug, Clone)]
pub(super) struct App {
    pub id: String,
    pub name: String,
    pub running: bool,
    /// When it was last started, which a stop doesn't change.
    pub started_at: String,
    /// The ID of its image.
    pub image: String,
    pub image_name: String,
    pub mounts: Vec<AppMount>,
    /// Such as `bridge`, or `container:` and another app.
    pub network_mode: String,
    /// It was made with `--rm`, so Docker deletes it once it stops.
    pub removed_when_stopped: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub(super) struct AppMount {
    /// `bind`, `volume` or `tmpfs`.
    #[serde(default)]
    pub r#type: String,
    /// The name of a volume.
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub destination: String,
    #[serde(default, rename = "RW")]
    pub writable: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Listed {
    id: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Inspected {
    name: String,
    #[serde(default)]
    image: String,
    state: InspectedState,
    config: InspectedConfig,
    #[serde(default)]
    host_config: InspectedHostConfig,
    #[serde(default)]
    mounts: Vec<AppMount>,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct InspectedState {
    running: bool,
    #[serde(default)]
    started_at: String,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
struct InspectedHostConfig {
    network_mode: String,
    auto_remove: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct InspectedConfig {
    #[serde(default)]
    image: String,
}
