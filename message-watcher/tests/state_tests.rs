use std::time::SystemTime;

#[test]
fn test_file_state_creation() {
    use message_watcher::FileState;

    let state = FileState::new(5);
    assert_eq!(state.message_count(), 5);
    assert!(state.last_modified() <= SystemTime::now());
}

#[test]
fn test_file_state_update() {
    use message_watcher::FileState;

    let mut state = FileState::new(5);
    state.update(10);
    assert_eq!(state.message_count(), 10);
}
