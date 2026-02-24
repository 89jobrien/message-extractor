//! File state storage and management
//!
//! Manages the state of watched files, tracking message counts and modification times.

use crate::FileState;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::sync::RwLock;

/// Manages file state tracking for the watcher
///
/// Stores and retrieves file states, providing thread-safe access
/// to message counts and last modification times.
#[derive(Clone)]
pub struct FileStateStore {
    states: Arc<RwLock<HashMap<PathBuf, FileState>>>,
}

impl FileStateStore {
    /// Create a new empty file state store
    pub fn new() -> Self {
        Self {
            states: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Get the current state for a file
    ///
    /// Returns `None` if the file has not been seen before.
    pub async fn get(&self, path: &Path) -> Option<FileState> {
        self.states.read().await.get(path).cloned()
    }

    /// Update the state for a file
    ///
    /// Creates a new entry if the file hasn't been seen before.
    pub async fn update(&self, path: PathBuf, state: FileState) {
        self.states.write().await.insert(path, state);
    }

    /// Get the message count for a file
    ///
    /// Returns 0 if the file hasn't been seen before.
    pub async fn message_count(&self, path: &Path) -> usize {
        self.states
            .read()
            .await
            .get(path)
            .map_or(0, |state| state.message_count().as_usize())
    }

    /// Update or insert a file state using entry API
    ///
    /// The updater function receives a mutable reference to the file state if it exists,
    /// or returns a new FileState to insert if it doesn't exist.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// // Update existing or insert new with count 1
    /// store.update_or_insert(path, |state| {
    ///     state.map_or_else(|| FileState::new(1), |s| {
    ///         s.increment_count();
    ///         s.clone()
    ///     })
    /// }).await;
    /// ```
    #[allow(clippy::significant_drop_tightening)]
    pub async fn update_or_insert<F>(&self, path: PathBuf, updater: F)
    where
        F: FnOnce(Option<&mut FileState>) -> FileState,
    {
        let mut states = self.states.write().await;
        match states.get_mut(&path) {
            Some(state) => {
                let updated = updater(Some(state));
                *state = updated;
            }
            None => {
                let new_state = updater(None);
                states.insert(path, new_state);
            }
        }
    }

    /// Get the underlying states map for batch operations
    ///
    /// Returns a read guard to the entire state map.
    pub async fn read_all(&self) -> tokio::sync::RwLockReadGuard<'_, HashMap<PathBuf, FileState>> {
        self.states.read().await
    }
}

impl Default for FileStateStore {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_new_store_is_empty() {
        let store = FileStateStore::new();
        let path = PathBuf::from("/test/path.jsonl");

        assert_eq!(store.message_count(&path).await, 0);
        assert!(store.get(&path).await.is_none());
    }

    #[tokio::test]
    async fn test_update_and_retrieve() {
        let store = FileStateStore::new();
        let path = PathBuf::from("/test/path.jsonl");
        let state = FileState::new(5);

        store.update(path.clone(), state).await;

        assert_eq!(store.message_count(&path).await, 5);
        assert!(store.get(&path).await.is_some());
    }

    #[tokio::test]
    async fn test_message_count_defaults_to_zero() {
        let store = FileStateStore::new();
        let unknown_path = PathBuf::from("/unknown/file.jsonl");

        assert_eq!(store.message_count(&unknown_path).await, 0);
    }
}
