//! Watches provider sessions and exposes extracted messages over HTTP and SSE.

mod config;
mod event;
mod event_broadcaster;
mod extractor;
mod file_state_store;
mod incremental_reader;
mod message_history;
mod message_store;
mod provider_resolver;
pub mod sanitizer;
mod server;
mod state;
mod types;
mod watcher;
mod watcher_state;

pub use config::WatcherConfig;
pub use event::MessageEvent;
pub use event_broadcaster::EventBroadcaster;
pub use extractor::extract_new_messages;
pub use file_state_store::FileStateStore;
pub use incremental_reader::read_jsonl_from_offset;
pub use message_history::MessageHistory;
pub use message_store::{MessageStore, MessageStoreError};
pub use provider_resolver::ProviderResolver;
pub use sanitizer::PathSanitizer;
pub use server::create_router;
pub use state::FileState;
pub use types::{FileOffset, MessageCount, SanitizedPath};
pub use watcher::WatcherState as LegacyWatcherState;
pub use watcher_state::{Configured, Initialized, Running, Unconfigured, WatcherState};
