# Message Watcher Frontend

Yew-based frontend for viewing real-time AI assistant message streams via Server-Sent Events.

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

## Architecture

- **Yew 0.21** - Frontend framework
- **EventSource** - SSE client (via web-sys)
- **Single component** - All logic in App component

## Features

- Real-time message streaming
- Connection status indicator
- Auto-scroll to latest message
- Provider and role badges
- Timestamp display
- Minimal inline styling
