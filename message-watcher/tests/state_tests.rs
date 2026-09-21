//! Verifies creation and message-count updates for per-file state.

use message_watcher::{FileState, MessageCount};
use std::time::SystemTime;

#[test]
fn test_file_state_creation() {
    let state = FileState::new(5);
    assert_eq!(state.message_count(), MessageCount::new(5));
    assert!(state.last_modified() <= SystemTime::now());
}

#[test]
fn test_file_state_update() {
    let mut state = FileState::new(5);
    state.update(10);
    assert_eq!(state.message_count(), MessageCount::new(10));
}
