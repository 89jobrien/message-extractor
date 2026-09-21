//! Runs the session-file watcher and its localhost HTTP/SSE server.

use message_extractor::providers::{
    ClaudeExtractor, CodexExtractor, CopilotExtractor, CursorExtractor, DroidExtractor,
    GeminiExtractor, OpenCodeExtractor,
};
use message_extractor::{ExtractorRegistry, Provider};
use message_watcher::{create_router, MessageStore, WatcherConfig, WatcherState};
use tokio::signal;
use tracing::{error, info};
use tracing_subscriber::EnvFilter;

/// Wait for shutdown signal (Ctrl+C or SIGTERM)
async fn shutdown_signal() {
    let ctrl_c = async {
        if let Err(err) = signal::ctrl_c().await {
            error!(error = %err, "Failed to install Ctrl+C handler");
        }
    };

    #[cfg(unix)]
    let terminate = async {
        match signal::unix::signal(signal::unix::SignalKind::terminate()) {
            Ok(mut stream) => {
                stream.recv().await;
            }
            Err(err) => {
                error!(error = %err, "Failed to install signal handler");
            }
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        () = ctrl_c => {
            info!("Received Ctrl+C signal");
        }
        () = terminate => {
            info!("Received SIGTERM signal");
        }
    }
}

/// Build the default extractor registry with all providers.
fn build_registry() -> ExtractorRegistry {
    ExtractorRegistry::builder()
        .register(Provider::Claude, ClaudeExtractor)
        .register(Provider::Cursor, CursorExtractor)
        .register(Provider::OpenCode, OpenCodeExtractor)
        .register(Provider::Codex, CodexExtractor)
        .register(Provider::Copilot, CopilotExtractor)
        .register(Provider::Gemini, GeminiExtractor)
        .register(Provider::Droid, DroidExtractor)
        .build()
}

/// Initialise and start the watcher, returning the running state.
///
/// Type-state pattern enforces correct lifecycle:
/// `Unconfigured` -> `Configured` -> `Initialized` -> `Running`
async fn start_watcher(
    config: &WatcherConfig,
) -> Result<
    (
        WatcherState<message_watcher::Running>,
        tokio::sync::broadcast::Sender<message_watcher::MessageEvent>,
        std::sync::Arc<tokio::sync::RwLock<std::collections::VecDeque<message_watcher::MessageEvent>>>,
    ),
    Box<dyn std::error::Error>,
> {
    let (watcher, _rx) = WatcherState::new(config);
    let event_tx = watcher.event_sender();
    let messages = watcher.messages();

    let watcher = watcher.with_registry(build_registry());
    let watcher = watcher.initialize().await;
    let running = watcher.run()?;

    Ok((running, event_tx, messages))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    info!("Starting message watcher...");

    let config = WatcherConfig::default();
    let addr = config.server_addr();

    let (_running_state, event_tx, messages) = start_watcher(&config).await?;
    info!("Watcher started successfully");

    let store = MessageStore::new(config.cache_db_path().clone());
    if let Err(err) = store.init().await {
        error!(error = %err, "Failed to initialize message store for API");
    }

    let app = create_router(event_tx, messages, store);

    info!(address = %addr, "Server listening");
    let listener = tokio::net::TcpListener::bind(addr).await?;

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    info!("Server shut down gracefully");
    Ok(())
}
