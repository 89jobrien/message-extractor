//! Demonstrates extracting Claude messages from a specified session file.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use message_extractor::{ExtractorRegistry, Provider};
use std::path::Path;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let registry = ExtractorRegistry::new();

    // Example: Extract from a Claude session
    // Replace with an actual session file path
    let session_path = std::env::args().nth(1).unwrap_or_else(|| {
        eprintln!("Usage: cargo run --example extract <session-file-path>");
        eprintln!("\nExample:");
        eprintln!("  cargo run --example extract ~/.claude/projects/session-123.jsonl");
        std::process::exit(1);
    });

    let extractor = registry
        .get(Provider::Claude)
        .expect("Claude extractor should be registered");

    println!("Extracting messages from: {session_path}");
    println!("Using provider: {:?}\n", extractor.provider());

    let messages = extractor.extract_messages(Path::new(&session_path)).await?;

    println!("Found {} messages:\n", messages.len());

    for (idx, msg) in messages.iter().enumerate() {
        println!("Message {}: {:?}", idx + 1, msg.role);
        println!("Content: {}", msg.content);
        if let Some(ts) = msg.timestamp {
            println!("Timestamp: {ts}");
        }
        println!();
    }

    Ok(())
}
