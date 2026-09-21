//! Benchmarks buffered and streaming JSON-array message parsing.

#![allow(clippy::unwrap_used)]

use criterion::{Criterion, black_box, criterion_group, criterion_main};
use message_extractor::{
    MessageRole, SimpleMessage, parse_json_array_file, parse_json_array_streaming_file,
};
use serde_json::Value;
use std::io::Write;
use tempfile::NamedTempFile;

fn parse_message(value: &Value) -> Option<SimpleMessage> {
    let role_str = value.get("role")?.as_str()?;
    let role = match role_str {
        "user" => MessageRole::User,
        "assistant" => MessageRole::Assistant,
        _ => return None,
    };
    let content = value.get("content")?.as_str()?.to_string();

    Some(SimpleMessage {
        role,
        content,
        timestamp: None,
    })
}

fn build_messages_json(count: usize) -> String {
    let mut buffer = String::from("{\"messages\":[");
    for idx in 0..count {
        if idx > 0 {
            buffer.push(',');
        }
        buffer.push_str("{\"role\":\"user\",\"content\":\"msg ");
        buffer.push_str(&idx.to_string());
        buffer.push_str("\"}");
    }
    buffer.push_str("]}");
    buffer
}

fn bench_parse_json_arrays(c: &mut Criterion) {
    let payload = build_messages_json(2000);
    let mut temp_file = NamedTempFile::new().unwrap();
    temp_file.write_all(payload.as_bytes()).unwrap();
    let path = temp_file.path().to_path_buf();

    let payload_large = build_messages_json(20000);
    let mut temp_file_large = NamedTempFile::new().unwrap();
    temp_file_large.write_all(payload_large.as_bytes()).unwrap();
    let path_large = temp_file_large.path().to_path_buf();
    let runtime = tokio::runtime::Runtime::new().unwrap();

    c.bench_function("parse_json_array_file", |b| {
        b.iter(|| {
            let messages = runtime
                .block_on(parse_json_array_file(&path, "messages", parse_message))
                .unwrap();
            black_box(messages.len());
        });
    });

    c.bench_function("parse_json_array_streaming_file", |b| {
        b.iter(|| {
            let messages = runtime
                .block_on(parse_json_array_streaming_file(
                    &path,
                    "messages",
                    parse_message,
                ))
                .unwrap();
            black_box(messages.len());
        });
    });

    c.bench_function("parse_json_array_file_large", |b| {
        b.iter(|| {
            let messages = runtime
                .block_on(parse_json_array_file(
                    &path_large,
                    "messages",
                    parse_message,
                ))
                .unwrap();
            black_box(messages.len());
        });
    });

    c.bench_function("parse_json_array_streaming_file_large", |b| {
        b.iter(|| {
            let messages = runtime
                .block_on(parse_json_array_streaming_file(
                    &path_large,
                    "messages",
                    parse_message,
                ))
                .unwrap();
            black_box(messages.len());
        });
    });
}

criterion_group!(benches, bench_parse_json_arrays);
criterion_main!(benches);
