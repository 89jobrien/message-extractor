//! Provides session-format extractors for each supported coding assistant.

pub mod claude;
pub mod codex;
pub mod copilot;
pub mod cursor;
pub mod droid;
pub mod gemini;
pub mod opencode;

pub use claude::ClaudeExtractor;
pub use codex::CodexExtractor;
pub use copilot::CopilotExtractor;
pub use cursor::CursorExtractor;
pub use droid::DroidExtractor;
pub use gemini::GeminiExtractor;
pub use opencode::OpenCodeExtractor;
