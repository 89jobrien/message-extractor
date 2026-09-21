//! Persists deduplicated message events in a SQLite cache.

use crate::MessageEvent;
use message_extractor::Provider;
use rusqlite::{params, Connection};
use std::error::Error;
use std::fmt;
use std::fs;
use std::path::PathBuf;
use tokio::task;

#[derive(Debug)]
pub enum MessageStoreError {
    Io(std::io::Error),
    Join(task::JoinError),
    Sql(rusqlite::Error),
    Serde(serde_json::Error),
}

impl fmt::Display for MessageStoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(err) => write!(f, "Message store IO error: {err}"),
            Self::Join(err) => write!(f, "Message store task failed: {err}"),
            Self::Sql(err) => write!(f, "Message store SQL error: {err}"),
            Self::Serde(err) => write!(f, "Message store serialization error: {err}"),
        }
    }
}

impl Error for MessageStoreError {}

impl From<task::JoinError> for MessageStoreError {
    fn from(err: task::JoinError) -> Self {
        Self::Join(err)
    }
}

impl From<std::io::Error> for MessageStoreError {
    fn from(err: std::io::Error) -> Self {
        Self::Io(err)
    }
}

impl From<rusqlite::Error> for MessageStoreError {
    fn from(err: rusqlite::Error) -> Self {
        Self::Sql(err)
    }
}

impl From<serde_json::Error> for MessageStoreError {
    fn from(err: serde_json::Error) -> Self {
        Self::Serde(err)
    }
}

#[derive(Clone)]
pub struct MessageStore {
    db_path: PathBuf,
}

impl MessageStore {
    /// Creates a store backed by the database at `db_path`.
    pub const fn new(db_path: PathBuf) -> Self {
        Self { db_path }
    }

    /// Creates the database directory and messages table when absent.
    #[allow(clippy::missing_errors_doc)]
    pub async fn init(&self) -> Result<(), MessageStoreError> {
        let path = self.db_path.clone();
        task::spawn_blocking(move || -> Result<(), MessageStoreError> {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }

            let conn = Connection::open(path)?;
            conn.execute(
                "CREATE TABLE IF NOT EXISTS messages (\
                    id INTEGER PRIMARY KEY AUTOINCREMENT,\
                    provider TEXT NOT NULL,\
                    file_path TEXT NOT NULL,\
                    message_index INTEGER NOT NULL,\
                    event_json TEXT NOT NULL,\
                    UNIQUE(provider, file_path, message_index)\
                )",
                [],
            )?;
            Ok(())
        })
        .await?
    }

    /// Loads all valid cached events in insertion order.
    #[allow(clippy::missing_errors_doc)]
    pub async fn load_all(&self) -> Result<Vec<MessageEvent>, MessageStoreError> {
        let path = self.db_path.clone();
        task::spawn_blocking(move || -> Result<Vec<MessageEvent>, MessageStoreError> {
            let conn = Connection::open(path)?;
            let mut stmt = conn.prepare("SELECT event_json FROM messages ORDER BY id ASC")?;
            let rows = stmt.query_map([], |row| row.get::<_, String>(0))?;
            let mut events = Vec::new();
            for row in rows {
                let json = row?;
                if let Ok(event) = serde_json::from_str::<MessageEvent>(&json) {
                    events.push(event);
                }
            }
            Ok(events)
        })
        .await?
    }

    /// Loads up to `limit` newest valid events in chronological order.
    #[allow(clippy::missing_errors_doc)]
    pub async fn load_recent(&self, limit: usize) -> Result<Vec<MessageEvent>, MessageStoreError> {
        let path = self.db_path.clone();
        task::spawn_blocking(move || -> Result<Vec<MessageEvent>, MessageStoreError> {
            let conn = Connection::open(path)?;
            let mut stmt =
                conn.prepare("SELECT event_json FROM messages ORDER BY id DESC LIMIT ?1")?;
            let limit = to_i64(limit)?;
            let rows = stmt.query_map(params![limit], |row| row.get::<_, String>(0))?;
            let mut events = Vec::new();
            for row in rows {
                let json = row?;
                if let Ok(event) = serde_json::from_str::<MessageEvent>(&json) {
                    events.push(event);
                }
            }
            events.reverse();
            Ok(events)
        })
        .await?
    }

    /// Inserts previously unseen events and returns those actually added.
    #[allow(clippy::missing_errors_doc)]
    pub async fn insert_events(
        &self,
        events: Vec<(MessageEvent, usize)>,
    ) -> Result<Vec<MessageEvent>, MessageStoreError> {
        let path = self.db_path.clone();
        task::spawn_blocking(move || -> Result<Vec<MessageEvent>, MessageStoreError> {
            if events.is_empty() {
                return Ok(Vec::new());
            }

            let mut conn = Connection::open(path)?;
            let tx = conn.transaction()?;

            let mut inserted = Vec::new();
            {
                let mut stmt = tx.prepare(
                    "INSERT OR IGNORE INTO messages \
                    (provider, file_path, message_index, event_json) \
                    VALUES (?1, ?2, ?3, ?4)",
                )?;

                for (event, index) in events {
                    let json = serde_json::to_string(&event).map_err(MessageStoreError::Serde)?;
                    let index = to_i64(index)?;
                    let changes = stmt.execute(params![
                        provider_key(event.provider()),
                        event.file_path(),
                        index,
                        json,
                    ])?;
                    if changes > 0 {
                        inserted.push(event);
                    }
                }
            }

            tx.commit()?;
            Ok(inserted)
        })
        .await?
    }

    /// Inserts one event unless its provider, path, and index already exist.
    #[allow(clippy::missing_errors_doc)]
    pub async fn insert_event(
        &self,
        event: MessageEvent,
        index: usize,
    ) -> Result<bool, MessageStoreError> {
        let inserted = self.insert_events(vec![(event, index)]).await?;
        Ok(!inserted.is_empty())
    }
}

const fn provider_key(provider: Provider) -> &'static str {
    match provider {
        Provider::Claude => "Claude",
        Provider::Codex => "Codex",
        Provider::Copilot => "Copilot",
        Provider::Gemini => "Gemini",
        Provider::OpenCode => "OpenCode",
        Provider::Droid => "Droid",
        Provider::Cursor => "Cursor",
    }
}

fn to_i64(value: usize) -> Result<i64, MessageStoreError> {
    i64::try_from(value).map_err(|err| {
        MessageStoreError::Sql(rusqlite::Error::ToSqlConversionFailure(Box::new(err)))
    })
}
