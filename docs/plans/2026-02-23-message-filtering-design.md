# Message Filtering Design

**Date:** 2026-02-23
**Status:** Approved

## Overview

Add client-side filtering to the Yew frontend to display only conversational messages (user/assistant exchanges with plain text), hiding structured XML content and system messages.

## Requirements

**Functional:**
- Filter messages to show only user and assistant roles
- Hide messages containing XML tags (structured content)
- No UI changes to message display
- No backend changes needed

**Non-Functional:**
- Simple implementation (< 10 lines of code)
- Easy to modify or disable filter
- No performance impact (filter is O(n) per render)

## Architecture

### Approach: Client-Side Filtering

**Design Decision:** Filter messages in the frontend render pipeline

**Rationale:**
- Backend continues broadcasting all messages unchanged
- Frontend applies filter before rendering
- Simple to implement and modify
- Allows future enhancement (toggle filter on/off)

**Data Flow:**
```
SSE Stream → Frontend State (all messages) → Filter → Render (conversational only)
```

**No Backend Changes:**
- message-watcher continues to broadcast all messages
- SSE endpoint unchanged
- Filtering is purely frontend concern

## Filter Implementation

### Filter Function

```rust
fn is_conversational(event: &MessageEvent) -> bool {
    // Check role is user or assistant (exclude system)
    let role = event.message.role.to_lowercase();
    if role != "user" && role != "assistant" {
        return false;
    }

    // Check content doesn't contain XML tags
    !event.message.content.contains('<')
}
```

### Filter Logic

**Role Check:**
- Accept: "user", "assistant" (case-insensitive)
- Reject: "system" or any other role

**Content Check:**
- Reject if content contains `<` character
- This catches all XML-like structures:
  - `<observed_from_primary_session>`
  - `<observation>`
  - Any other structured tags

**Trade-offs:**
- Simple `contains('<')` is fast and catches all XML
- May have false positives (messages discussing HTML/XML)
- Could refine to check for `</` closing tags if needed
- YAGNI: Start simple, enhance if problems arise

### Integration

**Current Code (app.rs line 123):**
```rust
{ for messages.iter().map(render_message) }
```

**New Code:**
```rust
{ for messages.iter().filter(is_conversational).map(render_message) }
```

**Location:**
- Add `is_conversational` function after `render_message` function
- Update message rendering in the HTML template
- No other changes needed

## UI Changes

### Message Display

**No visual changes:**
- Message cards remain the same
- Provider badge still shows (e.g., "Claude")
- Role and timestamp display unchanged
- Content shown in monospace font

**What Changes:**
- Fewer messages displayed (only conversational ones)
- Cleaner message stream (no XML noise)
- "Waiting for messages..." shown if all messages filtered

### Optional Future Enhancements

**Out of scope for MVP:**
1. Toggle button to show/hide filtered messages
2. Count badge showing "X messages filtered"
3. Filter configuration (customize which roles to show)
4. Search/filter by content

**If implemented later:**
```rust
let show_all = use_state(|| false);

// In render:
{ for messages.iter()
    .filter(|m| *show_all || is_conversational(m))
    .map(render_message) }
```

## Testing

### Manual Test Cases

1. **User/Assistant Messages:**
   - Create conversation messages in watched directory
   - Verify they display in frontend
   - Verify provider badge, role, timestamp shown

2. **System Messages:**
   - Create system message in watched directory
   - Verify it does NOT display in frontend
   - Verify message count doesn't include it

3. **Structured Content:**
   - Create message with `<observation>` tags
   - Verify it does NOT display in frontend
   - Create message with `<observed_from_primary_session>`
   - Verify it does NOT display

4. **Edge Cases:**
   - Empty message stream → "Waiting for messages..." shown
   - All messages filtered → "Waiting for messages..." shown
   - Mixed messages → Only conversational ones shown

5. **False Positives (acceptable):**
   - Message content: "How do I use <div> tags?"
   - Expected: Filtered out (contains `<`)
   - Acceptable for MVP, can refine later

## Performance Considerations

**Filter Performance:**
- O(n) per render where n = number of messages
- Two checks per message: role comparison + string contains
- Negligible impact for typical message counts (< 1000)

**Memory:**
- All messages still stored in state (not filtered)
- Filter only affects rendering
- Can add message limit later if needed

**Future Optimization (if needed):**
- Filter messages in onmessage handler before adding to state
- Reduce memory usage by not storing filtered messages
- Trade-off: Can't toggle filter without re-fetching

## Implementation

**Files to Modify:**
- `frontend/src/app.rs` - Add filter function and update render

**No Changes Needed:**
- Backend (message-watcher)
- Types (frontend/src/types.rs)
- README or documentation

**Estimated Lines of Code:**
- Filter function: ~8 lines
- Render update: 1 line change
- Total: ~9 lines of code

## Success Criteria

MVP is successful when:
- ✅ Only user/assistant messages display
- ✅ System messages are hidden
- ✅ Messages with XML tags are hidden
- ✅ Message cards look the same
- ✅ "Waiting for messages..." shows when all filtered
- ✅ No backend changes required
- ✅ No compilation errors or warnings

## Future Enhancements

**Phase 2 (if needed):**
1. Toggle to show/hide filtered messages
2. Filter by provider (show only Claude messages)
3. Filter by time range
4. Search messages by content
5. Export filtered messages

**Phase 3 (advanced):**
1. Parse and display structured content beautifully
2. Syntax highlighting for code blocks
3. Collapsible tool use sections
4. Timeline view of observations

## Summary

This design adds a simple, client-side filter to show only conversational messages. It requires minimal code changes (9 lines), no backend modifications, and can be easily enhanced or disabled later. The filter uses role checking and XML tag detection to identify non-conversational content.

The implementation is fast to build, easy to test, and provides immediate value by cleaning up the message stream.
