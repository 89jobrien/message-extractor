//! Provider path resolution
//!
//! Maps file paths to their corresponding AI provider based on directory location.

use crate::WatcherConfig;
use message_extractor::Provider;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Resolves file paths to their corresponding providers
///
/// Maintains a mapping of providers to their base directories,
/// allowing efficient lookup of which provider a file belongs to.
#[derive(Clone)]
pub struct ProviderResolver {
    provider_paths: HashMap<Provider, PathBuf>,
}

impl ProviderResolver {
    /// Create a new provider resolver from configuration
    pub fn new(config: &WatcherConfig) -> Self {
        Self {
            provider_paths: config.provider_paths().clone(),
        }
    }

    /// Determine which provider a file path belongs to
    ///
    /// Returns `None` if the path doesn't match any known provider directory.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use std::path::Path;
    ///
    /// let resolver = ProviderResolver::new(&config);
    /// let provider = resolver.provider_for_path(Path::new("/home/user/.claude/session.jsonl"));
    /// assert_eq!(provider, Some(Provider::Claude));
    /// ```
    pub fn provider_for_path(&self, path: &Path) -> Option<Provider> {
        for (provider, dir) in &self.provider_paths {
            if path.starts_with(dir) {
                return Some(*provider);
            }
        }
        None
    }

    /// Get all provider directories
    ///
    /// Returns an iterator over all configured provider base directories.
    pub fn directories(&self) -> impl Iterator<Item = &PathBuf> {
        self.provider_paths.values()
    }

    /// Get all configured providers
    pub fn providers(&self) -> impl Iterator<Item = &Provider> {
        self.provider_paths.keys()
    }

    /// Get the directory for a specific provider
    pub fn directory_for(&self, provider: Provider) -> Option<&PathBuf> {
        self.provider_paths.get(&provider)
    }

    /// Check if a provider is configured
    pub fn has_provider(&self, provider: Provider) -> bool {
        self.provider_paths.contains_key(&provider)
    }

    /// Get the number of configured providers
    pub fn provider_count(&self) -> usize {
        self.provider_paths.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_provider_for_path() {
        let config = WatcherConfig::default();
        let resolver = ProviderResolver::new(&config);

        // This test assumes the default config has Claude provider
        let claude_dir = config.provider_paths().get(&Provider::Claude).unwrap();
        let test_path = claude_dir.join("session.jsonl");

        let provider = resolver.provider_for_path(&test_path);
        assert_eq!(provider, Some(Provider::Claude));
    }

    #[test]
    fn test_unknown_path_returns_none() {
        let config = WatcherConfig::default();
        let resolver = ProviderResolver::new(&config);

        let unknown_path = PathBuf::from("/completely/unknown/path/file.jsonl");
        let provider = resolver.provider_for_path(&unknown_path);

        assert_eq!(provider, None);
    }

    #[test]
    fn test_provider_count() {
        let config = WatcherConfig::default();
        let resolver = ProviderResolver::new(&config);

        assert!(resolver.provider_count() > 0);
    }

    #[test]
    fn test_has_provider() {
        let config = WatcherConfig::default();
        let resolver = ProviderResolver::new(&config);

        assert!(resolver.has_provider(Provider::Claude));
    }

    #[test]
    fn test_directory_for_provider() {
        let config = WatcherConfig::default();
        let resolver = ProviderResolver::new(&config);

        let claude_dir = resolver.directory_for(Provider::Claude);
        assert!(claude_dir.is_some());
    }
}
