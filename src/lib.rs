//! Message extractor library for AI coding assistant session files
//!
//! This library provides a trait-based abstraction for extracting user messages
//! and AI responses from various provider session formats.
//!
//! # Example
//!
//! ```no_run
//! use message_extractor::{ExtractorRegistry, Provider};
//! use std::path::Path;
//!
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! let registry = ExtractorRegistry::new();
//!
//! let extractor = registry.get(Provider::Claude)
//!     .expect("Claude extractor should be registered");
//!
//! let messages = extractor
//!     .extract_messages(Path::new("session.jsonl"))
//!     .await?;
//!
//! for msg in messages {
//!     println!("{:?}: {}", msg.role, msg.content);
//! }
//! # Ok(())
//! # }
//! ```

mod error;
mod extractor;
pub mod parsing_helpers;
pub mod providers;
mod registry;
mod types;

pub use error::{ExtractorError, Result};
pub use extractor::{MessageExtractor, filter_conversation};
pub use parsing_helpers::{
    parse_json_array_auto_file, parse_json_array_file, parse_json_array_streaming_file,
    parse_jsonl_file,
};
pub use registry::{ExtractorRegistry, RegistryBuilder};
pub use types::{MessageRole, Provider, SimpleMessage};
