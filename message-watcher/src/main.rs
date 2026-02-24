use message_watcher::{create_router, WatcherConfig, WatcherState};
use std::sync::Arc;
use tracing::info;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    info!("Starting message watcher...");

    // Create config
    let config = WatcherConfig::default();
    let addr = config.server_addr();

    // Create watcher state
    let (state, _rx) = WatcherState::new(config);
    let state = Arc::new(state);

    // Get broadcast sender and messages for SSE
    let event_tx = state.event_sender();
    let messages = state.messages();

    // Create router
    let app = create_router(event_tx, messages);

    // Start watcher in background
    let watcher_state = state.clone();
    tokio::spawn(async move {
        if let Err(e) = watcher_state.run_watcher().await {
            eprintln!("Watcher error: {}", e);
        }
    });

    // Start server
    info!("Listening on {}", addr);
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
