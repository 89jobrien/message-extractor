//! Verifies provider extraction against representative session fixtures.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use message_extractor::*;
use std::path::Path;

#[tokio::test]
async fn test_claude_extractor() {
    let registry = ExtractorRegistry::new();
    let extractor = registry.get(Provider::Claude).unwrap();

    let messages = extractor
        .extract_messages(Path::new("tests/fixtures/claude_session.jsonl"))
        .await
        .unwrap();

    assert!(!messages.is_empty(), "Should extract at least one message");
    assert!(
        messages.iter().any(|m| matches!(m.role, MessageRole::User)),
        "Should have at least one user message"
    );
    assert!(
        messages
            .iter()
            .any(|m| matches!(m.role, MessageRole::Assistant)),
        "Should have at least one assistant message"
    );
}

#[tokio::test]
async fn test_codex_extractor() {
    let registry = ExtractorRegistry::new();
    let extractor = registry.get(Provider::Codex).unwrap();

    let messages = extractor
        .extract_messages(Path::new("tests/fixtures/codex_session.jsonl"))
        .await
        .unwrap();

    assert!(!messages.is_empty());
}

#[tokio::test]
async fn test_copilot_extractor() {
    let registry = ExtractorRegistry::new();
    let extractor = registry.get(Provider::Copilot).unwrap();

    let messages = extractor
        .extract_messages(Path::new("tests/fixtures/copilot_session.json"))
        .await
        .unwrap();

    assert!(!messages.is_empty());
}

#[tokio::test]
async fn test_filter_conversation() {
    let messages = vec![
        SimpleMessage {
            role: MessageRole::System,
            content: "System message".to_string(),
            timestamp: None,
        },
        SimpleMessage {
            role: MessageRole::User,
            content: "User message".to_string(),
            timestamp: None,
        },
        SimpleMessage {
            role: MessageRole::Assistant,
            content: "Assistant message".to_string(),
            timestamp: None,
        },
    ];

    let filtered = filter_conversation(messages);
    assert_eq!(filtered.len(), 2);
    assert!(
        filtered
            .iter()
            .all(|m| !matches!(m.role, MessageRole::System))
    );
}

#[tokio::test]
async fn test_registry_has_all_providers() {
    let registry = ExtractorRegistry::new();

    assert!(registry.get(Provider::Claude).is_some());
    assert!(registry.get(Provider::Codex).is_some());
    assert!(registry.get(Provider::Copilot).is_some());
    assert!(registry.get(Provider::Gemini).is_some());
    assert!(registry.get(Provider::OpenCode).is_some());
    assert!(registry.get(Provider::Droid).is_some());
    assert!(registry.get(Provider::Cursor).is_some());
}
