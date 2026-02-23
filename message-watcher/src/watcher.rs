use crate::{FileState, MessageEvent, WatcherConfig};
use message_extractor::ExtractorRegistry;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::{broadcast, RwLock};

pub type StateMap = Arc<RwLock<HashMap<PathBuf, FileState>>>;

pub struct WatcherState {
    config: WatcherConfig,
    registry: ExtractorRegistry,
    file_states: StateMap,
    event_tx: broadcast::Sender<MessageEvent>,
}

impl WatcherState {
    pub fn new(config: WatcherConfig) -> (Self, broadcast::Receiver<MessageEvent>) {
        let (tx, rx) = broadcast::channel(config.broadcast_capacity());

        let state = Self {
            config,
            registry: ExtractorRegistry::new(),
            file_states: Arc::new(RwLock::new(HashMap::new())),
            event_tx: tx,
        };

        (state, rx)
    }

    pub fn event_sender(&self) -> broadcast::Sender<MessageEvent> {
        self.event_tx.clone()
    }

    pub fn file_states(&self) -> StateMap {
        self.file_states.clone()
    }

    pub fn config(&self) -> &WatcherConfig {
        &self.config
    }

    pub fn registry(&self) -> &ExtractorRegistry {
        &self.registry
    }
}
