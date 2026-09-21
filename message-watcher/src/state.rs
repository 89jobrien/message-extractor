//! Tracks each session file's message count, modification time, and read offset.

use crate::types::{FileOffset, MessageCount};
use serde::{Deserialize, Serialize};
use std::time::SystemTime;

/// File state tracking message count, modification time, and read offset
///
/// The offset field enables incremental reading of JSONL files by tracking
/// the byte position of the last read, avoiding full file re-parsing.
///
/// Uses newtype patterns for type safety:
/// - `MessageCount` prevents mixing up with arbitrary usize values
/// - `FileOffset` prevents mixing up with arbitrary u64 values
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileState {
    message_count: MessageCount,
    #[serde(with = "system_time_serde")]
    last_modified: SystemTime,
    /// Byte offset in the file after last read (for incremental JSONL reading)
    #[serde(default)]
    offset: FileOffset,
}

impl FileState {
    /// Create a new file state with given message count and zero offset
    pub fn new(message_count: impl Into<MessageCount>) -> Self {
        Self {
            message_count: message_count.into(),
            last_modified: SystemTime::now(),
            offset: FileOffset::zero(),
        }
    }

    /// Get the current message count
    pub const fn message_count(&self) -> MessageCount {
        self.message_count
    }

    /// Get the last modified time
    pub const fn last_modified(&self) -> SystemTime {
        self.last_modified
    }

    /// Get the current file offset
    pub const fn offset(&self) -> FileOffset {
        self.offset
    }

    /// Set the file offset
    pub const fn set_offset(&mut self, offset: FileOffset) {
        self.offset = offset;
    }

    /// Update message count (keeps existing offset)
    pub fn update(&mut self, new_count: impl Into<MessageCount>) {
        self.message_count = new_count.into();
        self.last_modified = SystemTime::now();
    }

    /// Update both message count and offset
    pub fn update_with_offset(
        &mut self,
        new_count: impl Into<MessageCount>,
        new_offset: FileOffset,
    ) {
        self.message_count = new_count.into();
        self.offset = new_offset;
        self.last_modified = SystemTime::now();
    }
}

/// Custom serialization for `SystemTime`
mod system_time_serde {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    use std::time::{Duration, SystemTime, UNIX_EPOCH};

    /// Serializes a system time as seconds since the Unix epoch.
    pub fn serialize<S>(time: &SystemTime, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let duration = time
            .duration_since(UNIX_EPOCH)
            .unwrap_or(Duration::from_secs(0));
        duration.as_secs().serialize(serializer)
    }

    /// Deserializes Unix-epoch seconds into a system time.
    pub fn deserialize<'de, D>(deserializer: D) -> Result<SystemTime, D::Error>
    where
        D: Deserializer<'de>,
    {
        let secs = u64::deserialize(deserializer)?;
        Ok(UNIX_EPOCH + Duration::from_secs(secs))
    }
}
