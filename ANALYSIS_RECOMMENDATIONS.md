# Codebase Analysis Recommendations

## Critical (immediate)

1. **Cargo.toml edition** — Root crate has `edition = "2024"`. Change to `edition = "2021"` for stable Rust.
2. **CORS** — In `message-watcher/src/server.rs`, replace `allow_origin(Any)` with a specific origin list (or env-driven) if the server is or will be exposed beyond localhost.
3. **Auth for `/events`** — Add authentication for the SSE endpoint, or clearly document that the server is “localhost / trusted network only” and keep binding to 127.0.0.1.

## High priority

4. **Incremental read in hot path** — Use `read_jsonl_from_offset` in `handle_file_event` (in `watcher_state.rs`); persist `FileOffset` per file and only parse new lines instead of full-file re-parse on every change.
5. **Remove or deprecate duplicate watcher** — Delete or deprecate `watcher.rs` (LegacyWatcherState); keep a single implementation in `watcher_state.rs`. Extract `find_session_files` to a shared helper and use it in one place.
6. **Document or allow `expect`/unwrap in lib** — In `watcher_state.rs`: add a short comment (or `#[allow(expect_used)]`) for the registry `expect` at line 174, and document why the `Arc::try_unwrap(...).unwrap_or_else(|arc| (*arc).clone())` clone fallback is acceptable at line 321.

## Medium priority

7. **Cap or bound MessageHistory** — `MessageHistory` is unbounded and cloned on every SSE connect. Add a cap (e.g. last N messages) or a ring buffer, and avoid holding a write lock during clone; consider a read-only snapshot for SSE handoff.
8. **Test gaps** — Add integration tests for Cursor (and optionally other) providers; add at least one server/SSE test (e.g. GET `/health`, GET `/events` with history replay); add one “file write → watcher → broadcast” test. Consider `#![allow(unwrap_used)]` in test modules to satisfy `deny(unwrap_used)`.
9. **Logging** — Add one `info!` (or `debug!`) in `events_handler` on connect (e.g. `historical_count`). Optionally add request-level logging (method, path, status) for HTTP.

## Low priority

10. **Rate limiting** — Consider per-IP or per-connection rate limiting for `/events` if the server is exposed.
11. **Test unwraps** — In message-watcher lib tests (`incremental_reader`, `types`, `event_broadcaster`), prefer `expect("...")` or `#![allow(unwrap_used)]` in test modules instead of raw `unwrap` under `deny(unwrap_used)`.

## Quick wins

- Fix edition in root `Cargo.toml`.
- Restrict CORS to a specific origin (or env).
- Add `#![allow(unwrap_used)]` in test modules where appropriate.
- Add one-line connect log in `events_handler`.
- Short comments for `expect`/`unwrap_or_else` in `watcher_state.rs`.

## Long-term

- Use incremental read in the file-event hot path.
- Bounded message history and cheaper SSE handoff (no full clone).
- Full provider test coverage and optional auth/TLS + rate limiting for production.
