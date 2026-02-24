# Architecture Overview

This document provides a comprehensive overview of the message-extractor project architecture, covering all three main components and how they interact.

## System Architecture

```text
┌─────────────────────────────────────────────────────────────────┐
│                        User's Browser                            │
│  ┌────────────────────────────────────────────────────────────┐ │
│  │  Frontend (Yew + WASM)                                     │ │
│  │  - EventSource client                                      │ │
│  │  - Message filtering/search                                │ │
│  │  - Real-time UI updates                                    │ │
│  └──────────────────┬─────────────────────────────────────────┘ │
└─────────────────────┼─────────────────────────────────────────────┘
                      │ SSE (Server-Sent Events)
                      │ http://localhost:3030/events
                      ▼
┌─────────────────────────────────────────────────────────────────┐
│                   message-watcher Service                        │
│  ┌────────────────────────────────────────────────────────────┐ │
│  │  Axum HTTP Server                                          │ │
│  │  - /events endpoint (SSE)                                  │ │
│  │  - /health endpoint                                        │ │
│  │  - CORS (localhost only)                                   │ │
│  └──────────┬──────────────────────────────┬──────────────────┘ │
│             │                               │                    │
│             ▼                               ▼                    │
│  ┌──────────────────────┐      ┌────────────────────────────┐  │
│  │  WatcherState        │      │  Message History           │  │
│  │  - Type-state FSM    │      │  - Bounded ring buffer     │  │
│  │  - File watcher      │      │  - 10k message limit       │  │
│  │  - Event handler     │      └────────────────────────────┘  │
│  └──────────┬───────────┘                                       │
│             │                                                    │
│             ▼                                                    │
│  ┌──────────────────────────────────────────────────────────┐  │
│  │  ExtractorRegistry (from message-extractor lib)          │  │
│  │  - ClaudeExtractor                                        │  │
│  │  - CursorExtractor                                        │  │
│  │  - CopilotExtractor                                       │  │
│  │  - CodexExtractor                                         │  │
│  │  - GeminiExtractor                                        │  │
│  │  - OpenCodeExtractor                                      │  │
│  │  - DroidExtractor                                         │  │
│  └──────────┬───────────────────────────────────────────────┘  │
└─────────────┼─────────────────────────────────────────────────┘
              │ File system watching
              ▼
┌─────────────────────────────────────────────────────────────────┐
│                  Local File System                               │
│  ~/.claude/projects/*.jsonl                                      │
│  ~/.cursor/sessions/*.json                                       │
│  ~/.copilot/history/*.json                                       │
│  ~/.codex/sessions/*.jsonl                                       │
│  ~/.gemini/conversations/*.json                                  │
│  ~/.opencode/sessions/*.jsonl                                    │
│  ~/.droid/chats/*.json                                           │
└─────────────────────────────────────────────────────────────────┘
```

## Component Overview

### 1. message-extractor (Core Library)

**Purpose**: Provides provider-agnostic message extraction from AI assistant session files.

**Key Responsibilities**:
- Define common types (`SimpleMessage`, `MessageRole`, `Provider`)
- Implement provider-specific extraction logic
- Provide registry pattern for accessing extractors
- Handle errors uniformly across providers

**Architecture Pattern**: Trait-based extensibility

```rust
pub trait MessageExtractor: Send + Sync {
    async fn extract_messages(&self, session_path: &Path) -> Result<Vec<SimpleMessage>>;
    fn provider(&self) -> Provider;
}
```

**Provider Implementations**:
- Each provider has its own module in `src/providers/`
- Handles provider-specific file formats (JSONL, JSON)
- Parses provider-specific message structures
- Normalizes to `SimpleMessage` format

### 2. message-watcher (Real-time Service)

**Purpose**: Monitors file system for changes and streams updates via SSE.

**Key Responsibilities**:
- Watch multiple provider directories simultaneously
- Detect file changes using `notify` crate
- Extract only new messages (incremental reading)
- Broadcast messages to SSE clients
- Maintain bounded message history for new clients

**Architecture Pattern**: Type-state pattern for lifecycle safety

```text
Unconfigured → Configured → Initialized → Running
```

**Key Components**:

#### WatcherState (Type-state FSM)
- **Unconfigured**: Just created, no extractors
- **Configured**: Extractors registered
- **Initialized**: File states scanned
- **Running**: Actively watching for changes

#### FileStateStore
- Tracks file offsets and message counts
- Enables incremental reading
- Thread-safe with `Arc<RwLock<HashMap>>`

#### MessageHistory
- Bounded ring buffer (default 10k messages)
- Prevents unbounded memory growth
- Provides history to new SSE clients

#### EventBroadcaster
- Tokio broadcast channel for SSE
- Multiple subscribers supported
- Lagging subscribers automatically skip

#### Concurrency Control
- Semaphore-based task limiting (default: 10 concurrent)
- Prevents resource exhaustion during mass file changes
- Configurable via `WatcherConfig`

### 3. frontend (Web UI)

**Purpose**: Provides real-time visualization of message streams.

**Key Responsibilities**:
- Connect to SSE endpoint
- Display messages with filtering/search
- Manage connection state
- Export filtered messages

**Architecture Pattern**: Component-based (Yew)

**Key Components**:
- `App`: Main component with SSE logic
- `Ticker`: Scrolling banner for recent messages
- `ChatMessage`: Individual message display
- `ConnectionStatus`: Visual connection indicator

## Data Flow

### Message Extraction Flow

```text
1. File Change Detected
   └─> notify::Event
       └─> WatcherState::handle_event()
           └─> Extension check (.json, .jsonl only)
               └─> Provider resolution
                   └─> Semaphore acquire (rate limiting)
                       └─> ExtractorRegistry::get(provider)
                           └─> MessageExtractor::extract_messages()
                               └─> FileStateStore (track offset)
                                   └─> extract_new_messages()
                                       └─> EventBroadcaster::send()
                                           └─> MessageHistory::append()
                                               └─> SSE clients receive update
```

### SSE Connection Flow

```text
1. Frontend connects to /events
   └─> Server creates SSE stream
       └─> Send all historical messages (from MessageHistory)
           └─> Subscribe to broadcast channel
               └─> Stream new messages in real-time
                   └─> Handle disconnection/reconnection automatically
```

## State Management

### File State Tracking

Each monitored file maintains:
- **Message count**: Total messages extracted
- **File offset**: Last read position (bytes)
- **Path**: Sanitized for PII protection

This enables **incremental reading**:
```rust
// Only read from last offset
let new_content = read_from_offset(path, last_offset)?;
let new_messages = parse_new_lines(new_content);
```

### Type-State Lifecycle

The watcher enforces correct usage at compile time:

```rust
// ✅ Correct usage - type system enforces order
let (watcher, _) = WatcherState::new(&config);      // Unconfigured
let watcher = watcher.with_registry(registry);       // Configured
let watcher = watcher.initialize().await;            // Initialized
let running = watcher.run()?;                        // Running

// ❌ Compile error - can't run without initialization
let (watcher, _) = WatcherState::new(&config);
let running = watcher.run(); // ERROR: no method 'run' on Unconfigured
```

## Concurrency Model

### Async Runtime
- **Backend**: Tokio for async I/O and task spawning
- **Frontend**: Browser event loop (single-threaded WASM)

### Thread Safety
- `Arc<RwLock<T>>` for shared mutable state
- `Arc<Semaphore>` for rate limiting
- `broadcast::Sender` for fan-out messaging

### Task Spawning
```rust
// Bounded concurrency
let semaphore = Arc::new(Semaphore::new(10));
tokio::spawn(async move {
    let _permit = semaphore.acquire().await?;
    // Do work - max 10 tasks concurrently
});
```

## Security Model

### Threat Model
- **Trusted environment**: Runs on user's local machine
- **Localhost-only**: Server binds to 127.0.0.1
- **No authentication**: Safe because no network exposure
- **PII protection**: Path sanitization in logs/events

### Security Boundaries

1. **File System**: Read-only access to session files
2. **Network**: Localhost binding prevents external access
3. **CORS**: Permissive (safe on localhost, documented for production)

### Path Sanitization

All file paths are sanitized before logging or sending to clients:
```rust
// Before: /Users/alice/.claude/projects/session-123.jsonl
// After:  .claude/projects/session-123.jsonl
PathSanitizer::sanitize(path)
```

## Performance Considerations

### Memory Management
- **Bounded history**: 10k message limit prevents unbounded growth
- **Incremental reading**: Only parse new content, not entire files
- **Streaming**: SSE avoids buffering entire response

### File Watching Efficiency
- **Debouncing**: Built into `notify` crate
- **Extension filtering**: Skip non-session files early
- **Recursive watching**: Single watcher per provider directory

### Frontend Optimization
- **Auto-scroll**: Only when needed
- **Collapsed messages**: Show preview, expand on click
- **Lazy rendering**: Yew's virtual DOM handles updates efficiently

## Error Handling

### Library Layer
```rust
#[derive(Error, Debug)]
pub enum ExtractionError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON parse error: {0}")]
    Json(#[from] serde_json::Error),
    // ...
}
```

### Service Layer
- **Watcher errors**: Logged, watching continues
- **Extraction errors**: Logged per-file, doesn't stop service
- **SSE errors**: Client-specific, other clients unaffected

### Frontend Layer
- **Connection errors**: Auto-reconnect with exponential backoff
- **Parse errors**: Logged to console, UI shows error state

## Testing Strategy

### Unit Tests
- Provider extractors (with test fixtures)
- File state management
- Path sanitization
- Message history bounds

### Integration Tests
- Full extraction flow
- Watcher state transitions
- SSE endpoint behavior

### Test Fixtures
Located in `tests/fixtures/`:
- Real session file samples for each provider
- Known message counts for verification

## Deployment

### Development
```bash
# Terminal 1: Start backend
mise run watcher:run

# Terminal 2: Start frontend
cd frontend && mise exec -- trunk serve
```

### Production Considerations
- **Localhost only**: Do not bind to 0.0.0.0 without authentication
- **Resource limits**: Adjust semaphore and history size for your workload
- **Logging**: Configure tracing subscriber for production
- **Monitoring**: No built-in metrics; add as needed

## Extension Points

### Adding a New Provider

1. **Create extractor** (`src/providers/new_provider.rs`)
2. **Implement trait**:
   ```rust
   impl MessageExtractor for NewProviderExtractor {
       async fn extract_messages(&self, path: &Path) -> Result<Vec<SimpleMessage>> {
           // Parse provider's format
       }
       fn provider(&self) -> Provider {
           Provider::NewProvider
       }
   }
   ```
3. **Register** in `ExtractorRegistry::builder()`
4. **Add path** in `WatcherConfig::default()`
5. **Create test fixture** in `tests/fixtures/`
6. **Add integration test**

### Custom Event Handling

Implement custom logic on events:
```rust
let (watcher, mut rx) = WatcherState::new(&config);
// ... configure and run watcher ...

tokio::spawn(async move {
    while let Ok(event) = rx.recv().await {
        // Custom logic: log, forward, transform, etc.
        custom_handler(event).await;
    }
});
```

## Dependencies

### Core Dependencies
- `tokio`: Async runtime
- `serde`/`serde_json`: Serialization
- `notify`: File system watching
- `axum`: HTTP server
- `thiserror`: Error types

### Frontend Dependencies
- `yew`: WASM framework
- `web-sys`: Browser APIs
- `wasm-bindgen`: Rust ↔ JS interop

## Future Considerations

- **Filtering at source**: Filter messages before broadcasting
- **Persistence**: Optional database for long-term storage
- **Metrics**: Prometheus exporter for monitoring
- **Authentication**: OAuth/JWT for non-localhost deployment
- **Compression**: Gzip SSE streams for bandwidth
- **Replay**: Time-based message replay functionality
