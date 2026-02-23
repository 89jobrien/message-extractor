mod config;
mod event;
mod extractor;
mod state;
mod watcher;

pub use config::WatcherConfig;
pub use event::MessageEvent;
pub use extractor::extract_new_messages;
pub use state::FileState;
pub use watcher::WatcherState;
