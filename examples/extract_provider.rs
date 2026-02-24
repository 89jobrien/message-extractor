use message_extractor::{ExtractorRegistry, Provider};
use std::path::Path;
use std::path::PathBuf;
use std::time::SystemTime;

const DEFAULT_MAX_SIZE_BYTES: u64 = 50 * 1024 * 1024;

fn parse_provider(name: &str) -> Option<Provider> {
    match name.to_ascii_lowercase().as_str() {
        "claude" => Some(Provider::Claude),
        "codex" => Some(Provider::Codex),
        "copilot" => Some(Provider::Copilot),
        "gemini" => Some(Provider::Gemini),
        "opencode" => Some(Provider::OpenCode),
        "droid" => Some(Provider::Droid),
        "cursor" => Some(Provider::Cursor),
        _ => None,
    }
}

fn default_provider_dir(provider: Provider) -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    let home_dir = PathBuf::from(home);
    match provider {
        Provider::Claude => home_dir.join(".claude/projects"),
        Provider::Cursor => home_dir.join(".cursor/sessions"),
        Provider::Copilot => home_dir.join(".copilot/history"),
        Provider::Codex => home_dir.join(".codex/sessions"),
        Provider::Gemini => home_dir.join(".gemini/conversations"),
        Provider::OpenCode => home_dir.join(".opencode/sessions"),
        Provider::Droid => home_dir.join(".droid/chats"),
    }
}

fn is_session_file(path: &Path) -> bool {
    match path.extension().and_then(|ext| ext.to_str()) {
        Some("json") | Some("jsonl") => true,
        _ => false,
    }
}

fn session_files(
    dir: &Path,
    max_size_bytes: Option<u64>,
) -> std::io::Result<Vec<(SystemTime, u64, PathBuf)>> {
    let mut files = Vec::new();
    let mut pending = vec![dir.to_path_buf()];

    while let Some(current_dir) = pending.pop() {
        let entries = match std::fs::read_dir(&current_dir) {
            Ok(entries) => entries,
            Err(_) => continue,
        };

        for entry in entries {
            let entry = match entry {
                Ok(entry) => entry,
                Err(_) => continue,
            };
            let path = entry.path();
            let file_type = match entry.file_type() {
                Ok(file_type) => file_type,
                Err(_) => continue,
            };

            if file_type.is_dir() {
                pending.push(path);
                continue;
            }

            if !file_type.is_file() || !is_session_file(&path) {
                continue;
            }

            let metadata = match entry.metadata() {
                Ok(metadata) => metadata,
                Err(_) => continue,
            };

            if let Some(max_size_bytes) = max_size_bytes {
                if metadata.len() > max_size_bytes {
                    continue;
                }
            }

            let modified = match metadata.modified() {
                Ok(time) => time,
                Err(_) => continue,
            };

            files.push((modified, metadata.len(), path));
        }
    }

    Ok(files)
}

fn latest_session_file(
    dir: &Path,
    max_size_bytes: Option<u64>,
) -> std::io::Result<Option<PathBuf>> {
    let mut files = session_files(dir, max_size_bytes)?;
    files.sort_by(|a, b| b.0.cmp(&a.0));
    Ok(files.first().map(|(_, _, path)| path.clone()))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args();
    let _ = args.next();
    let provider = args.next().unwrap_or_default();
    let mut path = None;
    let mut max_size_bytes = Some(DEFAULT_MAX_SIZE_BYTES);
    let mut list_recent: Option<usize> = None;
    let mut list_counts = false;

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--no-size-limit" => max_size_bytes = None,
            "--max-size-mb" => {
                let value = args.next().unwrap_or_default();
                let mb: u64 = value.parse().map_err(|_| {
                    std::io::Error::new(
                        std::io::ErrorKind::InvalidInput,
                        format!("Invalid max size: {value}"),
                    )
                })?;
                max_size_bytes = Some(mb * 1024 * 1024);
            }
            "--list-recent" => {
                let value = args.next().unwrap_or_default();
                let count: usize = value.parse().map_err(|_| {
                    std::io::Error::new(
                        std::io::ErrorKind::InvalidInput,
                        format!("Invalid list count: {value}"),
                    )
                })?;
                list_recent = Some(count);
            }
            "--list-recent-with-counts" => {
                let value = args.next().unwrap_or_default();
                let count: usize = value.parse().map_err(|_| {
                    std::io::Error::new(
                        std::io::ErrorKind::InvalidInput,
                        format!("Invalid list count: {value}"),
                    )
                })?;
                list_recent = Some(count);
                list_counts = true;
            }
            _ => {
                if path.is_some() {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::InvalidInput,
                        format!("Unexpected argument: {arg}"),
                    )
                    .into());
                }
                path = Some(arg);
            }
        }
    }

    if provider.is_empty() {
        eprintln!(
            "Usage: cargo run --example extract_provider <provider> [session-file-path]"
        );
        std::process::exit(1);
    }

    let provider = parse_provider(&provider).ok_or_else(|| {
        let message = format!("Unknown provider: {provider}");
        std::io::Error::new(std::io::ErrorKind::InvalidInput, message)
    })?;

    if let Some(list_count) = list_recent {
        let provider_dir = default_provider_dir(provider);
        let mut files = session_files(&provider_dir, max_size_bytes)?;
        files.sort_by(|a, b| b.0.cmp(&a.0));
        let total = files.len();
        let count = list_count.min(total);
        let registry = ExtractorRegistry::new();
        let extractor = registry
            .get(provider)
            .ok_or_else(|| format!("Provider not registered: {provider:?}"))?;
        println!("Provider: {provider:?}");
        println!("Directory: {}", provider_dir.display());
        println!("Showing {} of {} files", count, total);
        for (index, (modified, size, path)) in files.into_iter().take(count).enumerate() {
            if list_counts {
                let count = extractor.extract_messages(&path).await.map(|m| m.len());
                match count {
                    Ok(count) => println!(
                        "{}. {} ({} bytes, {:?}) -> {} messages",
                        index + 1,
                        path.display(),
                        size,
                        modified,
                        count
                    ),
                    Err(err) => println!(
                        "{}. {} ({} bytes, {:?}) -> error: {}",
                        index + 1,
                        path.display(),
                        size,
                        modified,
                        err
                    ),
                }
            } else {
                println!(
                    "{}. {} ({} bytes, {:?})",
                    index + 1,
                    path.display(),
                    size,
                    modified
                );
            }
        }
        return Ok(());
    }

    let resolved_path = match path {
        Some(path) if !path.is_empty() => PathBuf::from(path),
        _ => {
            let provider_dir = default_provider_dir(provider);
            match latest_session_file(&provider_dir, max_size_bytes)? {
                Some(found) => found,
                None => {
                    let message = format!(
                        "No session files found in {}",
                        provider_dir.display()
                    );
                    return Err(std::io::Error::new(std::io::ErrorKind::NotFound, message).into());
                }
            }
        }
    };

    if let Some(max_size_bytes) = max_size_bytes {
        let size = std::fs::metadata(&resolved_path)?.len();
        if size > max_size_bytes {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                format!(
                    "File exceeds max size ({} bytes): {}",
                    max_size_bytes,
                    resolved_path.display()
                ),
            )
            .into());
        }
    }
    let registry = ExtractorRegistry::new();
    let extractor = registry
        .get(provider)
        .ok_or_else(|| format!("Provider not registered: {provider:?}"))?;

    let messages = extractor.extract_messages(&resolved_path).await?;

    println!("Provider: {provider:?}");
    println!("Path: {}", resolved_path.display());
    println!("Message count: {}", messages.len());

    Ok(())
}
