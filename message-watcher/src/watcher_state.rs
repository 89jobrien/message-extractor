//! Type-state pattern for `WatcherState` lifecycle safety
//!
//! This module implements a compile-time state machine for the watcher lifecycle:
//!
//! ```text
//! Unconfigured --[with_registry]--> Configured --[initialize]--> Initialized --[run]--> Running
//! ```
//!
//! Each state transition consumes `self` and returns the next state, preventing:
//! - Running a watcher without configuring extractors (compile error)
//! - Initializing file states multiple times (compile error)
//! - Accessing methods not valid for the current state (compile error)

use crate::{
    extract_new_messages, sanitizer::PathSanitizer, EventBroadcaster, FileOffset, FileState,
    FileStateStore, MessageEvent, MessageHistory, MessageStore, ProviderResolver, WatcherConfig,
};

/// Capacity of the internal mpsc channel used to relay notify events to the async task.
const NOTIFY_CHANNEL_CAPACITY: usize = 100;
use message_extractor::{ExtractorRegistry, Provider};
use notify::{Config, Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::marker::PhantomData;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::sync::{broadcast, Semaphore};
use tracing::{error, info, warn};

/// Type-state: Watcher created but no extractors configured
///
/// In this state, the registry is empty and the watcher cannot process files.
pub struct Unconfigured;

/// Type-state: Extractors configured, ready to initialize
///
/// In this state, the registry has been populated with extractors.
pub struct Configured;

/// Type-state: File states initialized, ready to run
///
/// In this state, all existing files have been scanned and state populated.
pub struct Initialized;

/// Type-state: Watcher actively running
///
/// In this state, the file system watcher is active and processing events.
pub struct Running;

/// Main watcher state with type-state pattern
///
/// The `State` parameter tracks the lifecycle phase at compile time.
/// Each state has different methods available, enforcing correct usage.
pub struct WatcherState<State = Unconfigured> {
    config: WatcherConfig,
    registry: Option<Arc<ExtractorRegistry>>,
    file_state_store: FileStateStore,
    broadcaster: EventBroadcaster,
    message_history: MessageHistory,
    message_store: MessageStore,
    resolver: ProviderResolver,
    task_semaphore: Arc<Semaphore>,
    /// Watcher is only present in Running state to keep it alive
    /// This field is never accessed but must be kept to maintain the watcher's lifetime
    #[allow(dead_code)]
    watcher: Option<RecommendedWatcher>,
    _state: PhantomData<State>,
}

/// Methods available in ALL states
impl<State> WatcherState<State> {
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

    /// Get the extractor registry (if configured)
    pub fn registry(&self) -> Option<&ExtractorRegistry> {
        self.registry.as_deref()
    }

    /// Determine which provider a file path belongs to
    pub fn provider_for_path(&self, path: &Path) -> Option<Provider> {
        self.resolver.provider_for_path(path)
    }

    /// Recursively find all session files in a directory
    fn find_session_files(
        dir: &Path,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Vec<PathBuf>> + Send + '_>> {
        Box::pin(async move {
            let mut files = Vec::new();

            if let Ok(mut entries) = tokio::fs::read_dir(dir).await {
                while let Ok(Some(entry)) = entries.next_entry().await {
                    let path = entry.path();

                    if path.is_dir() {
                        files.extend(Self::find_session_files(&path).await);
                    } else if path.is_file() {
                        if let Some(ext) = path.extension() {
                            if ext == "jsonl" || ext == "json" {
                                files.push(path);
                            }
                        }
                    }
                }
            }

            files
        })
    }
}

/// Methods available ONLY in Unconfigured state
impl WatcherState<Unconfigured> {
    /// Create a new watcher state (unconfigured)
    ///
    /// Returns the watcher in `Unconfigured` state and a broadcast receiver.
    /// You MUST call `with_registry()` next to configure extractors.
    #[must_use]
    pub fn new(config: &WatcherConfig) -> (Self, broadcast::Receiver<MessageEvent>) {
        let (broadcaster, rx) = EventBroadcaster::new(config.broadcast_capacity());
        let resolver = ProviderResolver::new(config);
        let task_semaphore = Arc::new(Semaphore::new(config.max_concurrent_tasks()));

        let state = Self {
            config: config.clone(),
            registry: None, // Not configured yet
            file_state_store: FileStateStore::new(),
            broadcaster,
            message_history: MessageHistory::new(config.max_history_size()),
            message_store: MessageStore::new(config.cache_db_path().clone()),
            resolver,
            task_semaphore,
            watcher: None,
            _state: PhantomData,
        };

        (state, rx)
    }

    /// Configure the extractor registry
    ///
    /// Transitions from `Unconfigured` -> `Configured` state.
    /// After this, you can call `initialize()`.
    #[must_use]
    pub fn with_registry(self, registry: ExtractorRegistry) -> WatcherState<Configured> {
        WatcherState {
            config: self.config,
            registry: Some(Arc::new(registry)),
            file_state_store: self.file_state_store,
            broadcaster: self.broadcaster,
            message_history: self.message_history,
            message_store: self.message_store,
            watcher: None,
            resolver: self.resolver,
            task_semaphore: self.task_semaphore,
            _state: PhantomData,
        }
    }
}

/// Methods available ONLY in Configured state
impl WatcherState<Configured> {
    /// Initialize file states by scanning all provider directories.
    ///
    /// Transitions from `Configured` -> `Initialized` state.
    /// This scans existing files and populates the state map.
    ///
    /// # Panics
    ///
    /// This should never panic in normal use — the type-state pattern ensures the
    /// registry is configured.  If it panics, there is a programming error in the
    /// state machine implementation.
    #[allow(clippy::expect_used)] // Type-state invariant guarantees registry is Some
    pub async fn initialize(self) -> WatcherState<Initialized> {
        info!("Initializing file states...");

        self.load_cached_messages().await;

        let registry = self.registry.as_ref().expect("registry must be configured");
        self.scan_all_providers(registry).await;

        info!("File state initialization complete");

        WatcherState {
            config: self.config,
            registry: self.registry,
            file_state_store: self.file_state_store,
            broadcaster: self.broadcaster,
            message_history: self.message_history,
            message_store: self.message_store,
            resolver: self.resolver,
            task_semaphore: self.task_semaphore,
            watcher: None,
            _state: PhantomData,
        }
    }

    /// Load previously cached messages from the persistent store into memory.
    async fn load_cached_messages(&self) {
        if let Err(err) = self.message_store.init().await {
            warn!(error = %err, "Failed to initialize message store");
        }

        match self.message_store.load_all().await {
            Ok(events) if !events.is_empty() => {
                self.message_history.append_batch(events).await;
            }
            Ok(_) => {}
            Err(err) => {
                warn!(error = %err, "Failed to load cached messages");
            }
        }
    }

    /// Scan all configured provider directories and initialise per-file state.
    async fn scan_all_providers(&self, registry: &Arc<ExtractorRegistry>) {
        for (provider, dir) in self.config.provider_paths() {
            if !dir.exists() {
                warn!(
                    provider = ?provider,
                    directory = %dir.display(),
                    "Provider directory does not exist"
                );
                continue;
            }

            info!(provider = ?provider, "Scanning for session files");
            let session_files = Self::find_session_files(dir).await;
            info!(
                provider = ?provider,
                file_count = session_files.len(),
                "Found session files"
            );

            for path in session_files {
                self.initialize_one_file(&path, *provider, registry).await;
            }
        }
    }

    /// Extract messages from a single file and record them in state + history.
    async fn initialize_one_file(
        &self,
        path: &std::path::Path,
        provider: message_extractor::Provider,
        registry: &Arc<ExtractorRegistry>,
    ) {
        let Some(extractor) = registry.get(provider) else {
            return;
        };

        match extractor.extract_messages(path).await {
            Ok(messages) => {
                let message_count = messages.len();

                let file_offset = tokio::fs::metadata(path)
                    .await
                    .map_or_else(|_| FileOffset::zero(), |m| FileOffset::new(m.len()));

                let mut state = FileState::new(message_count);
                state.set_offset(file_offset);
                self.file_state_store.update(path.to_path_buf(), state).await;

                let events: Vec<_> = messages
                    .into_iter()
                    .enumerate()
                    .map(|(index, message)| {
                        (
                            MessageEvent::new(
                                provider,
                                PathSanitizer::sanitize(path),
                                message,
                            ),
                            index,
                        )
                    })
                    .collect();
                let fallback_events: Vec<_> =
                    events.iter().map(|(event, _)| event.clone()).collect();

                match self.message_store.insert_events(events).await {
                    Ok(inserted) if !inserted.is_empty() => {
                        self.message_history.append_batch(inserted).await;
                    }
                    Ok(_) => {}
                    Err(err) => {
                        warn!(error = %err, "Failed to cache messages during init");
                        if !fallback_events.is_empty() {
                            self.message_history.append_batch(fallback_events).await;
                        }
                    }
                }

                if message_count > 0 {
                    info!(
                        file = %PathSanitizer::sanitize(path),
                        message_count = message_count,
                        provider = ?provider,
                        "File initialized"
                    );
                }
            }
            Err(e) => {
                warn!(
                    file = %PathSanitizer::sanitize(path),
                    error = %e,
                    "Failed to initialize file"
                );
            }
        }
    }
}

/// Methods available ONLY in Initialized state
impl WatcherState<Initialized> {
    /// Run the file system watcher
    ///
    /// Transitions from `Initialized` -> `Running` state.
    /// Starts watching for file system events and processing them.
    ///
    /// # Errors
    ///
    /// Returns an error if:
    /// - The notify watcher cannot be created
    /// - Watching a directory fails (e.g., permission denied, path doesn't exist)
    pub fn run(self) -> notify::Result<WatcherState<Running>> {
        info!("Starting file system watcher...");

        let (tx, mut rx) = tokio::sync::mpsc::channel(NOTIFY_CHANNEL_CAPACITY);

        let mut watcher = RecommendedWatcher::new(
            move |res: notify::Result<Event>| {
                if let Ok(event) = res {
                    let _ = tx.blocking_send(event);
                }
            },
            Config::default(),
        )?;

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

        // Transition to Running state with the watcher stored
        let running = WatcherState {
            config: self.config,
            registry: self.registry,
            file_state_store: self.file_state_store,
            broadcaster: self.broadcaster,
            message_history: self.message_history,
            message_store: self.message_store,
            resolver: self.resolver,
            task_semaphore: self.task_semaphore,
            watcher: Some(watcher), // Store the watcher so it stays alive
            _state: PhantomData,
        };

        // Process events in the running state
        let running_arc = Arc::new(running);
        let state_clone = Arc::clone(&running_arc);

        tokio::spawn(async move {
            while let Some(event) = rx.recv().await {
                state_clone.handle_event(event).await;
            }
        });

        Ok(Arc::try_unwrap(running_arc).unwrap_or_else(|arc| (*arc).clone()))
    }
}

/// Methods available ONLY in Running state
impl WatcherState<Running> {
    /// Handle a file system event for a specific file
    async fn handle_file_event(&self, path: &Path, provider: Provider) {
        info!(
            file = %PathSanitizer::sanitize(path),
            provider = ?provider,
            "Handling file event"
        );

        let Some(registry) = &self.registry else {
            error!("Registry not configured");
            return;
        };

        let Some(extractor) = registry.get(provider) else {
            error!(
                provider = ?provider,
                "No extractor found for provider"
            );
            return;
        };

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
        let previous_count = self.file_state_store.message_count(path).await;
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

            for (offset, message) in new_messages.into_iter().enumerate() {
                let index = previous_count + offset;
                let event = MessageEvent::new(provider, PathSanitizer::sanitize(path), message);
                let mut should_broadcast = true;

                match self.message_store.insert_event(event.clone(), index).await {
                    Ok(true) => {
                        self.message_history.append(event.clone()).await;
                    }
                    Ok(false) => {
                        should_broadcast = false;
                    }
                    Err(err) => {
                        warn!(error = %err, "Failed to cache message");
                        self.message_history.append(event.clone()).await;
                    }
                }

                if should_broadcast {
                    if let Err(e) = self.broadcaster.broadcast(event) {
                        warn!(
                            error = %e,
                            "Failed to send event (no receivers?)"
                        );
                    }
                }
            }
        }

        let file_offset = match tokio::fs::metadata(path).await {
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

    #[allow(clippy::unused_async)]
    async fn handle_event(&self, event: Event) {
        match event.kind {
            EventKind::Create(_) | EventKind::Modify(_) => {
                for path in event.paths {
                    if !path.is_file() {
                        continue;
                    }

                    // Only process JSON and JSONL files
                    if let Some(ext) = path.extension() {
                        if ext != "json" && ext != "jsonl" {
                            continue;
                        }
                        // merged code follows:
                        let Some(provider) = self.provider_for_path(&path) else {
                            warn!(
                                file = %PathSanitizer::sanitize(&path),
                                "Unknown provider for path"
                            );
                            continue;
                        };
                        let semaphore = Arc::clone(&self.task_semaphore);
                        let state_clone = self.clone();
                        tokio::spawn(async move {
                            let Ok(_permit) = semaphore.acquire().await else {
                                error!("Task semaphore closed unexpectedly");
                                return;
                            };
                            state_clone.handle_file_event(&path, provider).await;
                        });
                    }
                }
            }
            _ => {}
        }
    }
}

/// Clone is only available for Running state (for task spawning)
impl Clone for WatcherState<Running> {
    fn clone(&self) -> Self {
        Self {
            config: self.config.clone(),
            registry: self.registry.clone(),
            file_state_store: self.file_state_store.clone(),
            broadcaster: self.broadcaster.clone(),
            message_history: self.message_history.clone(),
            message_store: self.message_store.clone(),
            resolver: self.resolver.clone(),
            task_semaphore: Arc::clone(&self.task_semaphore),
            watcher: None, // Watcher is not cloneable and only the original keeps it alive
            _state: PhantomData,
        }
    }
}
