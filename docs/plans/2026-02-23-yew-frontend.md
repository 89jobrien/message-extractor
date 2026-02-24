# Yew Frontend Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Build an MVP Yew frontend that connects to the message-watcher SSE endpoint and displays real-time messages with connection status.

**Architecture:** Single-component Yew app using web-sys EventSource API to consume SSE stream from localhost:3030/events. Messages stored in Vec state, rendered with inline CSS styling.

**Tech Stack:** Yew 0.21, web-sys, wasm-bindgen, Trunk (build tool)

---

## Task 1: Create Frontend Project

**Files:**
- Create: `frontend/Cargo.toml`
- Create: `frontend/index.html`
- Create: `frontend/src/main.rs`
- Create: `frontend/.gitignore`

**Step 1: Create frontend directory**

```bash
cd /Users/joe/dev/message-extractor
mkdir -p frontend/src
```

**Step 2: Create Cargo.toml**

Create `frontend/Cargo.toml`:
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
gloo-console = "0.3"
```

**Step 3: Create index.html**

Create `frontend/index.html`:
```html
<!DOCTYPE html>
<html>
<head>
    <meta charset="utf-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1" />
    <title>Message Watcher</title>
    <style>
        body {
            margin: 0;
            padding: 0;
            font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
        }
    </style>
</head>
<body></body>
</html>
```

**Step 4: Create minimal main.rs**

Create `frontend/src/main.rs`:
```rust
fn main() {
    yew::Renderer::<yew::html::Html>::new().render();
}
```

**Step 5: Create .gitignore**

Create `frontend/.gitignore`:
```
/target
/dist
Cargo.lock
```

**Step 6: Install Trunk**

```bash
cargo install --locked trunk
rustup target add wasm32-unknown-unknown
```

**Step 7: Verify it builds**

```bash
cd frontend
trunk build
```

Expected: Build succeeds, creates `dist/` directory

**Step 8: Commit**

```bash
git add frontend/
git commit -m "feat: create Yew frontend project scaffold

Initialize frontend with Yew dependencies and Trunk configuration.

Co-Authored-By: Claude Sonnet 4.5 <noreply@anthropic.com>"
```

---

## Task 2: Create Message Types

**Files:**
- Create: `frontend/src/types.rs`
- Modify: `frontend/src/main.rs`

**Step 1: Create types.rs with message structures**

Create `frontend/src/types.rs`:
```rust
use serde::Deserialize;

#[derive(Clone, PartialEq, Deserialize, Debug)]
pub struct MessageEvent {
    pub provider: String,
    pub file_path: String,
    pub message: Message,
}

#[derive(Clone, PartialEq, Deserialize, Debug)]
pub struct Message {
    pub role: String,
    pub content: String,
    pub timestamp: Option<String>,
}

#[derive(Clone, PartialEq, Debug)]
pub enum ConnectionStatus {
    Connecting,
    Connected,
    Disconnected,
    Error(String),
}

impl ConnectionStatus {
    pub fn color(&self) -> &str {
        match self {
            ConnectionStatus::Connected => "#22c55e",
            ConnectionStatus::Connecting => "#eab308",
            ConnectionStatus::Disconnected => "#6b7280",
            ConnectionStatus::Error(_) => "#ef4444",
        }
    }

    pub fn text(&self) -> String {
        match self {
            ConnectionStatus::Connected => "Connected".to_string(),
            ConnectionStatus::Connecting => "Connecting...".to_string(),
            ConnectionStatus::Disconnected => "Disconnected".to_string(),
            ConnectionStatus::Error(e) => format!("Error: {}", e),
        }
    }

    pub fn indicator(&self) -> &str {
        match self {
            ConnectionStatus::Connected => "🟢",
            ConnectionStatus::Connecting => "🟡",
            ConnectionStatus::Disconnected => "⚪",
            ConnectionStatus::Error(_) => "🔴",
        }
    }
}
```

**Step 2: Add module to main.rs**

Modify `frontend/src/main.rs`:
```rust
mod types;

fn main() {
    yew::Renderer::<yew::html::Html>::new().render();
}
```

**Step 3: Verify it compiles**

```bash
cd frontend
trunk build
```

Expected: Build succeeds

**Step 4: Commit**

```bash
git add frontend/src/types.rs frontend/src/main.rs
git commit -m "feat: add message and status types

Define MessageEvent, Message, and ConnectionStatus types for frontend.

Co-Authored-By: Claude Sonnet 4.5 <noreply@anthropic.com>"
```

---

## Task 3: Create App Component Structure

**Files:**
- Create: `frontend/src/app.rs`
- Modify: `frontend/src/main.rs`

**Step 1: Create app.rs with basic component**

Create `frontend/src/app.rs`:
```rust
use crate::types::{ConnectionStatus, MessageEvent};
use yew::prelude::*;

#[function_component(App)]
pub fn app() -> Html {
    let messages = use_state(Vec::<MessageEvent>::new);
    let connection_status = use_state(|| ConnectionStatus::Connecting);

    html! {
        <div style="min-height: 100vh; background: #f9fafb;">
            <div style="max-width: 1200px; margin: 0 auto; padding: 20px;">
                <h1 style="margin: 0 0 20px 0; color: #111827;">
                    {"Message Watcher"}
                </h1>

                // Status bar (to be filled in)
                <div style="background: white; border-radius: 8px; padding: 16px; margin-bottom: 20px; border: 1px solid #e5e7eb;">
                    <div style="display: flex; align-items: center; gap: 8px;">
                        <span>{ (*connection_status).indicator() }</span>
                        <span style={format!("color: {}; font-weight: 500;", (*connection_status).color())}>
                            { (*connection_status).text() }
                        </span>
                    </div>
                </div>

                // Message list (to be filled in)
                <div style="display: flex; flex-direction: column; gap: 12px;">
                    <p style="color: #6b7280;">{"Waiting for messages..."}</p>
                </div>
            </div>
        </div>
    }
}
```

**Step 2: Update main.rs to render App**

Modify `frontend/src/main.rs`:
```rust
mod app;
mod types;

use app::App;

fn main() {
    yew::Renderer::<App>::new().render();
}
```

**Step 3: Test in browser**

```bash
cd frontend
trunk serve
```

Open browser to `http://localhost:8080`
Expected: See "Message Watcher" header and "Connecting..." status

**Step 4: Commit**

```bash
git add frontend/src/app.rs frontend/src/main.rs
git commit -m "feat: create App component with status bar

Add basic App component structure with connection status display.

Co-Authored-By: Claude Sonnet 4.5 <noreply@anthropic.com>"
```

---

## Task 4: Implement SSE Connection

**Files:**
- Modify: `frontend/src/app.rs`

**Step 1: Add EventSource setup in use_effect**

Replace the App component in `frontend/src/app.rs` with:
```rust
use crate::types::{ConnectionStatus, MessageEvent};
use gloo_console as console;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use web_sys::EventSource;
use yew::prelude::*;

#[function_component(App)]
pub fn app() -> Html {
    let messages = use_state(Vec::<MessageEvent>::new);
    let connection_status = use_state(|| ConnectionStatus::Connecting);
    let event_source = use_state(|| None::<EventSource>);

    // Set up SSE connection
    {
        let messages = messages.clone();
        let connection_status = connection_status.clone();
        let event_source = event_source.clone();

        use_effect_with((), move |_| {
            console::log!("Setting up EventSource connection...");

            let es = match EventSource::new("http://localhost:3030/events") {
                Ok(es) => es,
                Err(e) => {
                    console::error!("Failed to create EventSource:", format!("{:?}", e));
                    connection_status.set(ConnectionStatus::Error("Failed to connect".to_string()));
                    return || {};
                }
            };

            // onopen handler
            {
                let connection_status = connection_status.clone();
                let onopen = Closure::wrap(Box::new(move |_event: web_sys::Event| {
                    console::log!("SSE connection opened");
                    connection_status.set(ConnectionStatus::Connected);
                }) as Box<dyn FnMut(_)>);
                es.set_onopen(Some(onopen.as_ref().unchecked_ref()));
                onopen.forget();
            }

            // onmessage handler
            {
                let messages = messages.clone();
                let onmessage = Closure::wrap(Box::new(move |event: web_sys::MessageEvent| {
                    if let Some(data) = event.data().as_string() {
                        console::log!("Received message:", &data);
                        match serde_json::from_str::<MessageEvent>(&data) {
                            Ok(msg) => {
                                let mut current = (*messages).clone();
                                current.push(msg);
                                messages.set(current);
                            }
                            Err(e) => {
                                console::error!("Failed to parse message:", format!("{:?}", e));
                            }
                        }
                    }
                }) as Box<dyn FnMut(_)>);
                es.set_onmessage(Some(onmessage.as_ref().unchecked_ref()));
                onmessage.forget();
            }

            // onerror handler
            {
                let connection_status = connection_status.clone();
                let onerror = Closure::wrap(Box::new(move |_event: web_sys::Event| {
                    console::error!("SSE connection error");
                    connection_status.set(ConnectionStatus::Error("Connection error".to_string()));
                }) as Box<dyn FnMut(_)>);
                es.set_onerror(Some(onerror.as_ref().unchecked_ref()));
                onerror.forget();
            }

            event_source.set(Some(es));

            // Cleanup on unmount
            || {
                console::log!("Cleaning up EventSource");
            }
        });
    }

    html! {
        <div style="min-height: 100vh; background: #f9fafb;">
            <div style="max-width: 1200px; margin: 0 auto; padding: 20px;">
                <h1 style="margin: 0 0 20px 0; color: #111827;">
                    {"Message Watcher"}
                </h1>

                // Status bar
                <div style="background: white; border-radius: 8px; padding: 16px; margin-bottom: 20px; border: 1px solid #e5e7eb;">
                    <div style="display: flex; align-items: center; gap: 8px;">
                        <span>{ (*connection_status).indicator() }</span>
                        <span style={format!("color: {}; font-weight: 500;", (*connection_status).color())}>
                            { (*connection_status).text() }
                        </span>
                    </div>
                </div>

                // Message list
                <div style="display: flex; flex-direction: column; gap: 12px;">
                    {
                        if messages.is_empty() {
                            html! { <p style="color: #6b7280;">{"Waiting for messages..."}</p> }
                        } else {
                            html! {
                                <>
                                    { for messages.iter().map(render_message) }
                                </>
                            }
                        }
                    }
                </div>
            </div>
        </div>
    }
}

fn render_message(event: &MessageEvent) -> Html {
    html! {
        <div style="background: white; border-radius: 8px; padding: 16px; border: 1px solid #e5e7eb;">
            <div style="display: flex; gap: 8px; margin-bottom: 8px; align-items: center;">
                <span style="background: #3b82f6; color: white; padding: 4px 8px; border-radius: 4px; font-size: 12px; font-weight: 500;">
                    { &event.provider }
                </span>
                <span style="color: #6b7280; font-size: 14px;">
                    { &event.message.role }
                </span>
                {
                    if let Some(ts) = &event.message.timestamp {
                        html! {
                            <span style="color: #9ca3af; font-size: 12px;">
                                { format!("• {}", ts) }
                            </span>
                        }
                    } else {
                        html! {}
                    }
                }
            </div>
            <div style="font-family: monospace; white-space: pre-wrap; color: #111827;">
                { &event.message.content }
            </div>
        </div>
    }
}
```

**Step 2: Test with backend running**

Terminal 1:
```bash
cd /Users/joe/dev/message-extractor
mise run watcher:run
```

Terminal 2:
```bash
cd /Users/joe/dev/message-extractor/frontend
trunk serve
```

Open browser to `http://localhost:8080`
Expected: Status shows "Connected", messages appear when backend sends them

**Step 3: Commit**

```bash
git add frontend/src/app.rs
git commit -m "feat: implement SSE connection and message display

Connect to localhost:3030/events via EventSource.
Parse and display incoming MessageEvents in real-time.

Co-Authored-By: Claude Sonnet 4.5 <noreply@anthropic.com>"
```

---

## Task 5: Add Auto-Scroll to Latest Message

**Files:**
- Modify: `frontend/src/app.rs`

**Step 1: Add scroll effect when messages update**

Add this hook after the EventSource effect in the App component:

```rust
// Auto-scroll to bottom when messages update
{
    let messages = messages.clone();
    use_effect_with(messages.len(), move |_| {
        if let Some(window) = web_sys::window() {
            window.scroll_to_with_x_and_y(0.0, window.document()
                .and_then(|d| d.document_element())
                .map(|e| e.scroll_height() as f64)
                .unwrap_or(0.0));
        }
        || {}
    });
}
```

**Step 2: Test auto-scroll**

With backend and frontend running, trigger multiple messages.
Expected: Window auto-scrolls to show latest message

**Step 3: Commit**

```bash
git add frontend/src/app.rs
git commit -m "feat: add auto-scroll to latest message

Automatically scroll to bottom when new messages arrive.

Co-Authored-By: Claude Sonnet 4.5 <noreply@anthropic.com>"
```

---

## Task 6: Add README Documentation

**Files:**
- Create: `frontend/README.md`

**Step 1: Create README**

Create `frontend/README.md`:
```markdown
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
trunk serve
```

Open browser to `http://localhost:8080`

## Building for Production

```bash
trunk build --release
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
```

**Step 2: Commit**

```bash
git add frontend/README.md
git commit -m "docs: add frontend README

Document setup, development workflow, and architecture.

Co-Authored-By: Claude Sonnet 4.5 <noreply@anthropic.com>"
```

---

## Task 7: Update Root README

**Files:**
- Modify: `README.md`

**Step 1: Add frontend section**

Add to `README.md` after the message-watcher section:

```markdown

### frontend

Yew-based web UI for viewing message streams in real-time.

See [frontend/README.md](frontend/README.md) for details.

**Quick start:**
```bash
cd frontend
trunk serve
```
```

**Step 2: Commit**

```bash
git add README.md
git commit -m "docs: add frontend to root README

Link to frontend documentation and quick start.

Co-Authored-By: Claude Sonnet 4.5 <noreply@anthropic.com>"
```

---

## Task 8: Add Mise Tasks for Frontend

**Files:**
- Modify: `.mise.toml`

**Step 1: Add frontend tasks**

Add to `.mise.toml` before the `[env]` section:

```toml
# Frontend Tasks
[tasks."frontend:serve"]
description = "Run frontend dev server with hot reload"
dir = "frontend"
run = "trunk serve"

[tasks."frontend:build"]
description = "Build frontend for development"
dir = "frontend"
run = "trunk build"

[tasks."frontend:build-release"]
description = "Build optimized frontend for production"
dir = "frontend"
run = "trunk build --release"

[tasks."frontend:clean"]
description = "Clean frontend build artifacts"
dir = "frontend"
run = "trunk clean"

[tasks."dev:fullstack"]
description = "Run both backend and frontend in parallel (requires tmux or separate terminals)"
run = [
    "echo 'Terminal 1: mise run watcher:run'",
    "echo 'Terminal 2: mise run frontend:serve'",
    "echo 'Open http://localhost:8080'"
]
```

**Step 2: Commit**

```bash
git add .mise.toml
git commit -m "feat: add frontend tasks to mise config

Add tasks for frontend dev server, building, and cleanup.

Co-Authored-By: Claude Sonnet 4.5 <noreply@anthropic.com>"
```

---

## Success Criteria

- ✅ Frontend project created with Yew and dependencies
- ✅ Types defined for MessageEvent and ConnectionStatus
- ✅ App component renders with status bar
- ✅ SSE connection established to backend
- ✅ Messages display in real-time
- ✅ Connection status updates correctly
- ✅ Auto-scroll to latest message works
- ✅ Documentation complete
- ✅ Mise tasks configured
- ✅ Can run full stack with simple commands

## Testing Checklist

**Manual Tests:**
1. Start backend, then frontend → Status shows Connected
2. Start frontend, then backend → Reconnects automatically
3. Create/modify file in `~/.claude/projects/` → Message appears in UI
4. Stop backend while frontend running → Status shows Error
5. Restart backend → Reconnects and shows Connected
6. Multiple rapid messages → All display, auto-scrolls

**Visual Tests:**
1. Provider badges show correct names
2. Roles display (User/Assistant/System)
3. Timestamps appear if present
4. Status colors match state (green/yellow/red)
5. Messages are readable with good spacing
6. Scrolling works smoothly

## Next Steps

After implementation, consider:
1. Add message filtering (by provider, role)
2. Add search functionality
3. Add message export
4. Improve styling with dark mode
5. Add keyboard shortcuts
6. Add accessibility improvements
