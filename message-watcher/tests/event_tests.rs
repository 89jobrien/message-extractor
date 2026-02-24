use message_extractor::{MessageRole, Provider, SimpleMessage};
use chrono::Utc;

#[test]
#[allow(clippy::expect_used)]
fn test_message_event_serialization() {
    use message_watcher::MessageEvent;

    let msg = SimpleMessage {
        role: MessageRole::User,
        content: "Hello".to_string(),
        timestamp: Some(Utc::now()),
    };

    let event = MessageEvent::new(
        Provider::Claude,
        "/path/to/file.jsonl".to_string(),
        msg,
    );

    let json = serde_json::to_string(&event).expect("serialization should succeed");
    assert!(json.contains("Claude"));
    assert!(json.contains("Hello"));
}
