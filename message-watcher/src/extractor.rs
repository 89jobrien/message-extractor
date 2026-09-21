//! Selects newly appended messages from a complete extraction result.

use message_extractor::SimpleMessage;

/// Extract messages that are new (not yet seen based on previous count)
pub fn extract_new_messages(
    all_messages: Vec<SimpleMessage>,
    previous_count: usize,
) -> Vec<SimpleMessage> {
    all_messages.into_iter().skip(previous_count).collect()
}
