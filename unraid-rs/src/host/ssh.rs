//! Reaching the host helper on another Unraid box, over SSH.
//!
//! The box's owner lets this server in from the Unraid MCP settings page there.
//! That ties this server's key to one command, [`super::relay`], and gives back
//! the box's own SSH host key, which is the only one accepted here. Nothing is
//! trusted on first use.
//!
//! The `ssh` program can't do this job: it refuses to run for a user without an
//! account, which is what the Unraid plugin runs this server as.

use std::{
    borrow::Cow,
    fmt,
    io::{Error, Write},
    path::{Path, PathBuf},
    str::FromStr,
    sync::Arc,
    time::Duration,
};

use anyhow::{Context, bail};
use russh::{
    ChannelStream,
    client::{self, Handle, Msg},
    keys::{
        Algorithm, HashAlg, PrivateKey, PrivateKeyWithHashAlg, PublicKey, PublicKeyOrCertificate,
        key::safe_rng, load_secret_key, ssh_key::LineEnding,
    },
};
use serde::{Deserialize, Serialize};
use tokio::time::timeout;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
/// Ends a connection on which the box says nothing at all.
const QUIET_TIMEOUT: Duration = Duration::from_secs(30);
/// A helper that is busy says nothing either, but its box answers these.
const KEEPALIVE: Duration = Duration::from_secs(10);
/// The settings page adds the key to root's list, tied to the relay.
const USER: &str = "root";
/// Ignored by the box, which runs the relay whatever is asked for.
const COMMAND: &str = "host-relay";

/// Where a box's SSH is and the host key it must show, written as
/// `tower.lan:22 ssh-ed25519 AAAA...`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct SshTarget {
    host: String,
    port: u16,
    host_key: PublicKey,
}

impl FromStr for SshTarget {
    type Err = anyhow::Error;

    fn from_str(text: &str) -> anyhow::Result<Self> {
        const SHAPE: &str = "expected `host:port ssh-ed25519 AAAA...`, as the Unraid MCP settings \
                             page on that box shows it";
        let (address, key) = text.trim().split_once(' ').context(SHAPE)?;
        let (host, port) = address.rsplit_once(':').context(SHAPE)?;
        let host = host.trim_start_matches('[').trim_end_matches(']');
        let port = port.parse().ok().filter(|port| *port != 0).context(SHAPE)?;
        let mut host_key = PublicKey::from_openssh(key.trim()).context(SHAPE)?;
        if host.is_empty() || host_key.algorithm() != Algorithm::Ed25519 {
            bail!(SHAPE);
        }
        host_key.set_comment("");
        Ok(Self {
            host: host.to_owned(),
            port,
            host_key,
        })
    }
}

impl TryFrom<String> for SshTarget {
    type Error = anyhow::Error;

    fn try_from(text: String) -> anyhow::Result<Self> {
        text.parse()
    }
}

impl fmt::Display for SshTarget {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let key = self.host_key.to_openssh().map_err(|_| fmt::Error)?;
        if self.host.contains(':') {
            write!(f, "[{}]:{} {key}", self.host, self.port)
        } else {
            write!(f, "{}:{} {key}", self.host, self.port)
        }
    }
}

impl From<SshTarget> for String {
    fn from(target: SshTarget) -> Self {
        target.to_string()
    }
}

/// Accepts the pinned host key and no other.
struct Pinned(PublicKey);

impl client::Handler for Pinned {
    type Error = russh::Error;

    async fn check_server_key(
        &mut self,
        shown: &PublicKeyOrCertificate,
    ) -> Result<bool, Self::Error> {
        Ok(matches!(
            shown,
            PublicKeyOrCertificate::PublicKey { key, .. } if key.key_data() == self.0.key_data()
        ))
    }
}

/// An open way to one box's helper. The connection closes when this is dropped.
pub(super) struct Link {
    pub stream: ChannelStream<Msg>,
    _session: Handle<Pinned>,
}

pub(super) async fn connect(target: &SshTarget, key_file: &Path) -> std::io::Result<Link> {
    let key = load_secret_key(key_file, None).map_err(|error| {
        Error::other(format!(
            "this server's SSH key {} can't be read: {error}",
            key_file.display()
        ))
    })?;
    timeout(CONNECT_TIMEOUT, open(target, key))
        .await
        .map_err(|_| Error::other("the box didn't answer over SSH in time"))?
}

async fn open(target: &SshTarget, key: PrivateKey) -> std::io::Result<Link> {
    let mut config = client::Config::default();
    // Ask for the kind of key that is pinned, or the box may show another.
    config.preferred.key = Cow::Borrowed(&[Algorithm::Ed25519]);
    // russh runs the connection in a task of its own, which outlives our timeout
    // when the other side goes quiet during the handshake.
    config.inactivity_timeout = Some(QUIET_TIMEOUT);
    config.keepalive_interval = Some(KEEPALIVE);
    let pinned = Pinned(target.host_key.clone());
    let mut session = client::connect(
        Arc::new(config),
        (target.host.as_str(), target.port),
        pinned,
    )
    .await
    .map_err(|error| match error {
        russh::Error::UnknownKey => Error::other(
            "the box showed another SSH host key than the one it was paired with. If it was \
                 reinstalled, pair it again. If not, something else is answering at its address",
        ),
        error => Error::other(format!("no SSH connection: {error}")),
    })?;
    let login = session
        .authenticate_publickey(USER, PrivateKeyWithHashAlg::new(Arc::new(key), None))
        .await
        .map_err(ssh_failed)?;
    if !login.success() {
        return Err(Error::other(
            "the box doesn't accept this server's SSH key. Its owner can let this server in again \
             under Other servers",
        ));
    }
    let channel = session.channel_open_session().await.map_err(ssh_failed)?;
    channel.exec(false, COMMAND).await.map_err(ssh_failed)?;
    Ok(Link {
        stream: channel.into_stream(),
        _session: session,
    })
}

fn ssh_failed(error: russh::Error) -> Error {
    Error::other(format!("SSH failed: {error}"))
}

/// This install's own key. Every box it is paired with lets in the same one.
pub fn key_file() -> PathBuf {
    crate::config::default_data_dir().join("host-helper-ssh-key")
}

/// The public half of the key in `file`, which is made first if it isn't there.
pub fn public_key(file: &Path) -> anyhow::Result<PublicKey> {
    if !file.exists() {
        let mut key = PrivateKey::random(&mut safe_rng(), Algorithm::Ed25519)?;
        key.set_comment("unraid-mcp");
        // The plugin's scripts make this folder, once the array is up and older
        // settings have been copied into it.
        if !file.parent().is_some_and(Path::is_dir) {
            bail!(
                "the folder for {} isn't there yet. Start this server once, then try again",
                file.display()
            );
        }
        let text = key.to_openssh(LineEnding::LF)?;
        let mut options = std::fs::OpenOptions::new();
        // Never through a link, and never over a key that boxes already accept.
        options.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        options
            .open(file)
            .and_then(|mut out| out.write_all(text.as_bytes()))
            .with_context(|| format!("can't write {}", file.display()))?;
    }
    let key = load_secret_key(file, None)
        .with_context(|| format!("{} isn't a usable SSH key", file.display()))?;
    Ok(key.public_key().clone())
}

/// What `runraid host add` tells the owner to do.
pub fn pairing_steps(
    name: Option<&str>,
    api_url: &str,
    variable: &str,
    key: &PublicKey,
) -> anyhow::Result<String> {
    let line = key.to_openssh()?;
    let fingerprint = key.fingerprint(HashAlg::Sha256);
    let shown = name.unwrap_or("the Unraid server");
    let mut page = url::Url::parse(api_url)
        .with_context(|| format!("{shown} has no usable API address yet"))?;
    page.set_path("/Settings/UnraidMCP");
    page.set_query(None);
    page.query_pairs_mut().append_pair("pair", &line);
    Ok(format!(
        "To let this server use the host helper on {shown}:\n\n\
         1. Install the Unraid MCP plugin on that box if it isn't there. Its own MCP server can stay off.\n\
         2. Open its settings page and sign in:\n\n   {page}\n\n   \
         If the key isn't filled in under \"Other servers\", paste it:\n\n   {line}\n\n\
         3. Check that the page shows this fingerprint, then allow the server:\n\n   {fingerprint}\n\n\
         4. Add the line the page shows to this server's settings as\n\n   {variable}='<the line>'\n\n   \
         and restart this server.\n"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY: &str =
        "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAILM+rvN+ot98qgEN796jTiQfZfG1KaT0PtFDJ/XFSqti";

    #[test]
    fn a_target_is_an_address_and_the_key_to_expect() {
        for address in ["tower.lan:22", "192.0.2.4:2222", "[2001:db8::1]:22"] {
            let text = format!("{address} {KEY}");
            let target: SshTarget = format!(" {text} root@tower\n").parse().unwrap();
            assert_eq!(target.to_string(), text);
        }
        for bad in [
            "",
            "tower.lan:22",
            KEY,
            &format!("tower.lan {KEY}"),
            &format!("tower.lan:0 {KEY}"),
            &format!(":22 {KEY}"),
            "tower.lan:22 ssh-ed25519 nonsense",
            "tower.lan:22 ecdsa-sha2-nistp256 AAAAE2VjZHNhLXNoYTItbmlzdHAyNTYAAAAIbmlzdHAyNTYAAABBBJwHNfhQKAiM5z8XG9IMEmt1+vfmMIHZYhYrzPj2xmGYLXFb8mIJFIQhhFNGQZbZ9+zP2UMrFWYD8zuMOmBhVqw=",
        ] {
            assert!(bad.parse::<SshTarget>().is_err(), "{bad}");
        }
    }

    #[test]
    fn the_key_is_made_once_and_kept_private() {
        let dir = tempfile::tempdir().unwrap();
        assert!(public_key(&dir.path().join("missing/key")).is_err());
        let file = dir.path().join("key");
        let first = public_key(&file).unwrap();
        assert_eq!(public_key(&file).unwrap(), first);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&file).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600);
        }
        std::fs::write(&file, "not a key").unwrap();
        assert!(public_key(&file).is_err());
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "not a key");
    }

    #[test]
    fn pairing_steps_link_to_the_box_without_its_api_path() {
        let key = PublicKey::from_openssh(KEY).unwrap();
        let steps = pairing_steps(
            Some("shart"),
            "https://shart.lan:8443/graphql?x=1",
            "UNRAID_SERVER_SHART_HELPER_SSH",
            &key,
        )
        .unwrap();
        assert!(
            steps.contains("https://shart.lan:8443/Settings/UnraidMCP?pair=ssh-ed25519+AAAA"),
            "{steps}"
        );
        // A plus sign in the key must not turn into a space.
        assert!(steps.contains("ILM%2BrvN%2Bot98"), "{steps}");
        assert!(steps.contains("UNRAID_SERVER_SHART_HELPER_SSH="));
        assert!(pairing_steps(None, "", "UNRAID_HELPER_SSH", &key).is_err());
    }
}
