use crate::MessageEvent;
use axum::{
    extract::State,
    response::sse::{Event, Sse},
    routing::get,
    Router,
};
use futures::stream::Stream;
use std::convert::Infallible;
use std::sync::Arc;
use tokio::sync::{broadcast, RwLock};
use tokio_stream::wrappers::BroadcastStream;
use tokio_stream::StreamExt as TokioStreamExt;
use tower_http::cors::{Any, CorsLayer};

#[derive(Clone)]
pub struct AppState {
    pub tx: broadcast::Sender<MessageEvent>,
    pub messages: Arc<RwLock<Vec<MessageEvent>>>,
}

pub fn create_router(
    tx: broadcast::Sender<MessageEvent>,
    messages: Arc<RwLock<Vec<MessageEvent>>>,
) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let state = AppState { tx, messages };

    Router::new()
        .route("/events", get(events_handler))
        .route("/health", get(health_handler))
        .with_state(state)
        .layer(cors)
}

async fn events_handler(
    State(state): State<AppState>,
) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    // Get historical messages
    let historical = state.messages.read().await.clone();

    // Subscribe to new messages
    let rx = state.tx.subscribe();
    let broadcast_stream = TokioStreamExt::filter_map(BroadcastStream::new(rx), |result| match result {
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
