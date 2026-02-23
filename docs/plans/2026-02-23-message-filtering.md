# Message Filtering Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Add client-side filtering to show only conversational messages (user/assistant with plain text).

**Architecture:** Simple filter function in frontend that checks message role and content for XML tags, applied in the render pipeline before displaying messages.

**Tech Stack:** Yew 0.21, Rust, no new dependencies

---

## Task 1: Add Message Filter Function

**Files:**
- Modify: `frontend/src/app.rs:162` (after render_message function)

**Step 1: Add the is_conversational filter function**

Add this function after the `render_message` function (around line 162):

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

**Step 2: Update message rendering to use the filter**

Find the message rendering code (around line 123):

Change:
```rust
{ for messages.iter().map(render_message) }
```

To:
```rust
{ for messages.iter().filter(is_conversational).map(render_message) }
```

**Step 3: Verify it compiles**

```bash
cd /Users/joe/dev/message-extractor/frontend
mise exec -- trunk build
```

Expected: Build succeeds with no errors

**Step 4: Test with backend running**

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

Open browser to http://localhost:8080

**Expected behavior:**
- Only user/assistant messages display
- Messages with XML tags (`<observation>`, `<observed_from_primary_session>`) are hidden
- System messages are hidden
- Message cards look the same as before
- If all messages are filtered, shows "Waiting for messages..."

**Step 5: Manual test cases**

1. Create a test conversational message (should appear):
   - User or assistant role
   - Plain text content without `<` characters

2. Verify system messages don't appear:
   - Any message with role "system"

3. Verify XML content doesn't appear:
   - Messages containing `<observed_from_primary_session>`
   - Messages containing `<observation>`
   - Any message with `<` in content

**Step 6: Commit the changes**

```bash
cd /Users/joe/dev/message-extractor
git add frontend/src/app.rs
git commit -m "feat: add conversational message filtering

Filter messages to show only user/assistant with plain text content.
Hide system messages and structured XML content.

Co-Authored-By: Claude Sonnet 4.5 <noreply@anthropic.com>"
```

---

## Success Criteria

Implementation is successful when:
- ✅ Only user/assistant messages display in frontend
- ✅ System messages are filtered out
- ✅ Messages with XML tags (`<`) are filtered out
- ✅ Message display looks identical to before
- ✅ "Waiting for messages..." shown when all messages filtered
- ✅ No compilation errors or warnings
- ✅ Changes committed to git

## Testing Checklist

**Functional Tests:**
1. User message with plain text → Displays
2. Assistant message with plain text → Displays
3. System message → Hidden
4. Message with `<observation>` tags → Hidden
5. Message with `<observed_from_primary_session>` → Hidden
6. Empty message stream → Shows "Waiting for messages..."
7. All messages filtered → Shows "Waiting for messages..."

**Edge Cases:**
1. Message discussing HTML: "How do I use `<div>` tags?" → Hidden (acceptable false positive)
2. Mixed case roles: "User", "ASSISTANT" → Display (case-insensitive check)
3. Empty content → Displays (no `<` character)

## Implementation Notes

**Why no tests?**
- Simple UI filtering logic (9 lines of code)
- Manual testing is sufficient for MVP
- Frontend testing framework not set up
- Can add tests later if complexity grows

**Why no new dependencies?**
- Uses standard Rust string methods
- No XML parsing needed (just detection)
- Keeps bundle size small

**Future Enhancements (out of scope):**
- Toggle to show/hide filtered messages
- Filter by provider
- Search/filter by content
- Parse and display XML beautifully
