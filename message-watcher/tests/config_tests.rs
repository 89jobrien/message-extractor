//! Verifies the watcher's default provider paths, address, and capacities.

use message_extractor::Provider;

#[test]
fn test_default_config() {
    use message_watcher::WatcherConfig;

    let config = WatcherConfig::default();

    // Should have all 7 providers
    assert_eq!(config.provider_paths().len(), 7);
    assert!(config.provider_paths().contains_key(&Provider::Claude));
    assert!(config.provider_paths().contains_key(&Provider::Cursor));

    // Should have default server address
    assert_eq!(config.server_addr().to_string(), "127.0.0.1:3030");

    // Should have default broadcast capacity
    assert_eq!(config.broadcast_capacity(), 100);
}
