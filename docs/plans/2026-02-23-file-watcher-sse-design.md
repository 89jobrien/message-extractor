# File Watcher SSE Design

**Date:** 2026-02-23
**Status:** Approved

## Overview

This design outlines a file watching system that monitors AI coding assistant session files from multiple providers, extracts new messages, and streams them to a Yew frontend via Server-Sent Events (SSE).

## Requirements

- Watch fixed provider directories for new files and file modifications
- Extract new messages using existing `message-extractor` library
- Stream messages to Yew frontend in real-time via SSE
- Start fresh (only send messages added after watcher starts)
- Log errors and continue watching (no error propagation to UI)

## Architecture Overview

### Three-Layer Architecture

**Backend (New Crate: `message-watcher`)**
- File system watcher using `notify` monitoring fixed provider directories
- Async message extraction using existing `message-extractor` library
- SSE server built with `axum` exposing `/events` endpoint
- Broadcast channel to fan out new messages to multiple SSE clients

**Communication Layer**
- Server-Sent Events (SSE) streaming from backend to frontend
- JSON-serialized message events with metadata (provider, timestamp, message content)

**Frontend (Yew)**
- EventSource API to connect to SSE endpoint
- Component that receives and displays new messages in real-time
- Handles reconnection if SSE connection drops

### Dependencies

New dependencies to add:
```toml
notify = "6.0"                                      # File system events
axum = "0.7"                                        # Web framework with SSE support
tower-http = { version = "0.5", features = ["cors"] }  # CORS for browser access
tokio = { version = "1.0", features = ["full", "sync"] } # Add sync feature
tracing = "0.1"                                     # Logging
tracing-subscriber = "0.3"                          # Logging backend
```

## Component Details

### File Watcher Component

**Responsibilities:**
- Initialize `notify::RecommendedWatcher` with recursive watching on fixed directories
- Listen for `Create` and `Modify` file system events (ignore deletes, renames)
- Track file state to identify new messages
- Spawn async tasks for message extraction (non-blocking)

**Directory Structure:**
```rust
HashMap<Provider, PathBuf>
// Example mappings:
Provider::Claude  -> "~/.claude/projects/"
Provider::Cursor  -> "~/.cursor/sessions/"
Provider::Copilot -> "~/.copilot/history/"
// ... etc
```

**File State Tracking:**
```rust
struct FileState {
    message_count: usize,      // Number of messages extracted so far
    last_modified: SystemTime, // To detect actual changes vs spurious events
}

// Shared state: Arc<RwLock<HashMap<PathBuf, FileState>>>
```

**Event Handling:**
- On `Create` or `Modify` event: spawn async task to handle extraction
- Check `last_modified` to filter spurious events
- Non-blocking: watcher continues while extraction runs in background

### Message Extraction Component

**Responsibilities:**
- Reuse existing `ExtractorRegistry` from `message-extractor` library
- Extract only new messages (diff against tracked state)
- Update file state after successful extraction
- Handle file format errors gracefully

**Extraction Flow:**
1. Receive file path from watcher event
2. Determine provider from file path
3. Get appropriate extractor from registry
4. Read entire file using `extractor.extract_messages(path)`
5. Compare message count with tracked state
6. Extract only new messages (skip first N already-seen messages)
7. Create `MessageEvent` for each new message
8. Send events to broadcast channel
9. Update tracked state with new message count

**Error Handling:**
- File read errors: Log and skip
- JSON parse errors: Log with provider context and skip
- Continue watching regardless of errors

### SSE Broadcast System

**Channel Setup:**
```rust
tokio::sync::broadcast::channel<MessageEvent>(capacity: 100)
```

**MessageEvent Structure:**
```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
struct MessageEvent {
    provider: Provider,
    file_path: String,
    message: SimpleMessage,
}
```

**Flow:**
- Watcher sends events to broadcast sender
- Each SSE client gets a receiver via `tx.subscribe()`
- Broadcast automatically fans out to all connected clients
- Dropped receivers auto-cleanup on client disconnect

### Axum HTTP Server

**Endpoints:**
- `GET /events` - SSE stream endpoint
- `GET /health` - Health check endpoint

**SSE Handler:**
```rust
async fn events_handler(
    State(tx): State<broadcast::Sender<MessageEvent>>
) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let rx = tx.subscribe();
    let stream = BroadcastStream::new(rx)
        .filter_map(|result| async move {
            match result {
                Ok(event) => Some(Ok(Event::default().json_data(event).unwrap())),
                Err(_) => None, // Lagged, skip
            }
        });
    Sse::new(stream)
}
```

**Server Configuration:**
- Listen on `127.0.0.1:3030`
- CORS enabled for frontend access
- Graceful shutdown on signal

## Data Flow

1. **File System Event** → Watcher receives `Create` or `Modify` event
2. **Spawn Extraction Task** → Async task with file path
3. **Extract Messages:**
   - Load file via appropriate `MessageExtractor`
   - Compare message count with tracked state
   - Identify new messages (if any)
   - Create `MessageEvent` for each new message
   - Send events to broadcast channel
   - Update file state tracking
4. **Broadcast Channel** → All SSE client receivers
5. **SSE Stream** → Yew frontend EventSource
6. **Yew Component** → Updates UI with new message

```
FileSystem → Watcher → Extractor → Broadcast → SSE → Yew
   Event      Task      Messages     Channel    Stream   UI
```

## Error Handling Strategy

### Error Categories

**File Read Errors:**
- Log with `tracing::error!` including file path
- Skip file and continue watching
- Example: Permission denied, file not found

**JSON Parse Errors:**
- Log with provider context and file path
- Skip malformed message and continue
- Example: Invalid JSON format, missing required fields

**Broadcast Send Errors:**
- Only occurs if no receivers connected
- Harmless, can ignore
- Messages are dropped if nobody listening

**SSE Client Disconnect:**
- Automatic cleanup via dropped receiver
- No action needed
- Client can reconnect and get new messages

**Watcher Errors:**
- Log critical error
- Attempt to recreate watcher
- Fallback: restart application if recreation fails

**State Tracking Corruption:**
- If state is inconsistent, re-read file fully
- Rebuild state from scratch
- Log recovery action

### Thread Safety

- State tracking: `Arc<RwLock<HashMap<PathBuf, FileState>>>`
- Read lock for checking state during extraction
- Write lock for updates after successful extraction
- Broadcast channel is inherently thread-safe (tokio provides guarantees)

## Startup Behavior

1. **Initialize watcher** in "fresh start" mode
2. **Scan all provider directories:**
   - Read all existing files
   - Extract message counts
   - Populate file state tracking map
   - **Do NOT send existing messages to SSE**
3. **Start watching** for new events
4. **Only send messages added AFTER startup**

This ensures the UI doesn't get flooded with historical data on startup.

## Configuration

### WatcherConfig Structure

```rust
pub struct WatcherConfig {
    provider_paths: HashMap<Provider, PathBuf>,
    server_addr: SocketAddr,
    broadcast_capacity: usize,
}

impl Default for WatcherConfig {
    fn default() -> Self {
        let mut paths = HashMap::new();
        paths.insert(Provider::Claude, home_dir().join(".claude/projects"));
        paths.insert(Provider::Cursor, home_dir().join(".cursor/sessions"));
        paths.insert(Provider::Copilot, home_dir().join(".copilot/history"));
        paths.insert(Provider::Codex, home_dir().join(".codex/sessions"));
        paths.insert(Provider::Gemini, home_dir().join(".gemini/conversations"));
        paths.insert(Provider::OpenCode, home_dir().join(".opencode/sessions"));
        paths.insert(Provider::Droid, home_dir().join(".droid/chats"));

        Self {
            provider_paths: paths,
            server_addr: "127.0.0.1:3030".parse().unwrap(),
            broadcast_capacity: 100,
        }
    }
}
```

Configuration is hardcoded initially. Can be extended later to support:
- Environment variables
- Config file (TOML/YAML)
- CLI arguments

## Yew Frontend Integration

### Component Structure

```rust
use web_sys::EventSource;
use yew::prelude::*;
use serde::Deserialize;

#[derive(Clone, Debug, Deserialize, PartialEq)]
struct MessageEvent {
    provider: String,
    file_path: String,
    message: SimpleMessage,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
struct SimpleMessage {
    role: String,
    content: String,
    timestamp: Option<String>,
}

#[function_component(MessageStream)]
pub fn message_stream() -> Html {
    let messages = use_state(Vec::new);

    use_effect_with((), {
        let messages = messages.clone();
        move |_| {
            let event_source = EventSource::new("http://localhost:3030/events").unwrap();

            let onmessage = Closure::wrap(Box::new(move |event: MessageEvent| {
                let data = event.data().as_string().unwrap();
                let msg: MessageEvent = serde_json::from_str(&data).unwrap();
                let mut current = (*messages).clone();
                current.push(msg);
                messages.set(current);
            }) as Box<dyn FnMut(_)>);

            event_source.set_onmessage(Some(onmessage.as_ref().unchecked_ref()));
            onmessage.forget();

            || drop(event_source)
        }
    });

    html! {
        <div class="message-stream">
            { for messages.iter().map(|msg| render_message(msg)) }
        </div>
    }
}

fn render_message(event: &MessageEvent) -> Html {
    html! {
        <div class="message">
            <span class="provider">{ &event.provider }</span>
            <span class="role">{ &event.message.role }</span>
            <div class="content">{ &event.message.content }</div>
        </div>
    }
}
```

### SSE Event Format

Events are sent as JSON:
```json
{
  "provider": "Claude",
  "file_path": "/Users/joe/.claude/projects/session-123.jsonl",
  "message": {
    "role": "user",
    "content": "Hello!",
    "timestamp": "2026-02-23T18:47:00Z"
  }
}
```

### Error Handling in Frontend

- Connection errors: EventSource automatically reconnects
- Parse errors: Log to console, skip message
- Network errors: Show "Disconnected" indicator in UI

## Testing Strategy

### Unit Tests

- File state tracking logic
- Message diffing (identifying new messages)
- Event serialization/deserialization

### Integration Tests

- Create test session files
- Trigger file events
- Verify correct messages extracted
- Verify SSE stream receives events

### Manual Testing

- Start watcher
- Create new session file in provider directory
- Verify message appears in Yew UI
- Append to existing session file
- Verify only new messages appear

## Future Enhancements

- Configurable provider paths (env vars, config file)
- Message filtering (by provider, role, content)
- Historical message replay option
- WebSocket support for bidirectional communication
- Persistent message storage (SQLite, PostgreSQL)
- Message search and full-text indexing
- Multi-user support with authentication
- Rate limiting for SSE connections

## Success Criteria

- ✅ Watcher detects new files and modifications
- ✅ Only new messages are extracted and sent
- ✅ SSE streams messages to Yew frontend in real-time
- ✅ Multiple clients can connect simultaneously
- ✅ Errors are logged without stopping the watcher
- ✅ Fresh start behavior (no historical messages on startup)
- ✅ Works with all 7 providers
