//! Event broadcasting for Server-Sent Events
//!
//! Manages the broadcast channel for sending messages to SSE clients.

use crate::MessageEvent;
use tokio::sync::broadcast;

/// Manages broadcasting of message events to SSE clients
///
/// Wraps a Tokio broadcast channel to send events to multiple
/// concurrent subscribers.
#[derive(Clone)]
pub struct EventBroadcaster {
    tx: broadcast::Sender<MessageEvent>,
}

impl EventBroadcaster {
    /// Create a new event broadcaster with the specified capacity
    ///
    /// # Arguments
    ///
    /// * `capacity` - Maximum number of messages to buffer per subscriber
    ///
    /// # Returns
    ///
    /// A tuple of (broadcaster, initial receiver)
    pub fn new(capacity: usize) -> (Self, broadcast::Receiver<MessageEvent>) {
        let (tx, rx) = broadcast::channel(capacity);
        (Self { tx }, rx)
    }

    /// Broadcast a message event to all subscribers
    ///
    /// # Errors
    ///
    /// Returns an error if there are no active subscribers.
    /// This is typically not a problem - it just means no clients are connected.
    pub fn broadcast(
        &self,
        event: MessageEvent,
    ) -> Result<usize, broadcast::error::SendError<MessageEvent>> {
        self.tx.send(event)
    }

    /// Create a new subscriber to this broadcaster
    ///
    /// Returns a receiver that will receive all future broadcasts.
    pub fn subscribe(&self) -> broadcast::Receiver<MessageEvent> {
        self.tx.subscribe()
    }

    /// Get the sender for use in other contexts
    ///
    /// Returns a clone of the underlying broadcast sender.
    pub fn sender(&self) -> broadcast::Sender<MessageEvent> {
        self.tx.clone()
    }

    /// Get the number of active receivers
    pub fn receiver_count(&self) -> usize {
        self.tx.receiver_count()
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

    #[tokio::test]
    async fn test_broadcast_to_subscriber() {
        let (broadcaster, mut rx) = EventBroadcaster::new(10);
        let event = create_test_event();

        broadcaster.broadcast(event.clone()).ok();

        let received = rx.recv().await.unwrap();
        assert_eq!(received.provider(), event.provider());
    }

    #[tokio::test]
    async fn test_multiple_subscribers() {
        let (broadcaster, mut rx1) = EventBroadcaster::new(10);
        let mut rx2 = broadcaster.subscribe();
        let event = create_test_event();

        broadcaster.broadcast(event).ok();

        // Both receivers should get the message
        assert!(rx1.recv().await.is_ok());
        assert!(rx2.recv().await.is_ok());
    }

    #[tokio::test]
    async fn test_broadcast_with_no_subscribers() {
        let (broadcaster, rx) = EventBroadcaster::new(10);
        drop(rx); // Drop the initial receiver

        let event = create_test_event();
        let result = broadcaster.broadcast(event);

        // Should error because no subscribers
        assert!(result.is_err());
    }

    #[test]
    fn test_receiver_count() {
        let (broadcaster, _rx1) = EventBroadcaster::new(10);
        assert_eq!(broadcaster.receiver_count(), 1);

        let _rx2 = broadcaster.subscribe();
        assert_eq!(broadcaster.receiver_count(), 2);
    }
}
