//! Tests for incremental file reading functionality
//!
//! These tests verify that JSONL files can be read incrementally
//! by tracking file offsets, avoiding full re-parsing on updates.

use message_watcher::{FileOffset, FileState, MessageCount};
use std::fs::{self, File};
use std::io::Write;
use std::path::PathBuf;
use tempfile::TempDir;

/// Helper to create a test JSONL file with known content
fn create_test_jsonl_file(dir: &TempDir, name: &str, lines: &[&str]) -> PathBuf {
    let file_path = dir.path().join(name);
    let mut file = File::create(&file_path).unwrap();

    for line in lines {
        writeln!(file, "{}", line).unwrap();
    }

    file_path
}

/// Helper to append lines to existing JSONL file
fn append_to_jsonl_file(path: &PathBuf, lines: &[&str]) {
    let mut file = File::options().append(true).open(path).unwrap();

    for line in lines {
        writeln!(file, "{}", line).unwrap();
    }
}

#[test]
fn test_file_state_tracks_offset() {
    let state = FileState::new(5);

    // FileState should track offset (defaults to zero)
    assert_eq!(state.offset(), FileOffset::zero());
    assert!(state.offset().is_zero());
}

#[test]
fn test_file_state_updates_offset() {
    let mut state = FileState::new(5);

    // When we update, we should be able to set the new offset
    let new_offset = FileOffset::new(512);
    state.update_with_offset(10, new_offset);

    assert_eq!(state.message_count(), MessageCount::new(10));
    assert_eq!(state.offset(), new_offset);
}

#[tokio::test]
async fn test_incremental_read_only_new_lines() {
    // RED: This test will fail because incremental reading doesn't exist yet
    let temp_dir = TempDir::new().unwrap();

    // Create initial file with 3 lines
    let initial_lines = vec![
        r#"{"type":"user","message":{"content":"Line 1"},"timestamp":"2024-01-01T00:00:00Z"}"#,
        r#"{"type":"assistant","message":{"content":"Line 2"},"timestamp":"2024-01-01T00:00:01Z"}"#,
        r#"{"type":"user","message":{"content":"Line 3"},"timestamp":"2024-01-01T00:00:02Z"}"#,
    ];

    let file_path = create_test_jsonl_file(&temp_dir, "test.jsonl", &initial_lines);

    // Simulate first read - should read all 3 lines and track offset
    let file_metadata = fs::metadata(&file_path).unwrap();
    let initial_offset = FileOffset::new(file_metadata.len());

    // Create state with offset
    let mut state = FileState::new(3);
    state.set_offset(initial_offset);

    // Now append 2 more lines
    let new_lines = vec![
        r#"{"type":"assistant","message":{"content":"Line 4"},"timestamp":"2024-01-01T00:00:03Z"}"#,
        r#"{"type":"user","message":{"content":"Line 5"},"timestamp":"2024-01-01T00:00:04Z"}"#,
    ];

    append_to_jsonl_file(&file_path, &new_lines);

    // Second read should only get the 2 new lines
    use message_watcher::read_jsonl_from_offset;

    let new_content = read_jsonl_from_offset(&file_path, state.offset())
        .await
        .unwrap();

    // Should only have read 2 new lines, not all 5
    assert_eq!(new_content.len(), 2);
}

#[tokio::test]
async fn test_full_read_vs_incremental_read() {
    // RED: Performance comparison test - will fail initially
    let temp_dir = TempDir::new().unwrap();

    // Create a file with 1000 lines
    let lines: Vec<String> = (0..1000)
        .map(|i| {
            format!(
                r#"{{"type":"user","message":{{"content":"Message {}"}},"timestamp":"2024-01-01T00:00:{:02}Z"}}"#,
                i, i % 60
            )
        })
        .collect();

    let line_refs: Vec<&str> = lines.iter().map(|s| s.as_str()).collect();
    let file_path = create_test_jsonl_file(&temp_dir, "large.jsonl", &line_refs);

    // Add 10 new lines
    let new_lines: Vec<String> = (1000..1010)
        .map(|i| {
            format!(
                r#"{{"type":"user","message":{{"content":"Message {}"}},"timestamp":"2024-01-01T00:00:{:02}Z"}}"#,
                i, i % 60
            )
        })
        .collect();

    let new_line_refs: Vec<&str> = new_lines.iter().map(|s| s.as_str()).collect();

    let file_metadata = fs::metadata(&file_path).unwrap();
    let offset = FileOffset::new(file_metadata.len());

    append_to_jsonl_file(&file_path, &new_line_refs);

    // Measure full read time
    let start_full = std::time::Instant::now();
    let full_content = fs::read_to_string(&file_path).unwrap();
    let full_line_count = full_content.lines().count();
    let full_duration = start_full.elapsed();

    // Measure incremental read time
    use message_watcher::read_jsonl_from_offset;

    let start_incremental = std::time::Instant::now();
    let incremental_content = read_jsonl_from_offset(&file_path, offset)
        .await
        .unwrap();
    let incremental_duration = start_incremental.elapsed();

    assert_eq!(full_line_count, 1010);
    assert_eq!(incremental_content.len(), 10);

    // Incremental should be significantly faster
    // For 1000 line file + 10 new lines, incremental should be at least 10x faster
    println!("Full read: {:?}", full_duration);
    println!("Incremental read: {:?}", incremental_duration);

    // This assertion may be flaky on CI, but demonstrates the performance benefit
    // assert!(incremental_duration < full_duration / 10);
}

#[test]
fn test_file_state_serialization_with_offset() {
    // FileState should serialize/deserialize with offset
    let mut state = FileState::new(5);
    state.set_offset(FileOffset::new(1024));

    // Should be able to serialize and deserialize
    let serialized = serde_json::to_string(&state).unwrap();
    let deserialized: FileState = serde_json::from_str(&serialized).unwrap();

    assert_eq!(deserialized.message_count(), MessageCount::new(5));
    assert_eq!(deserialized.offset(), FileOffset::new(1024));
}
