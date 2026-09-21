# message-watcher

File-watching library with SSE (Server-Sent Events) support for real-time updates.

## Features

- **File watching**: Monitor files for changes using `notify`
- **SSE streaming**: Real-time updates via Server-Sent Events
- **Debouncing**: Configurable debounce to reduce noise
- **Error recovery**: Automatic reconnection and error handling
- **Type-safe**: Strongly typed events and errors
- **Yew integration**: Ready-to-use hooks for Yew applications

## Security

⚠️ **IMPORTANT**: The default server configuration is designed for local development only.

### Default Security Posture

- **Localhost binding**: Server binds to `127.0.0.1:3030` by default
- **No authentication**: The `/events` endpoint has no authentication
- **Permissive CORS**: Allows requests from any origin (safe only on localhost)
- **Message history**: Full message history is sent to all SSE clients

### Production Deployment

If you need to deploy beyond localhost, you MUST implement:

1. **Authentication**: Add authentication middleware to protect `/events`
2. **CORS restrictions**: Restrict `allow_origin` to trusted domains only
3. **Rate limiting**: Prevent abuse with request rate limits
4. **TLS/HTTPS**: Encrypt traffic to prevent eavesdropping
5. **Access control**: Validate that users can only access their own sessions

Example secure configuration:

```rust
// DO NOT use in production without authentication
let cors = CorsLayer::new()
    .allow_origin("https://yourdomain.com".parse::<HeaderValue>().unwrap())
    .allow_methods([Method::GET])
    .allow_headers([CONTENT_TYPE]);
```

**Recommendation**: Keep the default localhost-only configuration and access the server through a properly secured reverse proxy (nginx, Caddy) that handles authentication and TLS.

## Quick Start

### Basic File Watching

```rust
use message_watcher::{FileWatcher, WatchEvent};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (watcher, mut rx) = FileWatcher::new("./data.txt", 100)?;

    while let Some(event) = rx.recv().await {
        match event {
            WatchEvent::Changed => println!("File changed!"),
            WatchEvent::Error(e) => eprintln!("Error: {}", e),
        }
    }

    Ok(())
}
```

### SSE Server

```rust
use axum::{Router, routing::get};
use message_watcher::sse_route;

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/watch", get(sse_route));

    axum::Server::bind(&"0.0.0.0:3000".parse().unwrap())
        .serve(app.into_make_service())
        .await
        .unwrap();
}
```

### Yew Frontend

```rust
use yew::prelude::*;
use message_watcher::use_file_watcher;

#[function_component(App)]
fn app() -> Html {
    let file_content = use_file_watcher("http://localhost:3000/watch");

    html! {
        <div>
            <h1>{"File Watcher"}</h1>
            {match &*file_content {
                Some(content) => html! { <pre>{content}</pre> },
                None => html! { <p>{"Loading..."}</p> },
            }}
        </div>
    }
}
```

## Architecture

### Core Components

1. **FileWatcher**: Low-level file watching with `notify`
   - Debounced change detection
   - Channel-based event delivery
   - Automatic cleanup on drop

2. **SSE Handler**: Axum route handler
   - Streams file changes via SSE
   - Handles client disconnection
   - Error recovery and logging

3. **Yew Hook**: `use_file_watcher`
   - Automatic SSE subscription
   - State management
   - Reconnection logic

### Event Flow

```text
File Change → notify → FileWatcher → Channel → SSE Handler → EventSource → Yew Hook → UI
```

## Configuration

### Debounce Timing

```rust
// Short debounce for fast updates
FileWatcher::new("file.txt", 50)?;

// Longer debounce for slow filesystems
FileWatcher::new("file.txt", 500)?;
```

### SSE Endpoint

```rust
use axum::Router;
use message_watcher::sse_route;

let app = Router::new()
    .route("/api/watch", get(sse_route))
    .route("/api/watch-custom", get(custom_sse_handler));
```

## Error Handling

### Backend

```rust
while let Some(event) = rx.recv().await {
    match event {
        WatchEvent::Changed => {
            // Handle change
        }
        WatchEvent::Error(e) => {
            eprintln!("Watch error: {}", e);
            // Implement recovery logic
        }
    }
}
```

### Frontend

```rust
let file_content = use_file_watcher("http://localhost:3000/watch");

if file_content.is_none() {
    // Show loading state or error message
}
```

## Testing

```bash
# Run all tests
cargo test

# Run with logging
RUST_LOG=debug cargo test

# Test a specific module
cargo test file_watcher
```

## Examples

See the `examples/` directory:

- `basic.rs`: Simple file watching
- `sse_server.rs`: Full SSE server
- `yew_app.rs`: Complete Yew application

## Dependencies

- `notify`: File system watching
- `tokio`: Async runtime
- `axum`: Web framework (SSE server)
- `yew`: Frontend framework (hooks)
- `gloo-net`: HTTP client (Yew integration)

## License

MIT
