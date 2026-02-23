use serde::{Deserialize, Serialize};

#[derive(Clone, PartialEq, Deserialize, Serialize, Debug)]
pub struct MessageEvent {
    pub provider: String,
    pub file_path: String,
    pub message: Message,
}

#[derive(Clone, PartialEq, Deserialize, Serialize, Debug)]
pub struct Message {
    pub role: String,
    pub content: String,
    pub timestamp: Option<String>,
}

#[derive(Clone, PartialEq, Debug)]
pub enum ConnectionStatus {
    Connecting,
    Connected,
    Disconnected,
    Error(String),
}

impl ConnectionStatus {
    pub fn color(&self) -> &str {
        match self {
            ConnectionStatus::Connected => "#22c55e",
            ConnectionStatus::Connecting => "#eab308",
            ConnectionStatus::Disconnected => "#6b7280",
            ConnectionStatus::Error(_) => "#ef4444",
        }
    }

    pub fn text(&self) -> String {
        match self {
            ConnectionStatus::Connected => "Connected".to_string(),
            ConnectionStatus::Connecting => "Connecting...".to_string(),
            ConnectionStatus::Disconnected => "Disconnected".to_string(),
            ConnectionStatus::Error(e) => format!("Error: {}", e),
        }
    }

    pub fn indicator(&self) -> &str {
        match self {
            ConnectionStatus::Connected => "🟢",
            ConnectionStatus::Connecting => "🟡",
            ConnectionStatus::Disconnected => "⚪",
            ConnectionStatus::Error(_) => "🔴",
        }
    }
}
