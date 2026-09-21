//! Configures provider paths, server binding, persistence, and resource limits.

use message_extractor::Provider;
use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::PathBuf;

/// Default server address - LOCALHOST ONLY for security
///
/// The server binds to 127.0.0.1 (localhost) by default to prevent
/// unauthorized network access. The SSE endpoint has no authentication
/// and permissive CORS settings, making it unsafe for public interfaces.
const DEFAULT_SERVER_ADDR: SocketAddr = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 3030);

#[derive(Debug, Clone)]
pub struct WatcherConfig {
    provider_paths: HashMap<Provider, PathBuf>,
    server_addr: SocketAddr,
    broadcast_capacity: usize,
    max_concurrent_tasks: usize,
    max_history_size: usize,
    cache_db_path: PathBuf,
}

impl WatcherConfig {
    /// Returns the session directory configured for each provider.
    pub const fn provider_paths(&self) -> &HashMap<Provider, PathBuf> {
        &self.provider_paths
    }

    /// Returns the socket address used by the HTTP server.
    pub const fn server_addr(&self) -> SocketAddr {
        self.server_addr
    }

    /// Returns the maximum number of events buffered for broadcast clients.
    pub const fn broadcast_capacity(&self) -> usize {
        self.broadcast_capacity
    }

    /// Returns the maximum number of file-processing tasks allowed at once.
    pub const fn max_concurrent_tasks(&self) -> usize {
        self.max_concurrent_tasks
    }

    /// Returns the maximum number of events retained in memory.
    pub const fn max_history_size(&self) -> usize {
        self.max_history_size
    }

    /// Returns the path to the SQLite message cache.
    pub const fn cache_db_path(&self) -> &PathBuf {
        &self.cache_db_path
    }
}

impl Default for WatcherConfig {
    fn default() -> Self {
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
        let home_dir = PathBuf::from(home);

        let mut paths = HashMap::new();
        paths.insert(Provider::Claude, home_dir.join(".claude/projects"));
        paths.insert(Provider::Cursor, home_dir.join(".cursor/sessions"));
        paths.insert(Provider::Copilot, home_dir.join(".copilot/history"));
        paths.insert(Provider::Codex, home_dir.join(".codex/sessions"));
        paths.insert(Provider::Gemini, home_dir.join(".gemini/conversations"));
        paths.insert(Provider::OpenCode, home_dir.join(".opencode/sessions"));
        paths.insert(Provider::Droid, home_dir.join(".droid/chats"));

        let cache_db_path = home_dir.join(".message-watcher").join("messages.db");

        Self {
            provider_paths: paths,
            server_addr: DEFAULT_SERVER_ADDR,
            broadcast_capacity: 100,
            max_concurrent_tasks: 10, // Prevent unbounded task spawning
            max_history_size: 10_000, // Keep at most 10k messages in memory
            cache_db_path,
        }
    }
}
