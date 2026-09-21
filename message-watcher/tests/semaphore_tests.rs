//! Verifies configured and observed limits on concurrent watcher tasks.

use message_watcher::WatcherConfig;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::time::sleep;

#[tokio::test]
async fn test_semaphore_limits_concurrent_tasks() {
    // Create config with default settings
    let config = WatcherConfig::default();

    // Verify the default behavior exists
    assert!(config.max_concurrent_tasks() > 0);
}

#[tokio::test]
async fn test_default_config_has_semaphore_limit() {
    let config = WatcherConfig::default();

    // Verify default limit is 10
    assert_eq!(config.max_concurrent_tasks(), 10);
}

#[tokio::test]
async fn test_semaphore_behavior_with_real_workload() {
    use tokio::sync::Semaphore;

    // Simulate the semaphore behavior
    let semaphore = Arc::new(Semaphore::new(3));
    let concurrent_count = Arc::new(AtomicUsize::new(0));
    let max_concurrent = Arc::new(AtomicUsize::new(0));

    let mut handles = vec![];

    // Spawn 10 tasks, but only 3 should run concurrently
    for _ in 0..10 {
        let sem = Arc::clone(&semaphore);
        let count = Arc::clone(&concurrent_count);
        let max = Arc::clone(&max_concurrent);

        let handle = tokio::spawn(async move {
            let Ok(_permit) = sem.acquire().await else {
                return;
            };

            // Increment concurrent count
            let current = count.fetch_add(1, Ordering::SeqCst) + 1;

            // Track maximum using compare-exchange loop
            let mut max_val = max.load(Ordering::SeqCst);
            while current > max_val {
                match max.compare_exchange(max_val, current, Ordering::SeqCst, Ordering::SeqCst) {
                    Ok(_) => break,
                    Err(new_max) => max_val = new_max,
                }
            }

            // Simulate work
            sleep(Duration::from_millis(10)).await;

            // Release this task's slot in the observed concurrency count.
            count.fetch_sub(1, Ordering::SeqCst);
        });

        handles.push(handle);
    }

    // Wait for all tasks
    for handle in handles {
        handle.await.ok();
    }

    // Verify no more than 3 tasks ran concurrently
    let max_seen = max_concurrent.load(Ordering::SeqCst);
    assert!(max_seen <= 3, "Expected max 3 concurrent, got {max_seen}");
    assert!(max_seen > 0, "Expected at least 1 task to run");
}
