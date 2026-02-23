# Yew Frontend Design

**Date:** 2026-02-23
**Status:** Approved

## Overview

Build a minimal viable product (MVP) Yew frontend that connects to the message-watcher backend via Server-Sent Events (SSE) and displays incoming messages in real-time.

## Requirements

**Functional:**
- Display real-time message stream from SSE endpoint
- Show message metadata (provider, role, timestamp, content)
- Display connection status (Connected/Disconnected/Error)
- Auto-reconnect on connection loss
- Handle errors gracefully without crashing

**Non-Functional:**
- Simple, focused MVP
- Minimal styling (inline CSS)
- Fast to implement and understand
- Easy to extend later

## Architecture

### Project Structure

```
message-extractor/
├── frontend/              # New Yew app
│   ├── Cargo.toml
│   ├── index.html
│   ├── Trunk.toml (optional)
│   └── src/
│       ├── main.rs        # Yew app entry point
│       └── app.rs         # Main App component
├── message-watcher/       # Existing backend (port 3030)
└── src/                   # Existing library
```

### Technology Stack

**Frontend:**
- **Yew 0.21** - Rust frontend framework
- **web-sys** - EventSource API for SSE
- **wasm-bindgen** - JavaScript interop
- **serde/serde_json** - JSON deserialization
- **gloo-timers** - Timestamp formatting

**Build Tools:**
- **Trunk** - WASM build tool and dev server
- Serves on `http://localhost:8080` by default
- Hot reload on file changes

**Backend (Existing):**
- message-watcher on `http://localhost:3030`
- SSE endpoint: `/events`
- CORS enabled (tower-http)

## Design Approach: Single Component

**Choice:** Approach 1 - Single Component with EventSource

**Rationale:**
- Simplest for MVP (~100 lines total)
- All logic in one place (easy to understand)
- No abstractions to maintain
- Fast to implement and test
- Easy to refactor later if needed

**Trade-offs Accepted:**
- Less reusable than hook-based approach
- Component does multiple things (not ideal separation)
- Harder to unit test (but fine for MVP)

## Component Design

### App Component State

```rust
pub struct App {
    messages: Vec<MessageEvent>,
    connection_status: ConnectionStatus,
    _event_source: Option<EventSource>,  // Keep alive to prevent GC
}

#[derive(Clone, PartialEq)]
pub enum ConnectionStatus {
    Connecting,
    Connected,
    Disconnected,
    Error(String),
}

#[derive(Clone, PartialEq, Deserialize)]
pub struct MessageEvent {
    provider: String,
    file_path: String,
    message: Message,
}

#[derive(Clone, PartialEq, Deserialize)]
pub struct Message {
    role: String,
    content: String,
    timestamp: Option<String>,
}
```

### Component Lifecycle

1. **Mount (`use_effect_with`)**
   - Create EventSource pointing to `http://localhost:3030/events`
   - Set up event handlers (onopen, onmessage, onerror)
   - Store EventSource in state (prevent garbage collection)

2. **Receive Events**
   - Parse JSON from SSE data
   - Deserialize into MessageEvent
   - Append to messages Vec
   - Trigger re-render

3. **Render**
   - Display connection status at top
   - Render message list
   - Auto-scroll to latest message

4. **Unmount**
   - EventSource closes automatically (Drop)

### Event Handlers

**onopen:**
```rust
let status = connection_status.clone();
let callback = Closure::wrap(Box::new(move |_| {
    status.set(ConnectionStatus::Connected);
}) as Box<dyn FnMut(_)>);
event_source.set_onopen(Some(callback.as_ref().unchecked_ref()));
callback.forget();
```

**onmessage:**
```rust
let msgs = messages.clone();
let callback = Closure::wrap(Box::new(move |e: MessageEvent| {
    let data = e.data().as_string().unwrap();
    if let Ok(msg) = serde_json::from_str::<MessageEvent>(&data) {
        let mut current = (*msgs).clone();
        current.push(msg);
        msgs.set(current);
    }
}) as Box<dyn FnMut(_)>);
event_source.set_onmessage(Some(callback.as_ref().unchecked_ref()));
callback.forget();
```

**onerror:**
```rust
let status = connection_status.clone();
let callback = Closure::wrap(Box::new(move |e| {
    log::error!("SSE error: {:?}", e);
    status.set(ConnectionStatus::Error("Connection failed".to_string()));
}) as Box<dyn FnMut(_)>);
event_source.set_onerror(Some(callback.as_ref().unchecked_ref()));
callback.forget();
```

## UI Layout

```
┌─────────────────────────────────────────────────────┐
│ Status: 🟢 Connected to localhost:3030             │
├─────────────────────────────────────────────────────┤
│                                                     │
│ ┌─────────────────────────────────────────────┐   │
│ │ [Claude] User • 2s ago                      │   │
│ │ Hello from the watcher!                     │   │
│ └─────────────────────────────────────────────┘   │
│                                                     │
│ ┌─────────────────────────────────────────────┐   │
│ │ [Cursor] Assistant • 5s ago                 │   │
│ │ I can help with that...                     │   │
│ └─────────────────────────────────────────────┘   │
│                                                     │
│ ┌─────────────────────────────────────────────┐   │
│ │ [Claude] System • 10s ago                   │   │
│ │ Session started                             │   │
│ └─────────────────────────────────────────────┘   │
│                                                     │
│ (scrollable message list)                          │
│                                                     │
└─────────────────────────────────────────────────────┘
```

### Visual Elements

**Status Bar:**
- Green dot + "Connected" when connected
- Yellow dot + "Connecting..." on startup
- Red dot + "Disconnected" when connection lost
- Red dot + error message on error

**Message Card:**
- Provider badge (colored based on provider)
- Role indicator (User/Assistant/System)
- Relative timestamp ("2s ago", "5m ago")
- Message content (with whitespace preserved)
- Light border and padding

**Styling:**
- Inline CSS in component
- Simple colors: greens, yellows, reds for status
- Monospace font for message content
- Auto-scroll to bottom on new messages

## Data Flow

```
Backend SSE Stream
    ↓
EventSource (browser API)
    ↓
onmessage callback
    ↓
serde_json::from_str
    ↓
MessageEvent struct
    ↓
Vec::push (messages state)
    ↓
Yew re-render
    ↓
DOM update
```

## Error Handling

### Connection Errors

**Scenario:** EventSource fails to connect to backend

**Handling:**
- Set connection_status to Error
- Log error to console (`log::error!`)
- Display error message in UI
- EventSource will auto-reconnect (built-in behavior)

**Recovery:**
- Automatic (EventSource reconnects)
- Status updates to Connected on success

### JSON Parse Errors

**Scenario:** Invalid JSON from backend

**Handling:**
```rust
if let Ok(msg) = serde_json::from_str::<MessageEvent>(&data) {
    // Add to list
} else {
    log::error!("Failed to parse message: {}", data);
    // Skip this message, continue processing
}
```

**Recovery:**
- Skip invalid message
- Continue processing subsequent events
- Log error for debugging

### CORS Issues

**Prevention:**
- Backend has CORS enabled (tower-http with `allow_origin(Any)`)
- Frontend: `http://localhost:8080` (Trunk)
- Backend: `http://localhost:3030`
- Should work without additional config

**Fallback:**
- If issues arise, add explicit CORS headers in backend
- Or proxy requests through Trunk

### Network Interruptions

**Handling:**
- EventSource detects disconnect
- Fires onerror event
- Status shows "Disconnected"
- EventSource auto-reconnects (built-in)

**Recovery:**
- Automatic reconnection
- Status updates when reconnected
- No manual retry logic needed

## Performance Considerations

### Message Storage

**Approach:** Store all messages in Vec

**Rationale:**
- Simple and sufficient for MVP
- Fast appends (Vec::push is O(1) amortized)
- Fast rendering (Yew is efficient)

**Limitations:**
- Memory grows unbounded
- UI may slow down with thousands of messages

**Future Enhancement:**
- Add message limit (keep last 100)
- Add pagination
- Add virtualization for large lists

### Rendering

**Current:**
- Re-render entire message list on each update
- Yew's virtual DOM makes this efficient

**Optimization (if needed later):**
- Use `yew::virtual_dom::VNode::key` for list items
- Only re-render changed items

### Timestamp Updates

**Current:**
- Timestamps are static ("2s ago" when received)
- No live updating

**Future Enhancement:**
- Use `gloo-timers::callback::Interval` to update every minute
- Re-render relative timestamps

## Implementation Dependencies

### Cargo.toml

```toml
[package]
name = "message-watcher-frontend"
version = "0.1.0"
edition = "2021"

[dependencies]
yew = { version = "0.21", features = ["csr"] }
web-sys = { version = "0.3", features = ["EventSource", "MessageEvent"] }
wasm-bindgen = "0.2"
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
gloo-timers = "0.3"
log = "0.4"
wasm-logger = "0.2"
```

### index.html

```html
<!DOCTYPE html>
<html>
<head>
    <meta charset="utf-8" />
    <title>Message Watcher</title>
</head>
<body></body>
</html>
```

Trunk will inject the WASM loader automatically.

### Trunk.toml (Optional)

```toml
[build]
target = "index.html"

[serve]
port = 8080
```

## Development Workflow

### Setup

```bash
# Install trunk (if not already installed)
cargo install trunk

# Install wasm target
rustup target add wasm32-unknown-unknown
```

### Development

```bash
# Terminal 1: Start backend
cd message-extractor
mise run watcher:run

# Terminal 2: Start frontend
cd frontend
trunk serve

# Terminal 3: Test (optional)
curl -N http://localhost:3030/events
```

### Testing

**Manual Testing:**
1. Start backend (`mise run watcher:run`)
2. Start frontend (`trunk serve`)
3. Open browser to `http://localhost:8080`
4. Create/modify a file in `~/.claude/projects/`
5. Verify message appears in UI
6. Check connection status updates

**Test Scenarios:**
- Backend starts after frontend (reconnection)
- Backend stops while frontend running (error handling)
- Invalid JSON from backend (parse error handling)
- Many messages in quick succession (performance)

### Building for Production

```bash
cd frontend
trunk build --release
```

Output in `dist/` directory - can be served by any static file server.

## Future Enhancements (Out of Scope for MVP)

1. **Message Filtering**
   - Filter by provider
   - Filter by role
   - Search by content

2. **Advanced UI**
   - Dark mode
   - Message export
   - Copy to clipboard
   - Syntax highlighting for code

3. **Performance**
   - Message limit (keep last N)
   - Virtual scrolling
   - Pagination

4. **Features**
   - Message details modal
   - Statistics dashboard
   - Real-time message count
   - Session grouping

5. **Polish**
   - Loading animations
   - Better error messages
   - Keyboard shortcuts
   - Accessibility improvements

## Success Criteria

MVP is successful when:

- ✅ Frontend connects to backend SSE endpoint
- ✅ Messages display in real-time as they arrive
- ✅ Provider, role, and timestamp are visible
- ✅ Connection status is accurate
- ✅ Errors are handled gracefully (no crashes)
- ✅ Auto-reconnection works
- ✅ UI is readable and functional
- ✅ Can run locally with simple commands

## Technical Constraints

**Browser Compatibility:**
- Modern browsers with EventSource support
- Chrome, Firefox, Safari, Edge
- No IE11 support needed

**Backend Requirements:**
- message-watcher running on localhost:3030
- CORS enabled
- SSE endpoint at /events

**Build Requirements:**
- Rust stable
- wasm32-unknown-unknown target
- Trunk build tool

## Security Considerations

**For MVP (Development Only):**
- No authentication needed
- CORS allows all origins
- Localhost only

**For Production (Future):**
- Add authentication/authorization
- Restrict CORS to specific origins
- Use HTTPS
- Validate/sanitize message content
- Rate limiting on backend

## Summary

This design provides a minimal, focused Yew frontend that:
- Connects to the existing message-watcher backend via SSE
- Displays messages in real-time with metadata
- Shows connection status
- Handles errors gracefully
- Uses a single-component architecture for simplicity
- Can be extended easily in the future

The MVP focuses on core functionality with minimal complexity, making it fast to implement and easy to understand.
