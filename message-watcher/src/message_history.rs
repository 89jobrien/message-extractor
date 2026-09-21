//! Message history storage and management
//!
//! Maintains a complete history of all messages seen by the watcher,
//! used for replaying to new SSE clients.

use crate::MessageEvent;
use std::collections::VecDeque;
use std::sync::Arc;
use tokio::sync::RwLock;

/// Manages the complete message history
///
/// Stores messages up to a configurable limit, removing oldest messages when full.
/// This prevents unbounded memory growth while still allowing new clients to receive
/// recent message history when they connect.
#[derive(Clone)]
pub struct MessageHistory {
    messages: Arc<RwLock<VecDeque<MessageEvent>>>,
    max_size: usize,
}

impl MessageHistory {
    /// Create a new empty message history with a size limit
    ///
    /// When the history exceeds `max_size`, the oldest messages are removed.
    pub fn new(max_size: usize) -> Self {
        Self {
            messages: Arc::new(RwLock::new(VecDeque::new())),
            max_size,
        }
    }

    /// Append a single message to the history
    ///
    /// If the history is at max size, the oldest message is removed first.
    pub async fn append(&self, event: MessageEvent) {
        let mut messages = self.messages.write().await;
        messages.push_back(event);

        // Truncate from the front if we exceed max size
        while messages.len() > self.max_size {
            messages.pop_front();
        }
        drop(messages);
    }

    /// Append multiple messages to the history
    ///
    /// If the history exceeds max size, oldest messages are removed.
    pub async fn append_batch(&self, events: Vec<MessageEvent>) {
        let mut messages = self.messages.write().await;
        messages.extend(events);

        // Truncate from the front if we exceed max size
        while messages.len() > self.max_size {
            messages.pop_front();
        }
        drop(messages);
    }

    /// Get all messages in the history
    ///
    /// Returns a cloned vector of all stored messages.
    pub async fn all(&self) -> Vec<MessageEvent> {
        self.messages.read().await.iter().cloned().collect()
    }

    /// Returns up to `limit` newest events in chronological order.
    pub async fn recent(&self, limit: usize) -> Vec<MessageEvent> {
        if limit == 0 {
            return Vec::new();
        }

        let messages = self.messages.read().await;
        let len = messages.len();
        if limit >= len {
            return messages.iter().cloned().collect();
        }

        let start = len - limit;
        messages.iter().skip(start).cloned().collect()
    }

    /// Get the number of messages in the history
    pub async fn len(&self) -> usize {
        self.messages.read().await.len()
    }

    /// Check if the history is empty
    pub async fn is_empty(&self) -> bool {
        self.messages.read().await.is_empty()
    }

    /// Get a shared reference to the underlying messages Vec
    ///
    /// Useful for passing to SSE handlers that need the full history.
    pub fn shared_ref(&self) -> Arc<RwLock<VecDeque<MessageEvent>>> {
        Arc::clone(&self.messages)
    }
}

/// Default maximum number of messages retained in the in-memory history.
const DEFAULT_MAX_HISTORY_SIZE: usize = 10_000;

impl Default for MessageHistory {
    fn default() -> Self {
        Self::new(DEFAULT_MAX_HISTORY_SIZE)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use message_extractor::{MessageRole, Provider, SimpleMessage};

    fn create_test_event() -> MessageEvent {
        MessageEvent::new(
            Provider::Claude,
            "test.jsonl".to_string(),
            SimpleMessage {
                role: MessageRole::User,
                content: "test message".to_string(),
                timestamp: Some(Utc::now()),
            },
        )
    }

    fn create_event_with_content(content: &str) -> MessageEvent {
        MessageEvent::new(
            Provider::Claude,
            "test.jsonl".to_string(),
            SimpleMessage {
                role: MessageRole::User,
                content: content.to_string(),
                timestamp: Some(Utc::now()),
            },
        )
    }

    #[tokio::test]
    async fn test_new_history_is_empty() {
        let history = MessageHistory::new(100);

        assert!(history.is_empty().await);
        assert_eq!(history.len().await, 0);
    }

    #[tokio::test]
    async fn test_append_single_message() {
        let history = MessageHistory::new(100);
        let event = create_test_event();

        history.append(event).await;

        assert_eq!(history.len().await, 1);
        assert!(!history.is_empty().await);
    }

    #[tokio::test]
    async fn test_append_batch() {
        let history = MessageHistory::new(100);
        let events = vec![
            create_test_event(),
            create_test_event(),
            create_test_event(),
        ];

        history.append_batch(events).await;

        assert_eq!(history.len().await, 3);
    }

    #[tokio::test]
    async fn test_all_returns_cloned_messages() {
        let history = MessageHistory::new(100);
        let event = create_test_event();

        history.append(event).await;

        let all_messages = history.all().await;
        assert_eq!(all_messages.len(), 1);
    }

    #[tokio::test]
    async fn test_bounded_history_removes_oldest() {
        let history = MessageHistory::new(3); // Max 3 messages
        let events = vec![
            create_test_event(),
            create_test_event(),
            create_test_event(),
            create_test_event(),
        ];

        history.append_batch(events).await;

        // Should only keep the last 3 messages
        assert_eq!(history.len().await, 3);
    }

    #[tokio::test]
    async fn test_bounded_history_single_append() {
        let history = MessageHistory::new(2); // Max 2 messages

        history.append(create_test_event()).await;
        history.append(create_test_event()).await;
        history.append(create_test_event()).await;

        // Should only keep the last 2 messages
        assert_eq!(history.len().await, 2);
    }

    #[tokio::test]
    async fn test_recent_returns_last_n_in_order() {
        let history = MessageHistory::new(10);

        history.append(create_event_with_content("one")).await;
        history.append(create_event_with_content("two")).await;
        history.append(create_event_with_content("three")).await;
        history.append(create_event_with_content("four")).await;

        let recent = history.recent(2).await;
        assert_eq!(recent.len(), 2);
        assert_eq!(recent[0].message().content, "three");
        assert_eq!(recent[1].message().content, "four");
    }

    #[tokio::test]
    async fn test_recent_with_zero_limit_returns_empty() {
        let history = MessageHistory::new(10);
        history.append(create_event_with_content("one")).await;

        let recent = history.recent(0).await;
        assert!(recent.is_empty());
    }
}
