//! Verifies selection of messages appended since the previous extraction.

use chrono::Utc;
use message_extractor::{MessageRole, SimpleMessage};

#[test]
fn test_extract_new_messages() {
    use message_watcher::extract_new_messages;

    let all_messages = vec![
        SimpleMessage {
            role: MessageRole::User,
            content: "Message 1".to_string(),
            timestamp: Some(Utc::now()),
        },
        SimpleMessage {
            role: MessageRole::Assistant,
            content: "Message 2".to_string(),
            timestamp: Some(Utc::now()),
        },
        SimpleMessage {
            role: MessageRole::User,
            content: "Message 3".to_string(),
            timestamp: Some(Utc::now()),
        },
    ];

    // Already seen 2 messages, should extract only the 3rd
    let new_messages = extract_new_messages(all_messages.clone(), 2);
    assert_eq!(new_messages.len(), 1);
    assert_eq!(new_messages[0].content, "Message 3");

    // No new messages
    let no_new = extract_new_messages(all_messages.clone(), 3);
    assert_eq!(no_new.len(), 0);

    // All messages are new
    let all_new = extract_new_messages(all_messages, 0);
    assert_eq!(all_new.len(), 3);
}
