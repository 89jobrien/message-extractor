use message_extractor::providers::{
    ClaudeExtractor, CodexExtractor, CopilotExtractor, CursorExtractor, DroidExtractor,
    GeminiExtractor, OpenCodeExtractor,
};
use message_extractor::{ExtractorRegistry, Provider};
use message_watcher::{create_router, WatcherConfig, WatcherState};
use tracing::{error, info};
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

    // Type-state pattern enforces correct lifecycle:
    // Unconfigured -> Configured -> Initialized -> Running

    // 1. Create watcher (Unconfigured state)
    let (watcher, _rx) = WatcherState::new(&config);

    // Get broadcast sender and messages for SSE (available in all states)
    let event_tx = watcher.event_sender();
    let messages = watcher.messages();

    // 2. Configure with extractors (Configured state)
    // Build registry with all providers
    let registry = ExtractorRegistry::builder()
        .register(Provider::Claude, ClaudeExtractor)
        .register(Provider::Cursor, CursorExtractor)
        .register(Provider::OpenCode, OpenCodeExtractor)
        .register(Provider::Codex, CodexExtractor)
        .register(Provider::Copilot, CopilotExtractor)
        .register(Provider::Gemini, GeminiExtractor)
        .register(Provider::Droid, DroidExtractor)
        .build();

    let watcher = watcher.with_registry(registry);

    // 3. Initialize file states (Initialized state)
    let watcher = watcher.initialize().await;

    // Create router
    let app = create_router(event_tx, messages);

    // 4. Run the watcher (Running state)
    // Note: Cannot call run() without initialize() - compile error!
    // Note: Cannot call initialize() twice - compile error!
    // IMPORTANT: Keep the running state alive so the watcher doesn't get dropped
    let _running_state = match watcher.run() {
        Ok(running) => {
            // Watcher is now running (Running state)
            info!("Watcher started successfully");
            running
        }
        Err(e) => {
            error!(
                error = %e,
                "Watcher error"
            );
            return Err(e.into());
        }
    };

    // Start server
    info!(
        address = %addr,
        "Server listening"
    );
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
