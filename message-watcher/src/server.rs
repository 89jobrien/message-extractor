//! Serves cached messages, live SSE events, and health status over HTTP.

use crate::{MessageEvent, MessageStore};

/// Default number of recent messages returned when the `all` query param is absent.
const DEFAULT_MESSAGES_LIMIT: usize = 500;

use axum::{
    extract::{Query, State},
    response::sse::{Event, Sse},
    response::Json,
    routing::get,
    Router,
};
use futures::stream::Stream;
use serde::Deserialize;
use std::collections::VecDeque;
use std::convert::Infallible;
use std::sync::Arc;
use tokio::sync::{broadcast, RwLock};
use tokio_stream::wrappers::BroadcastStream;
use tokio_stream::StreamExt as TokioStreamExt;
use tower_http::cors::{Any, CorsLayer};

#[derive(Clone)]
pub struct AppState {
    pub tx: broadcast::Sender<MessageEvent>,
    pub messages: Arc<RwLock<VecDeque<MessageEvent>>>,
    pub store: MessageStore,
}

#[derive(Deserialize)]
pub struct MessagesQuery {
    all: Option<bool>,
    limit: Option<usize>,
}

/// Create the HTTP router with SSE and health endpoints
///
/// # Security Warning
///
/// This router has permissive CORS settings (allow any origin) and no authentication.
/// **The server MUST be bound to localhost only** to prevent unauthorized access.
/// See [`WatcherConfig::server_addr`] which defaults to `127.0.0.1:3030`.
///
/// Do NOT bind to `0.0.0.0` or any public interface without:
/// - Implementing authentication on the `/events` endpoint
/// - Restricting CORS to trusted origins only
/// - Adding rate limiting to prevent abuse
pub fn create_router(
    tx: broadcast::Sender<MessageEvent>,
    messages: Arc<RwLock<VecDeque<MessageEvent>>>,
    store: MessageStore,
) -> Router {
    // SECURITY: Wide-open CORS is safe ONLY when bound to localhost
    // If you need to bind to other interfaces, implement proper CORS restrictions
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let state = AppState {
        tx,
        messages,
        store,
    };

    Router::new()
        .route("/events", get(events_handler))
        .route("/messages", get(messages_handler))
        .route("/health", get(health_handler))
        .with_state(state)
        .layer(cors)
}

async fn events_handler(
    State(state): State<AppState>,
) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    // Get historical messages - minimize lock scope
    let historical = {
        let guard = state.messages.read().await;
        guard.iter().cloned().collect::<Vec<_>>()
    };

    // Subscribe to new messages
    let rx = state.tx.subscribe();
    let broadcast_stream =
        TokioStreamExt::filter_map(BroadcastStream::new(rx), |result| match result {
            Ok(event) => {
                let json = serde_json::to_string(&event).ok()?;
                Some(Ok(Event::default().data(json)))
            }
            Err(_) => None, // Lagged, skip
        });

    // Create stream of historical messages
    let historical_stream = tokio_stream::iter(historical.into_iter().filter_map(|event| {
        serde_json::to_string(&event)
            .ok()
            .map(|json| Ok(Event::default().data(json)))
    }));

    // Chain historical messages followed by new messages
    let combined_stream = TokioStreamExt::chain(historical_stream, broadcast_stream);

    Sse::new(combined_stream)
}

async fn health_handler() -> &'static str {
    "OK"
}

async fn messages_handler(
    State(state): State<AppState>,
    Query(query): Query<MessagesQuery>,
) -> Result<Json<Vec<MessageEvent>>, (axum::http::StatusCode, String)> {
    let limit = query.limit.unwrap_or(DEFAULT_MESSAGES_LIMIT);
    let result = if query.all.unwrap_or(false) {
        state.store.load_all().await
    } else {
        state.store.load_recent(limit).await
    };

    match result {
        Ok(messages) => Ok(Json(messages)),
        Err(err) => Err((
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            err.to_string(),
        )),
    }
}
