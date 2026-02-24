//! Type-safe newtypes for domain concepts
//!
//! These zero-cost abstractions prevent mixing up semantically different values.

use serde::{Deserialize, Serialize};
use std::fmt;

/// File byte offset for incremental reading
///
/// This newtype prevents accidentally using arbitrary u64 values
/// where a file offset is expected, providing compile-time safety.
///
/// # Examples
///
/// ```
/// use message_watcher::FileOffset;
///
/// let offset = FileOffset::new(1024);
/// assert_eq!(offset.as_u64(), 1024);
///
/// let zero = FileOffset::zero();
/// assert_eq!(zero.as_u64(), 0);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct FileOffset(u64);

impl FileOffset {
    /// Create a new file offset
    #[must_use]
    pub const fn new(offset: u64) -> Self {
        Self(offset)
    }

    /// Create a zero offset (beginning of file)
    #[must_use]
    pub const fn zero() -> Self {
        Self(0)
    }

    /// Get the underlying u64 value
    #[must_use]
    pub const fn as_u64(self) -> u64 {
        self.0
    }

    /// Check if this is a zero offset
    #[must_use]
    pub const fn is_zero(self) -> bool {
        self.0 == 0
    }
}

impl Default for FileOffset {
    fn default() -> Self {
        Self::zero()
    }
}

impl fmt::Display for FileOffset {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} bytes", self.0)
    }
}

impl From<u64> for FileOffset {
    fn from(offset: u64) -> Self {
        Self::new(offset)
    }
}

impl From<FileOffset> for u64 {
    fn from(offset: FileOffset) -> Self {
        offset.as_u64()
    }
}

/// Message count in a session file
///
/// This newtype prevents accidentally using arbitrary usize values
/// where a message count is expected, providing compile-time safety.
///
/// # Examples
///
/// ```
/// use message_watcher::MessageCount;
///
/// let count = MessageCount::new(42);
/// assert_eq!(count.as_usize(), 42);
///
/// let zero = MessageCount::zero();
/// assert_eq!(zero.as_usize(), 0);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct MessageCount(usize);

impl MessageCount {
    /// Create a new message count
    #[must_use]
    pub const fn new(count: usize) -> Self {
        Self(count)
    }

    /// Create a zero count (empty file)
    #[must_use]
    pub const fn zero() -> Self {
        Self(0)
    }

    /// Get the underlying usize value
    #[must_use]
    pub const fn as_usize(self) -> usize {
        self.0
    }

    /// Check if this is a zero count
    #[must_use]
    pub const fn is_zero(self) -> bool {
        self.0 == 0
    }

    /// Increment the count by one
    #[must_use]
    pub const fn increment(self) -> Self {
        Self(self.0 + 1)
    }

    /// Add a delta to the count
    #[must_use]
    pub const fn add(self, delta: usize) -> Self {
        Self(self.0 + delta)
    }
}

impl Default for MessageCount {
    fn default() -> Self {
        Self::zero()
    }
}

impl fmt::Display for MessageCount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} messages", self.0)
    }
}

impl From<usize> for MessageCount {
    fn from(count: usize) -> Self {
        Self::new(count)
    }
}

impl From<MessageCount> for usize {
    fn from(count: MessageCount) -> Self {
        count.as_usize()
    }
}

/// Sanitized file path safe for logging and display
///
/// This newtype represents a file path that has been sanitized to remove
/// PII (personally identifiable information) like usernames and project names.
/// It cannot be accidentally mixed with raw `PathBuf` values.
///
/// # Examples
///
/// ```
/// use message_watcher::{SanitizedPath, PathSanitizer};
/// use std::path::Path;
///
/// let raw_path = Path::new("/Users/alice/projects/my-app/session.jsonl");
/// let sanitized = PathSanitizer::sanitize(raw_path);
/// let safe_path = SanitizedPath::new(sanitized);
///
/// assert_eq!(safe_path.as_str(), "session.jsonl");
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SanitizedPath(String);

impl SanitizedPath {
    /// Create a new sanitized path
    ///
    /// # Safety
    ///
    /// Caller must ensure the path has been sanitized via `PathSanitizer`.
    /// This is not a security boundary - just a type-level hint.
    #[must_use]
    pub const fn new(path: String) -> Self {
        Self(path)
    }

    /// Get the sanitized path as a string slice
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Convert to owned String
    #[must_use]
    pub fn into_string(self) -> String {
        self.0
    }
}

impl fmt::Display for SanitizedPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl AsRef<str> for SanitizedPath {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl From<String> for SanitizedPath {
    fn from(path: String) -> Self {
        Self::new(path)
    }
}

impl From<SanitizedPath> for String {
    fn from(path: SanitizedPath) -> Self {
        path.into_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_file_offset_zero_cost() {
        // Verify zero-cost abstraction - same size as underlying type
        assert_eq!(
            std::mem::size_of::<FileOffset>(),
            std::mem::size_of::<u64>()
        );
    }

    #[test]
    fn test_message_count_zero_cost() {
        // Verify zero-cost abstraction - same size as underlying type
        assert_eq!(
            std::mem::size_of::<MessageCount>(),
            std::mem::size_of::<usize>()
        );
    }

    #[test]
    fn test_sanitized_path_zero_cost() {
        // Verify zero-cost abstraction - same size as underlying type
        assert_eq!(
            std::mem::size_of::<SanitizedPath>(),
            std::mem::size_of::<String>()
        );
    }

    #[test]
    fn test_file_offset_operations() {
        let offset = FileOffset::new(1024);
        assert_eq!(offset.as_u64(), 1024);
        assert!(!offset.is_zero());

        let zero = FileOffset::zero();
        assert_eq!(zero.as_u64(), 0);
        assert!(zero.is_zero());
    }

    #[test]
    fn test_message_count_operations() {
        let count = MessageCount::new(42);
        assert_eq!(count.as_usize(), 42);
        assert!(!count.is_zero());

        let incremented = count.increment();
        assert_eq!(incremented.as_usize(), 43);

        let added = count.add(10);
        assert_eq!(added.as_usize(), 52);

        let zero = MessageCount::zero();
        assert_eq!(zero.as_usize(), 0);
        assert!(zero.is_zero());
    }

    #[test]
    fn test_sanitized_path_operations() {
        let path = SanitizedPath::new("session.jsonl".to_string());
        assert_eq!(path.as_str(), "session.jsonl");
        assert_eq!(path.to_string(), "session.jsonl");

        let owned = path.into_string();
        assert_eq!(owned, "session.jsonl");
    }

    #[test]
    fn test_file_offset_conversions() {
        let offset: FileOffset = 1024_u64.into();
        assert_eq!(offset.as_u64(), 1024);

        let value: u64 = offset.into();
        assert_eq!(value, 1024);
    }

    #[test]
    fn test_message_count_conversions() {
        let count: MessageCount = 42_usize.into();
        assert_eq!(count.as_usize(), 42);

        let value: usize = count.into();
        assert_eq!(value, 42);
    }

    #[test]
    fn test_sanitized_path_conversions() {
        let path: SanitizedPath = "session.jsonl".to_string().into();
        assert_eq!(path.as_str(), "session.jsonl");

        let value: String = path.into();
        assert_eq!(value, "session.jsonl");
    }

    #[test]
    fn test_file_offset_ordering() {
        let a = FileOffset::new(100);
        let b = FileOffset::new(200);

        assert!(a < b);
        assert!(b > a);
        assert_eq!(a, FileOffset::new(100));
    }

    #[test]
    fn test_message_count_ordering() {
        let a = MessageCount::new(10);
        let b = MessageCount::new(20);

        assert!(a < b);
        assert!(b > a);
        assert_eq!(a, MessageCount::new(10));
    }

    #[test]
    fn test_serde_transparency() {
        // FileOffset should serialize as u64
        let offset = FileOffset::new(1024);
        let json = serde_json::to_string(&offset).unwrap();
        assert_eq!(json, "1024");

        // MessageCount should serialize as usize
        let count = MessageCount::new(42);
        let json = serde_json::to_string(&count).unwrap();
        assert_eq!(json, "42");

        // SanitizedPath should serialize as String
        let path = SanitizedPath::new("session.jsonl".to_string());
        let json = serde_json::to_string(&path).unwrap();
        assert_eq!(json, "\"session.jsonl\"");
    }
}
