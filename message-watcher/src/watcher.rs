use crate::{
    extract_new_messages, sanitizer::PathSanitizer, EventBroadcaster, FileOffset, FileState,
    FileStateStore, MessageEvent, MessageHistory, ProviderResolver, WatcherConfig,
};
use message_extractor::{ExtractorRegistry, Provider};
use notify::{Config, Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::sync::{broadcast, Semaphore};
use tracing::{error, info, warn};

/// Main watcher state composed of focused components
///
/// Each component has a single responsibility:
/// - `file_state_store`: Tracks file states (message counts, timestamps)
/// - `message_history`: Stores complete message history for replay
/// - `broadcaster`: Broadcasts events to SSE clients
/// - `resolver`: Maps file paths to providers
/// - `registry`: Provides message extractors
pub struct WatcherState {
    config: WatcherConfig,
    registry: Arc<ExtractorRegistry>,
    file_state_store: FileStateStore,
    broadcaster: EventBroadcaster,
    message_history: MessageHistory,
    resolver: ProviderResolver,
    task_semaphore: Arc<Semaphore>,
}

impl WatcherState {
    /// Create a new watcher state with all components initialized
    pub fn new(config: &WatcherConfig) -> (Self, broadcast::Receiver<MessageEvent>) {
        let (broadcaster, rx) = EventBroadcaster::new(config.broadcast_capacity());
        let resolver = ProviderResolver::new(config);
        let task_semaphore = Arc::new(Semaphore::new(config.max_concurrent_tasks()));

        let state = Self {
            config: config.clone(),
            registry: Arc::new(ExtractorRegistry::new()),
            file_state_store: FileStateStore::new(),
            broadcaster,
            message_history: MessageHistory::new(config.max_history_size()),
            resolver,
            task_semaphore,
        };

        (state, rx)
    }

    /// Get the broadcast sender for SSE
    pub fn event_sender(&self) -> broadcast::Sender<MessageEvent> {
        self.broadcaster.sender()
    }

    /// Get shared reference to message history for SSE
    pub fn messages(&self) -> Arc<tokio::sync::RwLock<std::collections::VecDeque<MessageEvent>>> {
        self.message_history.shared_ref()
    }

    /// Get the configuration
    pub const fn config(&self) -> &WatcherConfig {
        &self.config
    }

    /// Get the extractor registry
    pub fn registry(&self) -> &ExtractorRegistry {
        &self.registry
    }

    /// Determine which provider a file path belongs to
    pub fn provider_for_path(&self, path: &Path) -> Option<Provider> {
        self.resolver.provider_for_path(path)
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
                warn!(
                    provider = ?provider,
                    directory = %dir.display(),
                    "Provider directory does not exist"
                );
                continue;
            }

            info!(
                provider = ?provider,
                "Scanning for session files"
            );
            let session_files = Self::find_session_files(dir);
            info!(
                provider = ?provider,
                file_count = session_files.len(),
                "Found session files"
            );

            for path in session_files {
                // Get extractor
                let Some(extractor) = self.registry.get(*provider) else {
                    continue;
                };

                // Extract messages to get count and populate history
                match extractor.extract_messages(&path).await {
                    Ok(messages) => {
                        let message_count = messages.len();

                        // Get current file offset for incremental reading
                        let file_offset = fs::metadata(&path)
                            .map_or_else(|_| FileOffset::zero(), |m| FileOffset::new(m.len()));

                        // Store file state with offset tracking
                        let mut state = FileState::new(message_count);
                        state.set_offset(file_offset);
                        self.file_state_store
                            .update(path.clone(), state)
                            .await;

                        // Add all messages to history for replay to new clients
                        let events: Vec<_> = messages
                            .into_iter()
                            .map(|message| {
                                MessageEvent::new(*provider, PathSanitizer::sanitize(&path), message)
                            })
                            .collect();

                        self.message_history.append_batch(events).await;

                        if message_count > 0 {
                            info!(
                                file = %PathSanitizer::sanitize(&path),
                                message_count = message_count,
                                provider = ?provider,
                                "File initialized"
                            );
                        }
                    }
                    Err(e) => {
                        warn!(
                            file = %PathSanitizer::sanitize(&path),
                            error = %e,
                            "Failed to initialize file"
                        );
                    }
                }
            }
        }

        info!("File state initialization complete");
    }

    /// Handle a file system event for a specific file
    pub async fn handle_file_event(&self, path: &Path, provider: Provider) {
        info!(
            file = %PathSanitizer::sanitize(path),
            provider = ?provider,
            "Handling file event"
        );

        // Get the extractor for this provider
        let Some(extractor) = self.registry.get(provider) else {
            error!(
                provider = ?provider,
                "No extractor found for provider"
            );
            return;
        };

        // Extract all messages from file
        let all_messages = match extractor.extract_messages(path).await {
            Ok(msgs) => msgs,
            Err(e) => {
                error!(
                    file = %PathSanitizer::sanitize(path),
                    error = %e,
                    "Failed to extract messages"
                );
                return;
            }
        };

        let current_count = all_messages.len();

        // Check previous state using the component
        let previous_count = self.file_state_store.message_count(path).await;

        // Extract new messages
        let new_messages = extract_new_messages(all_messages, previous_count);

        if new_messages.is_empty() {
            info!(
                file = %PathSanitizer::sanitize(path),
                "No new messages"
            );
        } else {
            info!(
                file = %PathSanitizer::sanitize(path),
                new_message_count = new_messages.len(),
                "Found new messages"
            );

            // Broadcast each new message
            for message in new_messages {
                let event = MessageEvent::new(
                    provider,
                    PathSanitizer::sanitize(path),
                    message,
                );

                // Store in message history using the component
                self.message_history.append(event.clone()).await;

                // Broadcast to SSE clients using the component
                if let Err(e) = self.broadcaster.broadcast(event) {
                    warn!(
                        error = %e,
                        "Failed to send event (no receivers?)"
                    );
                }
            }
        }

        // Track file offset for incremental reading (infrastructure for future optimization)
        // Get current file size to use as offset for next read
        let file_offset = match fs::metadata(path) {
            Ok(metadata) => FileOffset::new(metadata.len()),
            Err(e) => {
                warn!(
                    file = %PathSanitizer::sanitize(path),
                    error = %e,
                    "Failed to get file metadata, offset tracking unavailable"
                );
                FileOffset::zero()
            }
        };

        // Update state with both message count and file offset
        if let Some(mut existing_state) = self.file_state_store.get(path).await {
            existing_state.update_with_offset(current_count, file_offset);
            self.file_state_store
                .update(path.to_path_buf(), existing_state)
                .await;
        } else {
            let mut new_state = FileState::new(current_count);
            new_state.set_offset(file_offset);
            self.file_state_store
                .update(path.to_path_buf(), new_state)
                .await;
        }
    }

    /// Run the file system watcher
    ///
    /// Initializes file states by scanning all provider directories, then starts
    /// watching for file system events. Processes create and modify events by
    /// extracting new messages and broadcasting them via SSE.
    ///
    /// # Errors
    ///
    /// Returns an error if:
    /// - The notify watcher cannot be created
    /// - Watching a directory fails (e.g., permission denied, path doesn't exist)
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

        // Watch all provider directories using the resolver
        for dir in self.resolver.directories() {
            if dir.exists() {
                watcher.watch(dir, RecursiveMode::Recursive)?;
                info!(
                    directory = %dir.display(),
                    "Watching directory"
                );
            } else {
                warn!(
                    directory = %dir.display(),
                    "Skipping non-existent directory"
                );
            }
        }

        // Process events
        while let Some(event) = rx.recv().await {
            self.handle_event(event).await;
        }

        Ok(())
    }

    #[allow(clippy::unused_async)]
    async fn handle_event(self: &Arc<Self>, event: Event) {
        match event.kind {
            EventKind::Create(_) | EventKind::Modify(_) => {
                for path in event.paths {
                    if !path.is_file() {
                        continue;
                    }

                    let Some(provider) = self.provider_for_path(&path) else {
                        warn!(
                            file = %PathSanitizer::sanitize(&path),
                            "Unknown provider for path"
                        );
                        continue;
                    };

                    // Acquire semaphore permit to limit concurrent tasks
                    let semaphore = Arc::clone(&self.task_semaphore);
                    let state = Arc::clone(self);
                    tokio::spawn(async move {
                        // Acquire permit before processing (blocks if at max capacity)
                        let Ok(_permit) = semaphore.acquire().await else {
                            error!("Task semaphore closed unexpectedly");
                            return;
                        };
                        state.handle_file_event(&path, provider).await;
                        // Permit automatically released when _permit drops
                    });
                }
            }
            _ => {}
        }
    }
}
