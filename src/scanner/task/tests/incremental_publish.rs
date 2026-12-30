//! Incremental scan-and-publish tests
//!
//! `scan_commits_and_publish_incrementally` is the only production caller of
//! `ScannerTask::publish_message`; these tests exercise that real path end to
//! end (publish -> real queue -> consumer), rather than the test-only
//! streaming-callback helpers used elsewhere that bypass `publish_message`.

use crate::queue::api::get_queue_service;
use crate::scanner::task::core::ScannerTask;
use crate::scanner::task::tests::helpers::create_test_repo;
use crate::scanner::types::{ScanMessage, ScanRequires};

#[tokio::test]
async fn test_scan_commits_and_publish_incrementally_reaches_real_queue() {
    // Use a scanner/producer id unique to this test, rather than the shared
    // create_test_scanner_task helper's hardcoded id, since this test filters
    // messages on the real global queue by producer_id and must not collide
    // with any other test that might publish to that same queue.
    let (_temp_dir, repo) = create_test_repo();
    let repo_path = repo.git_dir().to_string_lossy().to_string();
    let scanner_task = ScannerTask::builder_for_tests(
        "test-scanner-incremental-publish".to_string(),
        repo_path,
        repo,
    )
    .with_requirements(ScanRequires::COMMITS)
    .build();

    let consumer = get_queue_service()
        .create_consumer("incremental-publish-test".to_string())
        .expect("Failed to create test queue consumer");

    scanner_task
        .scan_commits_and_publish_incrementally()
        .await
        .expect("Incremental scan-and-publish should succeed");

    let messages = consumer
        .read_batch(16)
        .expect("Should be able to read published messages back from the real queue");

    let own_messages: Vec<_> = messages
        .iter()
        .filter(|m| m.header.producer_id == scanner_task.scanner_id())
        .collect();

    assert!(
        !own_messages.is_empty(),
        "publish_message should have put at least one message on the real queue for this scanner"
    );

    let first: ScanMessage = serde_json::from_str(&own_messages[0].data)
        .expect("Published message data should deserialize back into a ScanMessage");
    assert!(
        matches!(first, ScanMessage::ScanStarted { .. }),
        "First message published via the real path should be ScanStarted"
    );

    let last: ScanMessage = serde_json::from_str(&own_messages[own_messages.len() - 1].data)
        .expect("Published message data should deserialize back into a ScanMessage");
    assert!(
        matches!(last, ScanMessage::ScanCompleted { .. }),
        "Last message published via the real path should be ScanCompleted"
    );
}
