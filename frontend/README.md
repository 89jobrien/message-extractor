# Message Watcher Frontend

Yew-based frontend for viewing AI assistant message history via HTTP requests.

## Prerequisites

```bash
# Install Trunk
cargo install --locked trunk

# Add WASM target
rustup target add wasm32-unknown-unknown
```

## Development

```bash
# Start backend (in project root)
mise run watcher:run

# Start frontend dev server (in this directory)
mise exec -- trunk serve
```

Open browser to `http://localhost:8080`

## Building for Production

```bash
mise exec -- trunk build --release
```

Output in `dist/` directory.

## Troubleshooting

### Connection Shows Error

**Problem**: Status shows "🔴 Error: Connection error"

**Solutions**:

1. Verify backend is running: `curl http://localhost:3030/health`
2. Check browser console for CORS errors
3. Try different browser (Firefox, Chrome)
4. Clear browser cache and reload

### No Messages Displaying

**Problem**: Shows "Waiting for messages..." indefinitely

**Solutions**:

1. Check connection status (should be 🟢 Connected)
2. Verify backend has session files to read
3. Open browser dev tools and check Network tab for `/messages` responses
4. Look for JavaScript errors in Console tab

### Dark Mode Not Persisting

**Problem**: Dark mode resets on page reload

**Solutions**:

1. Check if localStorage is enabled in browser
2. Try in incognito/private mode to rule out extensions
3. Clear site data and try again

### Export Button Does Nothing

**Problem**: Clicking EXPORT doesn't download file

**Solutions**:

1. Check browser's download blocker
2. Look for JavaScript errors in console
3. Verify messages are actually filtered (count > 0)
4. Try different browser

### Build Errors

**Problem**: `trunk serve` or `trunk build` fails

**Solutions**:

1. Ensure wasm32-unknown-unknown target is installed:

   ```bash
   rustup target add wasm32-unknown-unknown
   ```

2. Update trunk:

   ```bash
   cargo install --locked trunk --force
   ```

3. Clean and rebuild:

   ```bash
   trunk clean
   trunk serve
   ```

### High CPU Usage

**Problem**: Browser tab uses excessive CPU

**Solutions**:

1. Reduce update frequency (not currently configurable)
2. Enable conversational filter to reduce message count
3. Clear message history by reloading page

## Architecture

- **Yew 0.21** - Frontend framework
- **HTTP fetch** - Periodic refresh from backend
- **Single component** - All logic in App component

## Features

### Message Monitoring

- **HTTP refresh**: Fetches recent messages on a timer
- **Manual reload**: Refresh button to re-fetch recent messages
- **Full history**: Load all messages on demand

### Powerful Filtering

- **Provider filter**: Show only Claude, Cursor, Copilot, etc.
- **Conversational mode**: Hide system messages and XML content
- **Full-text search**: Find messages with highlighting
- **Dynamic counts**: See "N messages (filtered from M)"

### User Interface

- **Dark/Light mode**: Toggle with localStorage persistence
- **Expandable messages**: Click to expand/collapse
- **Session browser**: Shows which session each message is from
- **Provider badges**: Color-coded by assistant
- **Role indicators**: User (green) vs Assistant (purple)
- **Timestamps**: Relative time display

### Export & Analysis

- **JSON export**: Download filtered messages
- **Search highlighting**: Matches highlighted in yellow
- **Code block rendering**: Syntax-aware display
- **Monospace font**: SF Mono for readability

## UI Overview

```text
┌───────────────────────────────────────────────────────┐
│ MSG_WATCHER                                   [CTRL ▶]│
├───────────────────────────────────────────────────────┤
│ ┌─ Control Panel ─────────────────────────────────┐  │
│ │ Filter: [Conversational ▼]  Provider: [All ▼]  │  │
│ │ Search: [________________] [CLR]                │  │
│ │ [DARK] [EXPORT]                                 │  │
│ └─────────────────────────────────────────────────┘  │
├───────────────────────────────────────────────────────┤
│ ┌─ Live Ticker ───────────────────────────────────┐  │
│ │ CLAUDE/USER: Hello... → CURSOR/ASSISTANT: Hi...│  │
│ └─────────────────────────────────────────────────┘  │
├───────────────────────────────────────────────────────┤
│ 🟢 Connected                                          │
├───────────────────────────────────────────────────────┤
│ 42 messages           ARCHIVE EXPLORER                │
│                                                        │
│ CLAUDE / USER            session-123     2 mins ago ▶ │
│ ┃ How do I implement...                               │
│                                                        │
│ CLAUDE / ASSISTANT       session-123     2 mins ago ▶ │
│ ┃ You can implement that by...                        │
│                                                        │
│ CURSOR / USER            workspace-456   5 mins ago ▶ │
│ ┃ Debug this error...                                 │
└───────────────────────────────────────────────────────┘
```

## Keyboard Shortcuts

| Key           | Action               |
| ------------- | -------------------- |
| Click message | Expand/collapse      |
| CTRL button   | Toggle control panel |
| Search + type | Filter messages      |
| CLR button    | Clear search         |

## Configuration

### Changing the Backend URL

The frontend requests `http://localhost:3030/messages`. To change this:

Edit `src/app.rs` where the URL is constructed:

```rust
"http://your-backend:3030/messages?limit=500"
```

### Customizing Styles

All styles are inline in `app.rs`. To customize:

- Colors: Search for hex colors like `#3b82f6`
- Fonts: Change `'SF Mono', 'Monaco', 'Courier New'`
- Layout: Modify `max-width`, `padding`, `gap` values

### Message History Limit

The frontend requests recent messages by default and can load all on demand.
Use the Control Panel "Fetch Limit" field to adjust the limit (stored in localStorage).
The backend history cache is bounded by `max_history_size` in `message-watcher/src/config.rs`.
