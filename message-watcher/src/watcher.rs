use crate::{extract_new_messages, FileState, MessageEvent, WatcherConfig};
use message_extractor::{ExtractorRegistry, Provider};
use notify::{Config, Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::sync::{broadcast, RwLock};
use tracing::{error, info, warn};

pub type StateMap = Arc<RwLock<HashMap<PathBuf, FileState>>>;

pub struct WatcherState {
    config: WatcherConfig,
    registry: Arc<ExtractorRegistry>,
    file_states: StateMap,
    event_tx: broadcast::Sender<MessageEvent>,
    messages: Arc<RwLock<Vec<MessageEvent>>>,
}

impl WatcherState {
    pub fn new(config: WatcherConfig) -> (Self, broadcast::Receiver<MessageEvent>) {
        let (tx, rx) = broadcast::channel(config.broadcast_capacity());

        let state = Self {
            config,
            registry: Arc::new(ExtractorRegistry::new()),
            file_states: Arc::new(RwLock::new(HashMap::new())),
            event_tx: tx,
            messages: Arc::new(RwLock::new(Vec::new())),
        };

        (state, rx)
    }

    pub fn event_sender(&self) -> broadcast::Sender<MessageEvent> {
        self.event_tx.clone()
    }

    pub fn messages(&self) -> Arc<RwLock<Vec<MessageEvent>>> {
        self.messages.clone()
    }

    pub fn file_states(&self) -> StateMap {
        self.file_states.clone()
    }

    pub fn config(&self) -> &WatcherConfig {
        &self.config
    }

    pub fn registry(&self) -> &ExtractorRegistry {
        &*self.registry
    }

    /// Determine which provider a file path belongs to
    pub fn provider_for_path(&self, path: &Path) -> Option<Provider> {
        for (provider, dir) in self.config.provider_paths() {
            if path.starts_with(dir) {
                return Some(*provider);
            }
        }
        None
    }

    /// Recursively find all session files in a directory
    fn find_session_files(dir: &Path) -> Vec<PathBuf> {
        let mut files = Vec::new();

        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.filter_map(Result::ok) {
                let path = entry.path();

                if path.is_dir() {
                    // Recurse into subdirectories
                    files.extend(Self::find_session_files(&path));
                } else if path.is_file() {
                    // Check for session file extensions
                    if let Some(ext) = path.extension() {
                        if ext == "jsonl" || ext == "json" {
                            files.push(path);
                        }
                    }
                }
            }
        }

        files
    }

    /// Initialize file states by scanning all provider directories recursively
    /// This populates the state map without sending events (fresh start)
    pub async fn initialize_file_states(&self) {
        info!("Initializing file states...");

        for (provider, dir) in self.config.provider_paths() {
            if !dir.exists() {
                warn!("Provider directory does not exist: {:?}", dir);
                continue;
            }

            info!("Scanning {:?} for session files...", dir);
            let session_files = Self::find_session_files(dir);
            info!("Found {} files for {:?}", session_files.len(), provider);

            for path in session_files {
                // Get extractor
                let extractor = match self.registry.get(*provider) {
                    Some(ext) => ext,
                    None => continue,
                };

                // Extract messages to get count and populate history
                match extractor.extract_messages(&path).await {
                    Ok(messages) => {
                        let message_count = messages.len();

                        // Store file state
                        let mut states = self.file_states.write().await;
                        states.insert(path.clone(), FileState::new(message_count));
                        drop(states); // Release lock before next async operation

                        // Add all messages to history for replay to new clients
                        let mut history = self.messages.write().await;
                        for message in messages {
                            let event = crate::MessageEvent::new(
                                *provider,
                                path.display().to_string(),
                                message,
                            );
                            history.push(event);
                        }
                        drop(history);

                        if message_count > 0 {
                            info!("Initialized {:?} with {} messages", path, message_count);
                        }
                    }
                    Err(e) => {
                        warn!("Failed to initialize {:?}: {}", path, e);
                    }
                }
            }
        }

        info!("File state initialization complete");
    }

    /// Handle a file system event for a specific file
    pub async fn handle_file_event(&self, path: &Path, provider: Provider) {
        info!("Handling file event: {:?}", path);

        // Get the extractor for this provider
        let extractor = match self.registry.get(provider) {
            Some(ext) => ext,
            None => {
                error!("No extractor found for provider: {:?}", provider);
                return;
            }
        };

        // Extract all messages from file
        let all_messages = match extractor.extract_messages(path).await {
            Ok(msgs) => msgs,
            Err(e) => {
                error!("Failed to extract messages from {:?}: {}", path, e);
                return;
            }
        };

        let current_count = all_messages.len();

        // Check previous state
        let states = self.file_states.read().await;
        let previous_count = states.get(path).map(|s| s.message_count()).unwrap_or(0);
        drop(states);

        // Extract new messages
        let new_messages = extract_new_messages(all_messages, previous_count);

        if new_messages.is_empty() {
            info!("No new messages in {:?}", path);
        } else {
            info!("Found {} new messages in {:?}", new_messages.len(), path);

            // Broadcast each new message
            for message in new_messages {
                let event = MessageEvent::new(
                    provider,
                    path.display().to_string(),
                    message,
                );

                // Store in message history
                self.messages.write().await.push(event.clone());

                if let Err(e) = self.event_tx.send(event) {
                    warn!("Failed to send event (no receivers?): {}", e);
                }
            }
        }

        // Update state
        let mut states = self.file_states.write().await;
        states
            .entry(path.to_path_buf())
            .and_modify(|s| s.update(current_count))
            .or_insert_with(|| FileState::new(current_count));
    }

    /// Run the file system watcher
    pub async fn run_watcher(self: Arc<Self>) -> notify::Result<()> {
        info!("Starting file system watcher...");

        // Initialize states first
        self.initialize_file_states().await;

        let (tx, mut rx) = tokio::sync::mpsc::channel(100);

        // Create notify watcher
        let mut watcher = RecommendedWatcher::new(
            move |res: notify::Result<Event>| {
                if let Ok(event) = res {
                    let _ = tx.blocking_send(event);
                }
            },
            Config::default(),
        )?;

        // Watch all provider directories
        for dir in self.config.provider_paths().values() {
            if dir.exists() {
                watcher.watch(dir, RecursiveMode::Recursive)?;
                info!("Watching directory: {:?}", dir);
            } else {
                warn!("Skipping non-existent directory: {:?}", dir);
            }
        }

        // Process events
        while let Some(event) = rx.recv().await {
            self.handle_event(event).await;
        }

        Ok(())
    }

    async fn handle_event(self: &Arc<Self>, event: Event) {
        match event.kind {
            EventKind::Create(_) | EventKind::Modify(_) => {
                for path in event.paths {
                    if !path.is_file() {
                        continue;
                    }

                    let provider = match self.provider_for_path(&path) {
                        Some(p) => p,
                        None => {
                            warn!("Unknown provider for path: {:?}", path);
                            continue;
                        }
                    };

                    let state = Arc::clone(self);
                    tokio::spawn(async move {
                        state.handle_file_event(&path, provider).await;
                    });
                }
            }
            _ => {}
        }
    }
}
