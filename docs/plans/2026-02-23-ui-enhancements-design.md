# UI Enhancements Design

**Date:** 2026-02-23
**Status:** Approved

## Overview

Add comprehensive filtering features and UI enhancements to the Yew frontend, including filter controls, dark mode, better timestamps, syntax highlighting, and message export.

## Requirements

**Functional:**
- Toggle to show all messages vs conversational only
- Filter messages by provider (Claude, Cursor, etc.)
- Search messages by content
- Dark mode with persistence
- Relative timestamps ("2 mins ago")
- Syntax highlighting for code blocks
- Export messages to JSON

**Non-Functional:**
- Keep single-component architecture
- No new dependencies
- Inline styling (consistent with current approach)
- Collapsible controls (clean UI when not needed)

## Architecture

### Approach: Integrated Control Panel

**Design Decision:** Single collapsible control panel containing all filters and settings

**Rationale:**
- All controls in one discoverable location
- Collapsible keeps UI clean when not needed
- Straightforward state management
- Familiar pattern for users
- Easy to extend with new features

### Component Structure

**File:** `frontend/src/app.rs` (single component, no new files)

**New State Variables:**
```rust
let show_controls = use_state(|| false);           // Panel expanded/collapsed
let show_filtered = use_state(|| true);            // Show conversational only
let selected_provider = use_state(|| None::<String>); // Provider filter
let search_query = use_state(|| String::new());    // Search text
let dark_mode = use_state(|| load_dark_mode());    // Theme preference
```

**State Persistence:**
- Dark mode: Saved to localStorage
- Filters: Session-only (reset on refresh)

### Data Flow

```
SSE Messages → Message State → Filter Chain → Render
                                     ↓
                            [Provider Filter]
                                     ↓
                         [Conversational Filter]
                                     ↓
                            [Search Filter]
                                     ↓
                              Visible Messages
```

**Filter Chain:**
1. **Provider Filter:** If provider selected, show only that provider
2. **Conversational Filter:** If `show_filtered` is true, apply `is_conversational`
3. **Search Filter:** If query exists, filter by content match

## UI Components

### Layout Structure

```
┌─────────────────────────────────────────────┐
│ Message Watcher              [⚙️ Controls ▼]│
├─────────────────────────────────────────────┤
│ ┌─ Filters & Settings ─────────────────┐   │  (Collapsible)
│ │ Filter: [Conversational ▼]           │   │
│ │ Provider: [All ▼]                     │   │
│ │ Search: [____________] [Clear]        │   │
│ │ Theme: [🌙 Dark Mode] [📊 Export]    │   │
│ └───────────────────────────────────────┘   │
├─────────────────────────────────────────────┤
│ 🟢 Connected                                │
├─────────────────────────────────────────────┤
│ Messages (with relative timestamps)...       │
└─────────────────────────────────────────────┘
```

### 1. Controls Toggle Button

**Location:** Header, right side
**Visual:** `⚙️ Controls ▼` or `⚙️ Controls ▲`
**Behavior:** Toggles `show_controls` state
**Implementation:**
```rust
<button onclick={toggle_controls} style="...">
    {"⚙️ Controls "} {if *show_controls { "▲" } else { "▼" }}
</button>
```

### 2. Filter Mode Dropdown

**Options:**
- "Conversational" (default) - Only user/assistant plain text
- "Show All" - No filtering, show everything

**Implementation:**
```rust
<select onchange={on_filter_change}>
    <option value="conversational" selected={*show_filtered}>
        {"Conversational"}
    </option>
    <option value="all" selected={!*show_filtered}>
        {"Show All"}
    </option>
</select>
```

### 3. Provider Filter Dropdown

**Options:**
- "All" (default)
- Dynamic list from unique providers in messages

**Implementation:**
```rust
let providers = messages.iter()
    .map(|m| m.provider.clone())
    .collect::<HashSet<_>>()
    .into_iter()
    .sorted();

<select onchange={on_provider_change}>
    <option value="">{"All"}</option>
    { for providers.map(render_provider_option) }
</select>
```

### 4. Search Box

**Features:**
- Text input with placeholder: "Search messages..."
- Clear button (appears when text entered)
- Case-insensitive substring match
- Real-time filtering

**Implementation:**
```rust
<input
    type="text"
    placeholder="Search messages..."
    value={(*search_query).clone()}
    oninput={on_search_input}
/>
{if !search_query.is_empty() {
    html! { <button onclick={clear_search}>{"Clear"}</button> }
} else {
    html! {}
}}
```

### 5. Dark Mode Toggle

**Visual:** Checkbox or button with moon icon 🌙
**Behavior:**
- Toggles dark mode state
- Saves to localStorage
- Updates CSS variables

**Implementation:**
```rust
<label>
    <input
        type="checkbox"
        checked={*dark_mode}
        onchange={toggle_dark_mode}
    />
    {"🌙 Dark Mode"}
</label>
```

### 6. Export Button

**Visual:** Button with 📊 icon
**Behavior:** Downloads visible messages as JSON
**Filename:** `messages-{timestamp}.json`

**Implementation:**
```rust
<button onclick={export_messages}>
    {"📊 Export"}
</button>

// In handler:
fn export_messages(filtered: &[MessageEvent]) {
    let json = serde_json::to_string_pretty(filtered).unwrap();
    // Create blob and trigger download
}
```

## Feature Implementation

### Relative Timestamps

**Current:** Shows ISO timestamp: "2026-02-23T20:25:40.698Z"
**New:** Shows relative time: "2 mins ago", "5 hours ago", "3 days ago"

**Implementation:**
```rust
fn format_relative_time(timestamp: &str) -> String {
    // Parse ISO timestamp
    // Calculate difference from now
    // Return formatted string
    match seconds_ago {
        0..60 => "just now",
        60..3600 => format!("{} mins ago", mins),
        3600..86400 => format!("{} hours ago", hours),
        _ => format!("{} days ago", days),
    }
}
```

**Update Mechanism:**
- Use `use_effect` with interval to update every 60 seconds
- Re-render timestamps dynamically

**Fallback:**
- If timestamp parsing fails, show original string
- If timestamp is very old (>30 days), show date instead

### Syntax Highlighting

**Detection:**
- Look for triple backticks in message content: ` ```language`
- Extract language and code block

**Highlighting:**
- Simple token-based coloring (no external library)
- Keywords: blue (#3b82f6)
- Strings: green (#22c55e)
- Comments: gray (#6b7280)
- Numbers: orange (#f97316)

**Implementation:**
```rust
fn render_content(content: &str) -> Html {
    if content.contains("```") {
        // Extract code blocks
        // Apply syntax highlighting
        // Return HTML with colored spans
    } else {
        // Regular text
        html! { <pre>{content}</pre> }
    }
}
```

**Supported Languages (Phase 1):**
- Rust
- JavaScript/TypeScript
- Python
- JSON

### Search Highlighting

**Feature:** Highlight search matches with yellow background

**Implementation:**
```rust
fn highlight_matches(text: &str, query: &str) -> Html {
    if query.is_empty() {
        return html! { {text} };
    }

    // Split by matches (case-insensitive)
    // Wrap matches in <mark> tag
    // Return HTML with highlights
}
```

**Style:** `<mark style="background: #fef08a; padding: 2px;">match</mark>`

### Dark Mode

**Color Scheme:**

| Element | Light | Dark |
|---------|-------|------|
| Background | #f9fafb | #1f2937 |
| Card | #ffffff | #374151 |
| Text | #111827 | #f9fafb |
| Border | #e5e7eb | #4b5563 |
| Muted Text | #6b7280 | #9ca3af |

**Implementation:**
- CSS variables in `:root` and `[data-theme="dark"]`
- Set `data-theme` attribute on `<body>` or root `<div>`
- Inline styles reference CSS variables

**Persistence:**
```rust
fn load_dark_mode() -> bool {
    // Read from localStorage
    web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
        .and_then(|s| s.get_item("dark_mode").ok().flatten())
        .map(|v| v == "true")
        .unwrap_or(false)
}

fn save_dark_mode(enabled: bool) {
    // Write to localStorage
    if let Some(storage) = web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten()) {
        let _ = storage.set_item("dark_mode", if enabled { "true" } else { "false" });
    }
}
```

### Export Functionality

**Format:** JSON array of MessageEvent objects
**Scope:** Only exports visible/filtered messages (not all messages)
**Filename:** `messages-{YYYY-MM-DD-HH-MM-SS}.json`

**Implementation:**
```rust
fn export_messages(messages: &[MessageEvent]) {
    use web_sys::{Blob, BlobPropertyBag, Url};

    // Serialize to JSON
    let json = serde_json::to_string_pretty(messages).unwrap();

    // Create blob
    let blob = Blob::new_with_str_sequence(&js_sys::Array::of1(&json.into())).unwrap();

    // Create download link
    let url = Url::create_object_url_with_blob(&blob).unwrap();

    // Create <a> element and trigger download
    let document = web_sys::window().unwrap().document().unwrap();
    let a = document.create_element("a").unwrap();
    a.set_attribute("href", &url).unwrap();
    a.set_attribute("download", &format!("messages-{}.json", timestamp)).unwrap();
    a.dyn_into::<web_sys::HtmlElement>().unwrap().click();

    // Cleanup
    Url::revoke_object_url(&url).unwrap();
}
```

## Filter Implementation

### Combined Filter Function

```rust
fn apply_filters(
    messages: &[MessageEvent],
    show_filtered: bool,
    selected_provider: &Option<String>,
    search_query: &str,
) -> Vec<MessageEvent> {
    messages.iter()
        .filter(|msg| {
            // Provider filter
            if let Some(provider) = selected_provider {
                if &msg.provider != provider {
                    return false;
                }
            }

            // Conversational filter
            if show_filtered && !is_conversational(msg) {
                return false;
            }

            // Search filter
            if !search_query.is_empty() {
                if !msg.message.content.to_lowercase()
                    .contains(&search_query.to_lowercase()) {
                    return false;
                }
            }

            true
        })
        .cloned()
        .collect()
}
```

### Filter Performance

**Current Message Count:** Typically < 100 messages
**Filter Complexity:** O(n) with 3 simple checks per message
**Re-render Trigger:** Only when filters or messages change

**No optimization needed initially** - can add memoization later if performance becomes an issue.

## Styling Approach

### Inline Styles (Consistent with Current)

**Rationale:**
- No build-time CSS processing needed
- Consistent with existing implementation
- Easy to maintain in single file
- Dark mode via CSS variables

**CSS Variables:**
```rust
let root_style = if *dark_mode {
    "--bg-color: #1f2937; --card-color: #374151; --text-color: #f9fafb; ..."
} else {
    "--bg-color: #f9fafb; --card-color: #ffffff; --text-color: #111827; ..."
};
```

**Usage in Components:**
```rust
style="background: var(--bg-color); color: var(--text-color);"
```

## Dependencies

**No new dependencies required:**
- Using existing `web-sys` for localStorage, blob, download
- Using existing `serde_json` for export
- Using existing `yew` for all UI

**Optional future enhancement:**
- `chrono` for better timestamp parsing (if needed)
- `syntect` for advanced syntax highlighting (if simple approach insufficient)

## Implementation Complexity

**Estimated Lines of Code:**
- Control panel UI: ~60 lines
- Filter logic: ~40 lines
- Dark mode: ~30 lines
- Timestamps: ~25 lines
- Syntax highlighting: ~50 lines (simple version)
- Export: ~30 lines
- Helpers/utilities: ~15 lines

**Total:** ~250 lines added to app.rs

**Files Modified:**
- `frontend/src/app.rs` - All new features

**No new files needed**

## Testing Strategy

### Manual Testing

**Filter Tests:**
1. Toggle between "Conversational" and "Show All"
2. Select different providers
3. Search for various terms
4. Combine multiple filters
5. Clear filters

**UI Tests:**
1. Toggle controls panel (collapse/expand)
2. Toggle dark mode (verify colors, persistence)
3. Verify relative timestamps update
4. Check syntax highlighting on code blocks
5. Export messages, verify JSON format

**Edge Cases:**
1. Empty message list
2. All messages filtered out
3. Invalid timestamps
4. Very long search queries
5. Rapid filter changes

### Browser Testing

**Targets:**
- Chrome/Edge (primary)
- Firefox
- Safari

**Verify:**
- localStorage works
- Export/download works
- CSS variables work
- All interactive elements work

## Success Criteria

Implementation successful when:
- ✅ Controls panel toggles open/closed
- ✅ Filter mode switches between conversational/all
- ✅ Provider filter shows only selected provider
- ✅ Search filters messages in real-time
- ✅ Dark mode toggles and persists
- ✅ Timestamps show relative time
- ✅ Code blocks have syntax highlighting
- ✅ Export downloads JSON file
- ✅ All features work together
- ✅ UI remains responsive

## Future Enhancements (Out of Scope)

**Phase 2 Features:**
1. Advanced search (regex, multi-field)
2. Filter presets/saved filters
3. Message statistics dashboard
4. Real-time timestamp updates (every 60s)
5. Advanced syntax highlighting (more languages)
6. Export to other formats (CSV, Markdown)
7. Keyboard shortcuts for all actions
8. Filter history (undo/redo)
9. Bulk message actions
10. Custom themes beyond light/dark

## Summary

This design adds comprehensive filtering and UI enhancements to the Yew frontend using an integrated control panel approach. All features are implemented in the existing single-component architecture without new dependencies, using inline styling with CSS variables for dark mode. The design prioritizes discoverability (collapsible controls panel), functionality (multiple filter types), and user experience (relative timestamps, syntax highlighting, export).
