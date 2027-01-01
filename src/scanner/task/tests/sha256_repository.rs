//! SHA-256 Repository Tests
//!
//! Parallel to the SHA-1 commit traversal, diff analysis, and file
//! extraction tests, but run against a repository created with
//! `git init --object-format=sha256`. These verify that the scanner
//! handles full 64-character SHA-256 object ids correctly, instead of
//! silently truncating them to a 40-character SHA-1-shaped string.

use super::super::ScannerTask;
use crate::core::requirements::ScanRequires;
use crate::scanner::manager::ScannerManager;
use crate::scanner::task::tests::helpers::{
    commit_all, create_test_repository_sha256, init_test_git_repo_sha256, rev_parse,
};
use crate::scanner::tests::helpers::collect_scan_messages;
use crate::scanner::types::{ChangeType, ScanMessage};
use serial_test::serial;
use tempfile::TempDir;

/// A SHA-256 repository opens successfully and reports the SHA-256 object format.
#[tokio::test]
#[serial]
async fn test_open_sha256_repository() {
    let (_temp_dir, repo) = create_test_repository_sha256();

    assert_eq!(
        repo.object_hash(),
        gix::hash::Kind::Sha256,
        "Repository initialized with --object-format=sha256 should report the Sha256 object hash kind"
    );
    assert_eq!(
        repo.object_hash().len_in_hex(),
        64,
        "SHA-256 object ids should be 64 hex characters long"
    );
}

/// Discovering and validating a SHA-256 repository through the production
/// `ScannerManager::validate_repository` path (which uses `gix::discover`,
/// not `gix::open`) succeeds, including when invoked from a nested working
/// directory rather than the repository root, and reports the SHA-256
/// object format.
#[tokio::test]
#[serial]
async fn test_validate_repository_discovers_sha256_repository() {
    let temp_dir = TempDir::new().unwrap();
    let repo_path = temp_dir.path();

    init_test_git_repo_sha256(repo_path);
    std::fs::write(repo_path.join("file1.txt"), "content").unwrap();
    let nested_dir = repo_path.join("nested").join("dir");
    std::fs::create_dir_all(&nested_dir).unwrap();
    commit_all(repo_path, "Initial commit");

    let manager = ScannerManager::create().await;

    let (repo, _git_dir) = manager
        .validate_repository(&nested_dir, None, None)
        .expect("Should discover the SHA-256 repository from a nested working directory");

    assert_eq!(
        repo.object_hash(),
        gix::hash::Kind::Sha256,
        "Discovered repository should report the Sha256 object hash kind"
    );
}

/// Commit traversal over a SHA-256 repository enumerates commits with
/// full 64-character hashes, matching the SHA-1 traversal behavior.
#[tokio::test]
#[serial]
async fn test_commit_traversal_sha256() {
    let temp_dir = TempDir::new().unwrap();
    let repo_path = temp_dir.path();

    init_test_git_repo_sha256(repo_path);

    for i in 1..=3 {
        std::fs::write(
            repo_path.join(format!("file{}.txt", i)),
            format!("content {}", i),
        )
        .unwrap();
        commit_all(repo_path, &format!("Commit {}", i));
    }

    let repo = gix::open(repo_path).unwrap();
    let scanner_task = ScannerTask::builder_for_tests(
        "test-scanner-sha256".to_string(),
        repo_path.to_string_lossy().to_string(),
        repo,
    )
    .with_requirements(ScanRequires::COMMITS)
    .build();

    let messages = collect_scan_messages(&scanner_task, None).await.unwrap();

    let commit_hashes: Vec<String> = messages
        .iter()
        .filter_map(|m| match m {
            ScanMessage::CommitData { commit_info, .. } => Some(commit_info.hash.clone()),
            _ => None,
        })
        .collect();

    assert_eq!(
        commit_hashes.len(),
        3,
        "Should enumerate all 3 commits in the SHA-256 repository"
    );
    for hash in &commit_hashes {
        assert_eq!(
            hash.len(),
            64,
            "Commit hash should be the full 64-character SHA-256 hex id, got '{}'",
            hash
        );
    }
}

/// Diff analysis over a SHA-256 repository reports changed files and
/// change types equivalently to the SHA-1 case.
#[tokio::test]
#[serial]
async fn test_diff_analysis_sha256() {
    let temp_dir = TempDir::new().unwrap();
    let repo_path = temp_dir.path();

    init_test_git_repo_sha256(repo_path);

    std::fs::write(repo_path.join("README.md"), "# Test\n\nInitial.").unwrap();
    commit_all(repo_path, "Initial commit");
    let initial_commit_id = rev_parse(repo_path, "HEAD");

    std::fs::write(repo_path.join("README.md"), "# Test\n\nUpdated.").unwrap();
    std::fs::write(repo_path.join("new_file.txt"), "new content").unwrap();
    commit_all(repo_path, "Update README and add new_file");
    let second_commit_id = rev_parse(repo_path, "HEAD");

    let repo = gix::open(repo_path).unwrap();
    let scanner_task = ScannerTask::builder_for_tests(
        "test-scanner-sha256".to_string(),
        repo_path.to_string_lossy().to_string(),
        repo,
    )
    .with_requirements(ScanRequires::FILE_CHANGES)
    .build();

    let messages = collect_scan_messages(&scanner_task, None).await.unwrap();

    let file_changes: Vec<_> = messages
        .iter()
        .filter_map(|msg| match msg {
            ScanMessage::FileChange {
                file_path,
                change_data,
                commit_context,
                ..
            } => Some((file_path, change_data, commit_context)),
            _ => None,
        })
        .collect();

    assert!(
        !file_changes.is_empty(),
        "Should detect file changes in the SHA-256 repository"
    );

    for (file_path, change_data, commit_context) in &file_changes {
        assert!(!file_path.is_empty(), "File path should not be empty");
        assert!(
            matches!(
                change_data.change_type,
                ChangeType::Added | ChangeType::Modified | ChangeType::Deleted
            ),
            "Should have a valid change type"
        );
        assert_eq!(
            commit_context.hash.len(),
            64,
            "Commit context hash should be the full 64-character SHA-256 hex id"
        );
    }

    // The second commit's changes must be exercised too, not just the
    // parent-less root commit, and its parent_hashes must be the full,
    // untruncated SHA-256 id of the initial commit.
    let second_commit_changes: Vec<_> = file_changes
        .iter()
        .filter(|(_, _, commit_context)| commit_context.hash == second_commit_id)
        .collect();

    assert!(
        !second_commit_changes.is_empty(),
        "Should detect file changes for the second commit, not only the root commit"
    );

    for (file_path, change_data, commit_context) in &second_commit_changes {
        match file_path.as_str() {
            "README.md" => assert_eq!(
                change_data.change_type,
                ChangeType::Modified,
                "README.md should be Modified in the second commit"
            ),
            "new_file.txt" => assert_eq!(
                change_data.change_type,
                ChangeType::Added,
                "new_file.txt should be Added in the second commit"
            ),
            other => panic!("Unexpected file path in second commit changes: {}", other),
        }

        assert_eq!(
            commit_context.parent_hashes,
            vec![initial_commit_id.clone()],
            "Second commit's parent_hashes should be the full 64-character SHA-256 id of the initial commit"
        );
    }
}

/// File content extraction from a SHA-256 repository, through the real
/// production checkout path (`extract_commit_files_to_directory`), returns
/// the correct content for a file as of a specific commit.
#[tokio::test]
#[serial]
async fn test_file_content_extraction_sha256() {
    let temp_dir = TempDir::new().unwrap();
    let repo_path = temp_dir.path();

    init_test_git_repo_sha256(repo_path);

    std::fs::write(repo_path.join("README.md"), "# SHA-256 test content").unwrap();
    commit_all(repo_path, "Add README");

    let repo = gix::open(repo_path).unwrap();
    let head_sha = repo.head_commit().unwrap().id().to_string();
    let scanner_task = ScannerTask::builder_for_tests(
        "test-scanner-sha256".to_string(),
        repo_path.to_string_lossy().to_string(),
        repo,
    )
    .build();

    let extract_dir = TempDir::new().unwrap();
    let files_extracted = scanner_task
        .extract_commit_files_to_directory(&head_sha, extract_dir.path(), None)
        .await
        .unwrap();

    assert_eq!(
        files_extracted, 1,
        "Should extract exactly the one committed file"
    );

    let content = std::fs::read_to_string(extract_dir.path().join("README.md")).unwrap();
    assert_eq!(
        content, "# SHA-256 test content",
        "Extracted file content should match what was committed"
    );
}

/// Resolving a short (abbreviated) SHA-256 reference still resolves to the
/// full 64-character commit id, matching the SHA-1 short-SHA behavior.
#[tokio::test]
#[serial]
async fn test_short_sha_resolution_sha256() {
    let temp_dir = TempDir::new().unwrap();
    let repo_path = temp_dir.path();

    init_test_git_repo_sha256(repo_path);
    std::fs::write(repo_path.join("file1.txt"), "content").unwrap();
    commit_all(repo_path, "Initial commit");

    let repo = gix::open(repo_path).unwrap();
    let scanner_task = ScannerTask::builder_for_tests(
        "test-scanner-sha256".to_string(),
        repo_path.to_string_lossy().to_string(),
        repo,
    )
    .build();

    let full_sha = scanner_task.resolve_start_point("HEAD").await.unwrap();
    let short_sha = &full_sha[..12];

    let resolved = scanner_task.resolve_start_point(short_sha).await.unwrap();

    assert_eq!(
        resolved, full_sha,
        "Short SHA-256 prefix should resolve to the same full commit id"
    );
}

/// Sanity check that the fixture's `git rev-parse HEAD` output is a
/// genuinely full-length SHA-256 id, so other tests in this module are
/// exercising real 64-character ids rather than an accidental SHA-1 fallback.
#[tokio::test]
#[serial]
async fn test_fixture_produces_sha256_ids() {
    let temp_dir = TempDir::new().unwrap();
    let repo_path = temp_dir.path();

    init_test_git_repo_sha256(repo_path);
    std::fs::write(repo_path.join("file1.txt"), "content").unwrap();
    commit_all(repo_path, "Initial commit");

    let output = std::process::Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(repo_path)
        .output()
        .expect("git rev-parse should run");
    let head_sha = std::str::from_utf8(&output.stdout).unwrap().trim();

    assert_eq!(
        head_sha.len(),
        64,
        "git rev-parse HEAD should report a 64-character SHA-256 id for this fixture"
    );
}
