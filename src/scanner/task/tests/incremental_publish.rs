//! Incremental scan-and-publish tests
//!
//! `scan_commits_and_publish_incrementally` is the only production caller of
//! `ScannerTask::publish_message`; these tests exercise that real path end to
//! end (publish -> real queue -> consumer), rather than the test-only
//! streaming-callback helpers used elsewhere that bypass `publish_message`.

use crate::core::requirements::ScanRequires;
use crate::queue::api::get_queue_service;
use crate::scanner::task::core::ScannerTask;
use crate::scanner::task::tests::helpers::create_test_repository;
use crate::scanner::types::ScanMessage;

#[tokio::test]
async fn test_scan_commits_and_publish_incrementally_reaches_real_queue() {
    // Use a scanner/producer id unique to this test, rather than the shared
    // create_test_scanner_task helper's hardcoded id, since this test filters
    // messages on the real global queue by producer_id and must not collide
    // with any other test that might publish to that same queue.
    //
    // Use create_test_repository (has an initial commit), not create_test_repo
    // (empty bare repo): an empty repo takes scan_commits_with_query's
    // empty-repository early-return path and never reaches the CommitData
    // publishing this test exists to cover.
    let (_temp_dir, repo) = create_test_repository();
    let repo_path = repo.path().to_string_lossy().to_string();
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

    // Drain all available messages rather than a single bounded read_batch:
    // the global queue is shared process-wide, so a fixed-size batch could
    // under cargo test's parallel in-process execution miss or truncate this
    // scanner's own messages.
    let mut own_messages = Vec::new();
    while let Some(message) = consumer
        .read()
        .expect("Should be able to read published messages back from the real queue")
    {
        if message.header.producer_id == scanner_task.scanner_id() {
            own_messages.push(message);
        }
    }

    assert!(
        own_messages.len() >= 2,
        "Scanning a repository with a commit should publish at least ScanStarted and \
         ScanCompleted (got {} message(s) for this scanner)",
        own_messages.len()
    );

    let first: ScanMessage = serde_json::from_str(&own_messages[0].data)
        .expect("Published message data should deserialize back into a ScanMessage");
    assert!(
        matches!(first, ScanMessage::ScanStarted { .. }),
        "First message published via the real path should be ScanStarted"
    );

    let has_commit_data = own_messages[1..own_messages.len() - 1].iter().any(|m| {
        matches!(
            serde_json::from_str::<ScanMessage>(&m.data),
            Ok(ScanMessage::CommitData { .. })
        )
    });
    assert!(
        has_commit_data,
        "Scanning a repository with a commit should publish at least one CommitData message"
    );

    let last: ScanMessage = serde_json::from_str(&own_messages[own_messages.len() - 1].data)
        .expect("Published message data should deserialize back into a ScanMessage");
    match last {
        ScanMessage::ScanCompleted { stats, .. } => {
            assert_eq!(
                stats.total_commits, 1,
                "Scanning a repository with one commit should report total_commits == 1"
            );
        }
        other => panic!(
            "Last message published via the real path should be ScanCompleted, got {other:?}"
        ),
    }
}
