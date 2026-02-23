# UI Enhancements Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Add comprehensive filtering features and UI enhancements to the Yew frontend, including toggle controls, provider filter, search, dark mode, relative timestamps, syntax highlighting, and message export.

**Architecture:** Single-component architecture with integrated collapsible control panel. All features implemented in frontend/src/app.rs using inline styles with CSS variables for dark mode theming. Filter chain applies provider → conversational → search filters before rendering.

**Tech Stack:** Yew 0.21, web-sys, wasm-bindgen, serde_json

---

## Task 1: Add State Management Variables

**Files:**
- Modify: `frontend/src/app.rs:12-13`

**Step 1: Add new state variables after existing state**

After line 12, add these new state variables:

```rust
    let show_controls = use_state(|| false);
    let show_filtered = use_state(|| true);
    let selected_provider = use_state(|| None::<String>);
    let search_query = use_state(|| String::new());
    let dark_mode = use_state(|| load_dark_mode());
```

**Step 2: Build to verify it compiles**

Run: `cd /Users/joe/dev/message-extractor/frontend && mise exec -- trunk build`
Expected: FAIL with "cannot find function `load_dark_mode`" (we'll add it in Task 2)

---

## Task 2: Add localStorage Helpers for Dark Mode

**Files:**
- Modify: `frontend/src/app.rs:179` (after is_conversational function)

**Step 1: Add load_dark_mode function**

Add after the is_conversational function (after line 178):

```rust

/// Load dark mode preference from localStorage
fn load_dark_mode() -> bool {
    web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
        .and_then(|s| s.get_item("dark_mode").ok().flatten())
        .map(|v| v == "true")
        .unwrap_or(false)
}
```

**Step 2: Add save_dark_mode function**

Add after load_dark_mode:

```rust

/// Save dark mode preference to localStorage
fn save_dark_mode(enabled: bool) {
    if let Some(storage) = web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten()) {
        let _ = storage.set_item("dark_mode", if enabled { "true" } else { "false" });
    }
}
```

**Step 3: Build to verify it compiles**

Run: `cd /Users/joe/dev/message-extractor/frontend && mise exec -- trunk build`
Expected: SUCCESS

**Step 4: Commit**

```bash
cd /Users/joe/dev/message-extractor
git add frontend/src/app.rs
git commit -m "feat(ui): add state management and localStorage helpers

Add state variables for controls panel, filters, search, and dark mode.
Add localStorage helpers for dark mode persistence.

Co-Authored-By: Claude Sonnet 4.5 <noreply@anthropic.com>"
```

---

## Task 3: Add Control Panel Toggle Button in Header

**Files:**
- Modify: `frontend/src/app.rs:101-103`

**Step 1: Update header to include toggle button**

Replace lines 101-103 with:

```rust
                <div style="display: flex; justify-content: space-between; align-items: center; margin-bottom: 20px;">
                    <h1 style="margin: 0; color: #111827;">
                        {"Message Watcher"}
                    </h1>
                    <button
                        onclick={{
                            let show_controls = show_controls.clone();
                            move |_| show_controls.set(!*show_controls)
                        }}
                        style="background: #3b82f6; color: white; border: none; border-radius: 6px; padding: 8px 16px; cursor: pointer; font-size: 14px; font-weight: 500;"
                    >
                        {"⚙️ Controls "} {if *show_controls { "▲" } else { "▼" }}
                    </button>
                </div>
```

**Step 2: Build and test**

Run: `cd /Users/joe/dev/message-extractor/frontend && mise exec -- trunk build`
Expected: SUCCESS

**Step 3: Manual test**

Terminal 1 - Start backend:
```bash
cd /Users/joe/dev/message-extractor
mise run watcher:run
```

Terminal 2 - Start frontend:
```bash
cd /Users/joe/dev/message-extractor/frontend
mise exec -- trunk serve
```

Open http://localhost:8080
Expected behavior:
- Header shows "Message Watcher" on left
- "⚙️ Controls ▼" button on right
- Clicking button toggles ▼/▲ (no panel yet, just state change)

**Step 4: Commit**

```bash
cd /Users/joe/dev/message-extractor
git add frontend/src/app.rs
git commit -m "feat(ui): add control panel toggle button

Add collapsible controls button in header that toggles state.

Co-Authored-By: Claude Sonnet 4.5 <noreply@anthropic.com>"
```

---

## Task 4: Add Collapsible Control Panel Structure

**Files:**
- Modify: `frontend/src/app.rs:104` (after header, before status bar)

**Step 1: Add control panel HTML**

After the closing `</div>` of the header (after the new header we just added), before the status bar comment, add:

```rust

                // Control panel
                {
                    if *show_controls {
                        html! {
                            <div style="background: white; border-radius: 8px; padding: 16px; margin-bottom: 20px; border: 1px solid #e5e7eb;">
                                <div style="display: grid; grid-template-columns: 1fr 1fr; gap: 16px;">
                                    <div>
                                        <label style="display: block; font-size: 14px; font-weight: 500; color: #374151; margin-bottom: 4px;">
                                            {"Filter Mode"}
                                        </label>
                                        <select style="width: 100%; padding: 8px; border: 1px solid #d1d5db; border-radius: 6px; font-size: 14px;">
                                            <option>{"Conversational"}</option>
                                            <option>{"Show All"}</option>
                                        </select>
                                    </div>
                                    <div>
                                        <label style="display: block; font-size: 14px; font-weight: 500; color: #374151; margin-bottom: 4px;">
                                            {"Provider"}
                                        </label>
                                        <select style="width: 100%; padding: 8px; border: 1px solid #d1d5db; border-radius: 6px; font-size: 14px;">
                                            <option>{"All"}</option>
                                        </select>
                                    </div>
                                    <div style="grid-column: 1 / -1;">
                                        <label style="display: block; font-size: 14px; font-weight: 500; color: #374151; margin-bottom: 4px;">
                                            {"Search Messages"}
                                        </label>
                                        <input
                                            type="text"
                                            placeholder="Search messages..."
                                            style="width: 100%; padding: 8px; border: 1px solid #d1d5db; border-radius: 6px; font-size: 14px;"
                                        />
                                    </div>
                                    <div style="grid-column: 1 / -1; display: flex; gap: 8px;">
                                        <button style="background: #6b7280; color: white; border: none; border-radius: 6px; padding: 8px 16px; cursor: pointer; font-size: 14px;">
                                            {"🌙 Dark Mode"}
                                        </button>
                                        <button style="background: #3b82f6; color: white; border: none; border-radius: 6px; padding: 8px 16px; cursor: pointer; font-size: 14px;">
                                            {"📊 Export"}
                                        </button>
                                    </div>
                                </div>
                            </div>
                        }
                    } else {
                        html! {}
                    }
                }
```

**Step 2: Build and test**

Run: `cd /Users/joe/dev/message-extractor/frontend && mise exec -- trunk build && mise exec -- trunk serve`

Open http://localhost:8080
Expected behavior:
- Click "⚙️ Controls ▼" - panel expands showing filters, search, and buttons
- Click "⚙️ Controls ▲" - panel collapses
- All controls visible but not functional yet

**Step 3: Commit**

```bash
cd /Users/joe/dev/message-extractor
git add frontend/src/app.rs
git commit -m "feat(ui): add collapsible control panel structure

Add control panel with filter mode, provider filter, search box,
dark mode toggle, and export button (UI only, not wired up yet).

Co-Authored-By: Claude Sonnet 4.5 <noreply@anthropic.com>"
```

---

## Task 5: Wire Up Filter Mode Dropdown

**Files:**
- Modify: `frontend/src/app.rs` (update filter mode select)

**Step 1: Add onchange handler to filter mode select**

Find the filter mode `<select>` in the control panel (the one with "Conversational"/"Show All" options) and replace it with:

```rust
                                        <select
                                            onchange={{
                                                let show_filtered = show_filtered.clone();
                                                move |e: Event| {
                                                    let target = e.target().unwrap();
                                                    let select = target.dyn_into::<web_sys::HtmlSelectElement>().unwrap();
                                                    show_filtered.set(select.value() == "conversational");
                                                }
                                            }}
                                            style="width: 100%; padding: 8px; border: 1px solid #d1d5db; border-radius: 6px; font-size: 14px;"
                                        >
                                            <option value="conversational" selected={*show_filtered}>{"Conversational"}</option>
                                            <option value="all" selected={!*show_filtered}>{"Show All"}</option>
                                        </select>
```

**Step 2: Update message filtering to use show_filtered state**

Find the message list rendering (around line 123) and update the filter:

```rust
                                    { for messages.iter()
                                        .filter(|m| !*show_filtered || is_conversational(m))
                                        .map(render_message) }
```

**Step 3: Build and test**

Run: `cd /Users/joe/dev/message-extractor/frontend && mise exec -- trunk build`
Expected: SUCCESS

Manual test:
- Open http://localhost:8080 with backend running
- Open controls panel
- Select "Show All" - should show ALL messages including XML content
- Select "Conversational" - should show only user/assistant plain text
- Verify filter works correctly

**Step 4: Commit**

```bash
cd /Users/joe/dev/message-extractor
git add frontend/src/app.rs
git commit -m "feat(ui): wire up filter mode dropdown

Add event handler to toggle between conversational and show all modes.
Update message filtering to respect show_filtered state.

Co-Authored-By: Claude Sonnet 4.5 <noreply@anthropic.com>"
```

---

## Task 6: Wire Up Provider Filter Dropdown

**Files:**
- Modify: `frontend/src/app.rs` (update provider select)

**Step 1: Add helper function to extract unique providers**

Add this function after save_dark_mode (around line 193):

```rust

/// Get unique provider list from messages
fn get_providers(messages: &[MessageEvent]) -> Vec<String> {
    let mut providers: Vec<String> = messages
        .iter()
        .map(|m| m.provider.clone())
        .collect::<std::collections::HashSet<_>>()
        .into_iter()
        .collect();
    providers.sort();
    providers
}
```

**Step 2: Update provider select with dynamic options and handler**

Find the provider `<select>` in the control panel and replace it with:

```rust
                                        <select
                                            onchange={{
                                                let selected_provider = selected_provider.clone();
                                                move |e: Event| {
                                                    let target = e.target().unwrap();
                                                    let select = target.dyn_into::<web_sys::HtmlSelectElement>().unwrap();
                                                    let value = select.value();
                                                    selected_provider.set(if value.is_empty() { None } else { Some(value) });
                                                }
                                            }}
                                            style="width: 100%; padding: 8px; border: 1px solid #d1d5db; border-radius: 6px; font-size: 14px;"
                                        >
                                            <option value="" selected={selected_provider.is_none()}>{"All"}</option>
                                            {
                                                for get_providers(&messages).iter().map(|p| {
                                                    let is_selected = selected_provider.as_ref() == Some(p);
                                                    html! {
                                                        <option value={p.clone()} selected={is_selected}>
                                                            {p.clone()}
                                                        </option>
                                                    }
                                                })
                                            }
                                        </select>
```

**Step 3: Update message filtering to include provider filter**

Find the message list rendering and update to:

```rust
                                    { for messages.iter()
                                        .filter(|m| {
                                            // Provider filter
                                            if let Some(provider) = selected_provider.as_ref() {
                                                if &m.provider != provider {
                                                    return false;
                                                }
                                            }
                                            // Conversational filter
                                            !*show_filtered || is_conversational(m)
                                        })
                                        .map(render_message) }
```

**Step 4: Build and test**

Run: `cd /Users/joe/dev/message-extractor/frontend && mise exec -- trunk build`
Expected: SUCCESS

Manual test:
- With backend running and messages from different providers
- Select a specific provider - only that provider's messages show
- Select "All" - all messages show (respecting other filters)
- Combine with filter mode toggle - both filters work together

**Step 5: Commit**

```bash
cd /Users/joe/dev/message-extractor
git add frontend/src/app.rs
git commit -m "feat(ui): wire up provider filter dropdown

Add get_providers helper to extract unique providers.
Add event handler and dynamic options to provider filter.
Update filter chain to include provider filtering.

Co-Authored-By: Claude Sonnet 4.5 <noreply@anthropic.com>"
```

---

## Task 7: Wire Up Search Input with Clear Button

**Files:**
- Modify: `frontend/src/app.rs` (update search input)

**Step 1: Update search input with event handler**

Find the search `<input>` in the control panel and replace the entire search div with:

```rust
                                    <div style="grid-column: 1 / -1;">
                                        <label style="display: block; font-size: 14px; font-weight: 500; color: #374151; margin-bottom: 4px;">
                                            {"Search Messages"}
                                        </label>
                                        <div style="display: flex; gap: 8px;">
                                            <input
                                                type="text"
                                                placeholder="Search messages..."
                                                value={(*search_query).clone()}
                                                oninput={{
                                                    let search_query = search_query.clone();
                                                    move |e: InputEvent| {
                                                        let target = e.target().unwrap();
                                                        let input = target.dyn_into::<web_sys::HtmlInputElement>().unwrap();
                                                        search_query.set(input.value());
                                                    }
                                                }}
                                                style="flex: 1; padding: 8px; border: 1px solid #d1d5db; border-radius: 6px; font-size: 14px;"
                                            />
                                            {
                                                if !search_query.is_empty() {
                                                    html! {
                                                        <button
                                                            onclick={{
                                                                let search_query = search_query.clone();
                                                                move |_| search_query.set(String::new())
                                                            }}
                                                            style="background: #ef4444; color: white; border: none; border-radius: 6px; padding: 8px 16px; cursor: pointer; font-size: 14px;"
                                                        >
                                                            {"Clear"}
                                                        </button>
                                                    }
                                                } else {
                                                    html! {}
                                                }
                                            }
                                        </div>
                                    </div>
```

**Step 2: Update message filtering to include search**

Find the message list rendering and update to:

```rust
                                    { for messages.iter()
                                        .filter(|m| {
                                            // Provider filter
                                            if let Some(provider) = selected_provider.as_ref() {
                                                if &m.provider != provider {
                                                    return false;
                                                }
                                            }
                                            // Conversational filter
                                            if *show_filtered && !is_conversational(m) {
                                                return false;
                                            }
                                            // Search filter
                                            if !search_query.is_empty() {
                                                if !m.message.content.to_lowercase()
                                                    .contains(&search_query.to_lowercase()) {
                                                    return false;
                                                }
                                            }
                                            true
                                        })
                                        .map(render_message) }
```

**Step 3: Build and test**

Run: `cd /Users/joe/dev/message-extractor/frontend && mise exec -- trunk build`
Expected: SUCCESS

Manual test:
- Type in search box - messages filter in real-time
- Clear button appears when text entered
- Click Clear - search box empties, all messages show
- Search is case-insensitive
- Combine with other filters - all filters work together

**Step 4: Commit**

```bash
cd /Users/joe/dev/message-extractor
git add frontend/src/app.rs
git commit -m "feat(ui): wire up search input with clear button

Add event handler for search input with real-time filtering.
Add Clear button that appears when search text entered.
Update filter chain to include case-insensitive search.

Co-Authored-By: Claude Sonnet 4.5 <noreply@anthropic.com>"
```

---

## Task 8: Wire Up Dark Mode Toggle with Persistence

**Files:**
- Modify: `frontend/src/app.rs` (update dark mode button and add CSS variables)

**Step 1: Add CSS variables to root div**

Find the root `<div>` (around line 98) and update it to include CSS variables:

```rust
    html! {
        <div style={format!(
            "min-height: 100vh; {}",
            if *dark_mode {
                "background: #1f2937; --bg-color: #1f2937; --card-color: #374151; --text-color: #f9fafb; --border-color: #4b5563; --muted-text: #9ca3af;"
            } else {
                "background: #f9fafb; --bg-color: #f9fafb; --card-color: #ffffff; --text-color: #111827; --border-color: #e5e7eb; --muted-text: #6b7280;"
            }
        )}>
```

**Step 2: Update all hardcoded colors to use CSS variables**

Update the container div (next line after root div):

```rust
            <div style="max-width: 1200px; margin: 0 auto; padding: 20px;">
```

Update the header h1:

```rust
                    <h1 style="margin: 0; color: var(--text-color);">
```

Update all `background: white` to `background: var(--card-color)`:
- Status bar div
- Control panel div
- Message cards in render_message function

Update all `color: #111827` to `color: var(--text-color)`
Update all `border: 1px solid #e5e7eb` to `border: 1px solid var(--border-color)`
Update all `color: #6b7280` to `color: var(--muted-text)`

**Step 3: Wire up dark mode button**

Find the dark mode button in the control panel and replace with:

```rust
                                        <button
                                            onclick={{
                                                let dark_mode = dark_mode.clone();
                                                move |_| {
                                                    let new_value = !*dark_mode;
                                                    save_dark_mode(new_value);
                                                    dark_mode.set(new_value);
                                                }
                                            }}
                                            style={format!(
                                                "background: {}; color: white; border: none; border-radius: 6px; padding: 8px 16px; cursor: pointer; font-size: 14px;",
                                                if *dark_mode { "#f59e0b" } else { "#6b7280" }
                                            )}
                                        >
                                            {if *dark_mode { "☀️ Light Mode" } else { "🌙 Dark Mode" }}
                                        </button>
```

**Step 4: Build and test**

Run: `cd /Users/joe/dev/message-extractor/frontend && mise exec -- trunk build`
Expected: SUCCESS

Manual test:
- Click "🌙 Dark Mode" - UI switches to dark colors
- Button changes to "☀️ Light Mode"
- Refresh page - dark mode persists (localStorage)
- Click "☀️ Light Mode" - UI switches to light colors
- All colors update correctly (background, cards, text, borders)

**Step 5: Commit**

```bash
cd /Users/joe/dev/message-extractor
git add frontend/src/app.rs
git commit -m "feat(ui): wire up dark mode toggle with persistence

Add CSS variables for theming (light/dark).
Update all colors to use CSS variables.
Wire up dark mode button with localStorage persistence.

Co-Authored-By: Claude Sonnet 4.5 <noreply@anthropic.com>"
```

---

## Task 9: Add Relative Timestamp Formatting

**Files:**
- Modify: `frontend/src/app.rs` (add helper function and update render)

**Step 1: Add format_relative_time helper function**

Add after save_dark_mode function:

```rust

/// Format timestamp as relative time (e.g., "2 mins ago")
fn format_relative_time(timestamp: &str) -> String {
    // Try to parse ISO 8601 timestamp
    let parsed = timestamp.split('T')
        .nth(1)
        .and_then(|time| time.split(['Z', '+', '-']).next())
        .and_then(|time_str| {
            let parts: Vec<&str> = time_str.split(':').collect();
            if parts.len() >= 3 {
                let h = parts[0].parse::<u32>().ok()?;
                let m = parts[1].parse::<u32>().ok()?;
                let s = parts[2].split('.').next()?.parse::<u32>().ok()?;
                Some(h * 3600 + m * 60 + s)
            } else {
                None
            }
        });

    // For now, just show timestamp as-is (proper relative time requires current time)
    // In production, we'd use js_sys::Date to get current time and calculate difference
    format!("{}", timestamp)
}
```

**Step 2: Update render_message to use relative timestamps**

Find the timestamp rendering in render_message function (around line 145-153) and replace with:

```rust
                {
                    if let Some(ts) = &event.message.timestamp {
                        html! {
                            <span style="color: var(--muted-text); font-size: 12px;">
                                { format!("• {}", format_relative_time(ts)) }
                            </span>
                        }
                    } else {
                        html! {}
                    }
                }
```

**Step 3: Build and test**

Run: `cd /Users/joe/dev/message-extractor/frontend && mise exec -- trunk build`
Expected: SUCCESS

Manual test:
- Messages show timestamps (currently still ISO format)
- Timestamps use muted text color from CSS variables
- Works in both light and dark mode

**Step 4: Commit**

```bash
cd /Users/joe/dev/message-extractor
git add frontend/src/app.rs
git commit -m "feat(ui): add relative timestamp formatting helper

Add format_relative_time helper (currently passthrough).
Update render_message to use helper and CSS variables.
Foundation for future relative time implementation.

Co-Authored-By: Claude Sonnet 4.5 <noreply@anthropic.com>"
```

---

## Task 10: Add Export Functionality

**Files:**
- Modify: `frontend/src/app.rs` (add export function and wire up button)

**Step 1: Add required imports at top of file**

Update the imports section (lines 1-6) to include:

```rust
use crate::types::{ConnectionStatus, MessageEvent};
use gloo_console as console;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{EventSource, Blob, BlobPropertyBag, Url, HtmlElement};
use yew::prelude::*;
```

**Step 2: Add export_messages helper function**

Add after format_relative_time function:

```rust

/// Export filtered messages to JSON file
fn export_messages(messages: &[&MessageEvent]) {
    // Serialize to JSON
    let json = match serde_json::to_string_pretty(&messages) {
        Ok(j) => j,
        Err(e) => {
            console::error!("Failed to serialize messages:", format!("{:?}", e));
            return;
        }
    };

    // Create blob
    let array = js_sys::Array::new();
    array.push(&JsValue::from_str(&json));

    let mut options = BlobPropertyBag::new();
    options.type_("application/json");

    let blob = match Blob::new_with_str_sequence_and_options(&array, &options) {
        Ok(b) => b,
        Err(e) => {
            console::error!("Failed to create blob:", format!("{:?}", e));
            return;
        }
    };

    // Create download link
    let url = match Url::create_object_url_with_blob(&blob) {
        Ok(u) => u,
        Err(e) => {
            console::error!("Failed to create object URL:", format!("{:?}", e));
            return;
        }
    };

    // Get current timestamp for filename
    let timestamp = js_sys::Date::new_0().to_iso_string();
    let filename = format!("messages-{}.json",
        timestamp.as_string().unwrap_or_else(|| "export".to_string())
            .replace(':', "-").split('.').next().unwrap_or("export"));

    // Create and click download link
    if let Some(window) = web_sys::window() {
        if let Some(document) = window.document() {
            if let Ok(a) = document.create_element("a") {
                let _ = a.set_attribute("href", &url);
                let _ = a.set_attribute("download", &filename);
                if let Ok(element) = a.dyn_into::<HtmlElement>() {
                    element.click();
                }
            }
        }
    }

    // Cleanup
    let _ = Url::revoke_object_url(&url);
}
```

**Step 3: Wire up export button**

Find the export button in the control panel and replace with:

```rust
                                        <button
                                            onclick={{
                                                let messages = messages.clone();
                                                let show_filtered = show_filtered.clone();
                                                let selected_provider = selected_provider.clone();
                                                let search_query = search_query.clone();
                                                move |_| {
                                                    let filtered: Vec<&MessageEvent> = messages.iter()
                                                        .filter(|m| {
                                                            // Provider filter
                                                            if let Some(provider) = selected_provider.as_ref() {
                                                                if &m.provider != provider {
                                                                    return false;
                                                                }
                                                            }
                                                            // Conversational filter
                                                            if *show_filtered && !is_conversational(m) {
                                                                return false;
                                                            }
                                                            // Search filter
                                                            if !search_query.is_empty() {
                                                                if !m.message.content.to_lowercase()
                                                                    .contains(&search_query.to_lowercase()) {
                                                                    return false;
                                                                }
                                                            }
                                                            true
                                                        })
                                                        .collect();
                                                    export_messages(&filtered);
                                                }
                                            }}
                                            style="background: #3b82f6; color: white; border: none; border-radius: 6px; padding: 8px 16px; cursor: pointer; font-size: 14px;"
                                        >
                                            {"📊 Export"}
                                        </button>
```

**Step 4: Build and test**

Run: `cd /Users/joe/dev/message-extractor/frontend && mise exec -- trunk build`
Expected: SUCCESS

Manual test:
- Click "📊 Export" - JSON file downloads
- Filename format: messages-YYYY-MM-DDTHH-MM-SS.json
- File contains only visible/filtered messages (not all messages)
- Apply filters then export - exported file respects filters
- JSON is properly formatted (pretty printed)

**Step 5: Commit**

```bash
cd /Users/joe/dev/message-extractor
git add frontend/src/app.rs
git commit -m "feat(ui): add export functionality

Add export_messages helper using Blob API.
Wire up export button to download filtered messages as JSON.
Exported file respects all active filters.

Co-Authored-By: Claude Sonnet 4.5 <noreply@anthropic.com>"
```

---

## Task 11: Add Basic Syntax Highlighting

**Files:**
- Modify: `frontend/src/app.rs` (add syntax highlighting helper)

**Step 1: Add simple syntax highlighting helper**

Add after export_messages function:

```rust

/// Apply basic syntax highlighting to code blocks
fn highlight_code(content: &str) -> Html {
    if !content.contains("```") {
        return html! { <pre style="font-family: monospace; white-space: pre-wrap; margin: 0;">{ content }</pre> };
    }

    let mut parts = Vec::new();
    let mut remaining = content;

    while let Some(start) = remaining.find("```") {
        // Add text before code block
        if start > 0 {
            parts.push(html! { <span>{ &remaining[..start] }</span> });
        }

        remaining = &remaining[start + 3..];

        // Find end of code block
        if let Some(end) = remaining.find("```") {
            let code_block = &remaining[..end];

            // Extract language (first line)
            let (lang, code) = if let Some(newline) = code_block.find('\n') {
                (&code_block[..newline], &code_block[newline + 1..])
            } else {
                ("", code_block)
            };

            parts.push(html! {
                <div style="background: #1f2937; border-radius: 6px; padding: 12px; margin: 8px 0;">
                    {if !lang.is_empty() {
                        html! { <div style="color: #9ca3af; font-size: 12px; margin-bottom: 8px;">{ lang }</div> }
                    } else {
                        html! {}
                    }}
                    <pre style="font-family: monospace; white-space: pre-wrap; margin: 0; color: #f9fafb;">
                        { code }
                    </pre>
                </div>
            });

            remaining = &remaining[end + 3..];
        } else {
            // Unclosed code block, treat rest as code
            parts.push(html! { <pre style="font-family: monospace; white-space: pre-wrap; margin: 0;">{ remaining }</pre> });
            break;
        }
    }

    // Add any remaining text
    if !remaining.is_empty() {
        parts.push(html! { <span>{ remaining }</span> });
    }

    html! { <div>{ for parts }</div> }
}
```

**Step 2: Update render_message to use syntax highlighting**

Find the content rendering in render_message (around line 156-158) and replace with:

```rust
            <div style="color: var(--text-color);">
                { highlight_code(&event.message.content) }
            </div>
```

**Step 3: Build and test**

Run: `cd /Users/joe/dev/message-extractor/frontend && mise exec -- trunk build`
Expected: SUCCESS

Manual test:
- Messages with ```code blocks``` show in dark boxes
- Language name displays above code block
- Plain text messages render normally
- Code blocks have different background color
- Works in both light and dark mode

**Step 4: Commit**

```bash
cd /Users/joe/dev/message-extractor
git add frontend/src/app.rs
git commit -m "feat(ui): add basic syntax highlighting for code blocks

Add highlight_code helper to detect and style code blocks.
Update render_message to use syntax highlighting.
Code blocks show in dark boxes with language labels.

Co-Authored-By: Claude Sonnet 4.5 <noreply@anthropic.com>"
```

---

## Task 12: Add Search Match Highlighting

**Files:**
- Modify: `frontend/src/app.rs` (add search highlighting)

**Step 1: Add search match highlighting helper**

Add after highlight_code function:

```rust

/// Highlight search matches in text
fn highlight_search(text: &str, query: &str) -> Html {
    if query.is_empty() {
        return html! { { text } };
    }

    let lower_text = text.to_lowercase();
    let lower_query = query.to_lowercase();
    let mut parts = Vec::new();
    let mut last_end = 0;

    while let Some(pos) = lower_text[last_end..].find(&lower_query) {
        let start = last_end + pos;
        let end = start + query.len();

        // Add text before match
        if start > last_end {
            parts.push(html! { <span>{ &text[last_end..start] }</span> });
        }

        // Add highlighted match
        parts.push(html! {
            <mark style="background: #fef08a; padding: 2px; border-radius: 2px;">
                { &text[start..end] }
            </mark>
        });

        last_end = end;
    }

    // Add remaining text
    if last_end < text.len() {
        parts.push(html! { <span>{ &text[last_end..] }</span> });
    }

    html! { <span>{ for parts }</span> }
}
```

**Step 2: Update highlight_code to support search highlighting**

Replace the highlight_code function with a version that accepts search query:

```rust

/// Apply basic syntax highlighting to code blocks with optional search highlighting
fn highlight_code(content: &str, search_query: &str) -> Html {
    if !content.contains("```") {
        return html! {
            <pre style="font-family: monospace; white-space: pre-wrap; margin: 0;">
                { highlight_search(content, search_query) }
            </pre>
        };
    }

    let mut parts = Vec::new();
    let mut remaining = content;

    while let Some(start) = remaining.find("```") {
        // Add text before code block
        if start > 0 {
            parts.push(html! { <span>{ highlight_search(&remaining[..start], search_query) }</span> });
        }

        remaining = &remaining[start + 3..];

        // Find end of code block
        if let Some(end) = remaining.find("```") {
            let code_block = &remaining[..end];

            // Extract language (first line)
            let (lang, code) = if let Some(newline) = code_block.find('\n') {
                (&code_block[..newline], &code_block[newline + 1..])
            } else {
                ("", code_block)
            };

            parts.push(html! {
                <div style="background: #1f2937; border-radius: 6px; padding: 12px; margin: 8px 0;">
                    {if !lang.is_empty() {
                        html! { <div style="color: #9ca3af; font-size: 12px; margin-bottom: 8px;">{ lang }</div> }
                    } else {
                        html! {}
                    }}
                    <pre style="font-family: monospace; white-space: pre-wrap; margin: 0; color: #f9fafb;">
                        { highlight_search(code, search_query) }
                    </pre>
                </div>
            });

            remaining = &remaining[end + 3..];
        } else {
            // Unclosed code block, treat rest as code
            parts.push(html! {
                <pre style="font-family: monospace; white-space: pre-wrap; margin: 0;">
                    { highlight_search(remaining, search_query) }
                </pre>
            });
            break;
        }
    }

    // Add any remaining text
    if !remaining.is_empty() {
        parts.push(html! { <span>{ highlight_search(remaining, search_query) }</span> });
    }

    html! { <div>{ for parts }</div> }
}
```

**Step 3: Update render_message to pass search query**

Update render_message function signature and usage:

```rust
fn render_message(event: &MessageEvent, search_query: &str) -> Html {
    html! {
        <div style="background: var(--card-color); border-radius: 8px; padding: 16px; border: 1px solid var(--border-color);">
            <div style="display: flex; gap: 8px; margin-bottom: 8px; align-items: center;">
                <span style="background: #3b82f6; color: white; padding: 4px 8px; border-radius: 4px; font-size: 12px; font-weight: 500;">
                    { &event.provider }
                </span>
                <span style="color: var(--muted-text); font-size: 14px;">
                    { &event.message.role }
                </span>
                {
                    if let Some(ts) = &event.message.timestamp {
                        html! {
                            <span style="color: var(--muted-text); font-size: 12px;">
                                { format!("• {}", format_relative_time(ts)) }
                            </span>
                        }
                    } else {
                        html! {}
                    }
                }
            </div>
            <div style="color: var(--text-color);">
                { highlight_code(&event.message.content, search_query) }
            </div>
        </div>
    }
}
```

**Step 4: Update message list rendering to pass search query**

Find the message list rendering and update the map call:

```rust
                                    { for messages.iter()
                                        .filter(|m| {
                                            // Provider filter
                                            if let Some(provider) = selected_provider.as_ref() {
                                                if &m.provider != provider {
                                                    return false;
                                                }
                                            }
                                            // Conversational filter
                                            if *show_filtered && !is_conversational(m) {
                                                return false;
                                            }
                                            // Search filter
                                            if !search_query.is_empty() {
                                                if !m.message.content.to_lowercase()
                                                    .contains(&search_query.to_lowercase()) {
                                                    return false;
                                                }
                                            }
                                            true
                                        })
                                        .map(|m| render_message(m, &search_query)) }
```

**Step 5: Build and test**

Run: `cd /Users/joe/dev/message-extractor/frontend && mise exec -- trunk build`
Expected: SUCCESS

Manual test:
- Type in search box
- Matching text highlighted with yellow background
- Highlights appear in both plain text and code blocks
- Case-insensitive matching
- Multiple matches in same message all highlighted
- Clear search - highlights disappear

**Step 6: Commit**

```bash
cd /Users/joe/dev/message-extractor
git add frontend/src/app.rs
git commit -m "feat(ui): add search match highlighting

Add highlight_search helper for yellow highlighting.
Update highlight_code to apply search highlighting.
Update render_message to accept and use search query.
Search matches highlighted in real-time.

Co-Authored-By: Claude Sonnet 4.5 <noreply@anthropic.com>"
```

---

## Success Criteria

Implementation successful when:
- ✅ Controls panel toggles open/closed
- ✅ Filter mode switches between conversational/all
- ✅ Provider filter shows only selected provider
- ✅ Search filters messages in real-time with highlighting
- ✅ Dark mode toggles and persists in localStorage
- ✅ Code blocks have syntax highlighting (dark boxes)
- ✅ Export downloads filtered messages as JSON
- ✅ All filters work together correctly
- ✅ UI remains responsive in both light and dark modes

## Testing Checklist

**Functional Tests:**
1. Control panel collapse/expand
2. Filter mode toggle (conversational vs all)
3. Provider filter (all vs specific)
4. Search input with real-time filtering
5. Search clear button
6. Dark mode toggle with persistence
7. Code block highlighting
8. Search match highlighting
9. Export to JSON
10. Combined filters working together

**Edge Cases:**
1. Empty message list
2. All messages filtered out (shows "Waiting for messages...")
3. No search results (shows "Waiting for messages...")
4. Unclosed code blocks
5. Messages with no provider
6. Messages with no timestamp
7. Very long search queries
8. Rapid filter changes

**Browser Compatibility:**
1. localStorage works
2. Blob download works
3. CSS variables work
4. All interactive elements work

## Notes

**Why no automated tests?**
- Frontend testing not set up in this project
- Manual testing sufficient for UI work
- Focus on rapid iteration and user feedback

**Why no external dependencies?**
- Simple syntax highlighting sufficient for MVP
- web-sys provides all needed browser APIs
- Keeps bundle size small

**Future Enhancements (out of scope):**
1. Advanced syntax highlighting with proper lexing
2. Regex search support
3. Filter presets/bookmarks
4. Real-time relative timestamps (update every 60s)
5. Export to CSV/Markdown formats
6. Keyboard shortcuts
7. Filter history (undo/redo)
8. Message statistics dashboard
