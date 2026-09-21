//! Verifies SQLite message persistence, ordering, limits, and deduplication.

use message_extractor::{MessageRole, Provider, SimpleMessage};
use message_watcher::{MessageEvent, MessageStore};
use tempfile::tempdir;

fn build_message(content: &str, role: MessageRole) -> SimpleMessage {
    SimpleMessage {
        role,
        content: content.to_string(),
        timestamp: None,
    }
}

fn build_event(
    provider: Provider,
    file_path: &str,
    content: &str,
    role: MessageRole,
) -> MessageEvent {
    MessageEvent::new(
        provider,
        file_path.to_string(),
        build_message(content, role),
    )
}

#[tokio::test]
async fn message_store_persists_and_loads_events() {
    let temp_dir = tempdir().expect("tempdir should be created");
    let db_path = temp_dir.path().join("messages.db");
    let store = MessageStore::new(db_path);

    store.init().await.expect("store init should succeed");

    let event_a = build_event(
        Provider::Claude,
        "session/a.jsonl",
        "hello",
        MessageRole::User,
    );
    let event_b = build_event(
        Provider::Claude,
        "session/a.jsonl",
        "response",
        MessageRole::Assistant,
    );

    let inserted = store
        .insert_events(vec![(event_a.clone(), 0), (event_b.clone(), 1)])
        .await
        .expect("insert_events should succeed");
    assert_eq!(inserted.len(), 2);

    let loaded = store.load_all().await.expect("load_all should succeed");
    assert_eq!(loaded.len(), 2);
    assert_eq!(loaded[0].message().content, "hello");
    assert_eq!(loaded[1].message().content, "response");
}

#[tokio::test]
async fn message_store_deduplicates_by_provider_file_and_index() {
    let temp_dir = tempdir().expect("tempdir should be created");
    let db_path = temp_dir.path().join("messages.db");
    let store = MessageStore::new(db_path);

    store.init().await.expect("store init should succeed");

    let event = build_event(
        Provider::Claude,
        "session/a.jsonl",
        "hello",
        MessageRole::User,
    );
    let inserted = store
        .insert_event(event.clone(), 0)
        .await
        .expect("insert_event should succeed");
    assert!(inserted);

    let duplicate = store
        .insert_event(event, 0)
        .await
        .expect("duplicate insert should succeed");
    assert!(!duplicate);

    let different_file = build_event(
        Provider::Claude,
        "session/b.jsonl",
        "hello",
        MessageRole::User,
    );
    let inserted_other = store
        .insert_event(different_file, 0)
        .await
        .expect("insert for different file should succeed");
    assert!(inserted_other);

    let loaded = store.load_all().await.expect("load_all should succeed");
    assert_eq!(loaded.len(), 2);
}

#[tokio::test]
async fn message_store_loads_recent_messages_in_order() {
    let temp_dir = tempdir().expect("tempdir should be created");
    let db_path = temp_dir.path().join("messages.db");
    let store = MessageStore::new(db_path);

    store.init().await.expect("store init should succeed");

    let event_a = build_event(
        Provider::Claude,
        "session/a.jsonl",
        "one",
        MessageRole::User,
    );
    let event_b = build_event(
        Provider::Claude,
        "session/a.jsonl",
        "two",
        MessageRole::Assistant,
    );
    let event_c = build_event(
        Provider::Claude,
        "session/a.jsonl",
        "three",
        MessageRole::User,
    );

    store
        .insert_events(vec![(event_a, 0), (event_b, 1), (event_c, 2)])
        .await
        .expect("insert_events should succeed");

    let recent = store
        .load_recent(2)
        .await
        .expect("load_recent should succeed");
    assert_eq!(recent.len(), 2);
    assert_eq!(recent[0].message().content, "two");
    assert_eq!(recent[1].message().content, "three");
}
