use message_extractor::Provider;
use std::collections::HashMap;
use std::net::SocketAddr;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct WatcherConfig {
    provider_paths: HashMap<Provider, PathBuf>,
    server_addr: SocketAddr,
    broadcast_capacity: usize,
}

impl WatcherConfig {
    pub fn provider_paths(&self) -> &HashMap<Provider, PathBuf> {
        &self.provider_paths
    }

    pub fn server_addr(&self) -> SocketAddr {
        self.server_addr
    }

    pub fn broadcast_capacity(&self) -> usize {
        self.broadcast_capacity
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

        Self {
            provider_paths: paths,
            server_addr: "127.0.0.1:3030".parse().unwrap(),
            broadcast_capacity: 100,
        }
    }
}
