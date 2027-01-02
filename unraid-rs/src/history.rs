//! What the server remembers between calls, if its owner turned that on: readings
//! every minute ([`metrics`]) and changes to settings every hour ([`changes`]).
//!
//! Unraid keeps neither. Both live in one SQLite file in the data directory, each
//! row under the name of its server.

pub mod changes;
pub mod metrics;

use std::{
    path::Path,
    sync::{Arc, Mutex, PoisonError},
    time::Duration,
};

use anyhow::{Context, Result};
use chrono::{DateTime, SecondsFormat, Utc};
use rusqlite::Connection;
use tokio::time::MissedTickBehavior;

use crate::{
    app::UnraidService,
    mcp::{AppState, action_is_denied},
    servers::ServerIdentity,
};

const MINUTE: i64 = 60;
const HOUR: i64 = 60 * MINUTE;
const DAY: i64 = 24 * HOUR;

const TABLES: &str = "
CREATE TABLE IF NOT EXISTS reading (
    server TEXT NOT NULL, series TEXT NOT NULL,
    span INTEGER NOT NULL, -- seconds one row covers: 60 or 3600
    at INTEGER NOT NULL, low REAL NOT NULL, average REAL NOT NULL, high REAL NOT NULL,
    PRIMARY KEY (server, span, at, series)
) WITHOUT ROWID;
CREATE TABLE IF NOT EXISTS source (
    server TEXT NOT NULL, name TEXT NOT NULL,
    first_read INTEGER NOT NULL, last_read INTEGER NOT NULL,
    PRIMARY KEY (server, name)
) WITHOUT ROWID;
CREATE TABLE IF NOT EXISTS setting (
    server TEXT NOT NULL, source TEXT NOT NULL,
    item TEXT NOT NULL, name TEXT NOT NULL, value TEXT NOT NULL,
    PRIMARY KEY (server, source, item, name)
) WITHOUT ROWID;
CREATE TABLE IF NOT EXISTS change (
    server TEXT NOT NULL, source TEXT NOT NULL,
    after INTEGER NOT NULL, before INTEGER NOT NULL,
    item TEXT NOT NULL, name TEXT NOT NULL, old TEXT, new TEXT
);
CREATE INDEX IF NOT EXISTS change_by_time ON change (server, before);
";

#[derive(Debug)]
pub struct History {
    db: Mutex<Connection>,
}

impl History {
    /// Open or create the file, for its owner's eyes only.
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder)?;
        }
        let db = Connection::open(path)
            .with_context(|| format!("couldn't open the history file {}", path.display()))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))?;
        }
        db.pragma_update(None, "journal_mode", "WAL")?;
        db.pragma_update(None, "synchronous", "NORMAL")?;
        Self::with(db)
    }

    #[cfg(any(test, feature = "test-support"))]
    pub fn in_memory() -> Result<Self> {
        Self::with(Connection::open_in_memory()?)
    }

    fn with(db: Connection) -> Result<Self> {
        db.execute_batch(TABLES)?;
        Ok(Self { db: Mutex::new(db) })
    }

    /// Run `work` on the database, away from the threads that serve requests.
    async fn db<T: Send + 'static>(
        self: &Arc<Self>,
        work: impl FnOnce(&mut Connection) -> Result<T> + Send + 'static,
    ) -> Result<T> {
        let history = Arc::clone(self);
        tokio::task::spawn_blocking(move || {
            work(&mut history.db.lock().unwrap_or_else(PoisonError::into_inner))
        })
        .await?
    }
}

/// Keep recording until the program ends. Each server has its own task, so a box
/// that is down delays no other.
pub fn start(state: &AppState) {
    let Some(history) = &state.history else {
        return;
    };
    for server in state.servers.iter() {
        let (history, tools) = (Arc::clone(history), state.config.tools.clone());
        let (name, service) = (key(&server.identity), server.service.clone());
        tokio::spawn(async move {
            let mut every_minute = tokio::time::interval(Duration::from_secs(60));
            every_minute.set_missed_tick_behavior(MissedTickBehavior::Delay);
            let mut last_hour = None;
            loop {
                every_minute.tick().await;
                let now = Utc::now().timestamp();
                let hourly = last_hour.replace(now / HOUR) != Some(now / HOUR);
                let is_disabled = |action: &str| action_is_denied(&tools, action);
                history
                    .record(&name, &service, now, hourly, &is_disabled)
                    .await;
            }
        });
    }
}

impl History {
    /// One round for one server. A failure costs that round only, and shows up
    /// later as a gap.
    pub async fn record(
        self: &Arc<Self>,
        server: &str,
        service: &UnraidService,
        now: i64,
        hourly: bool,
        is_disabled: &(dyn Fn(&str) -> bool + Sync),
    ) {
        if let Err(error) = self.record_metrics(server, service, now, is_disabled).await {
            if error.is::<rusqlite::Error>() {
                tracing::warn!(server, %error, "couldn't write to the history file");
            } else {
                tracing::debug!(server, %error, "no readings this minute");
            }
        }
        if hourly {
            self.record_changes(server, service, now, is_disabled).await;
            if let Err(error) = self.tidy(now).await {
                tracing::warn!(%error, "couldn't tidy the history file");
            }
        }
    }
}

/// How a server's rows are marked. A single server needs no name.
pub fn key(identity: &ServerIdentity) -> String {
    identity.name().unwrap_or_default().to_owned()
}

fn time(at: i64) -> String {
    DateTime::from_timestamp(at, 0)
        .unwrap_or_default()
        .to_rfc3339_opts(SecondsFormat::Secs, true)
}
