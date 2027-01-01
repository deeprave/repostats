//! Test Helper Functions
//!
//! Shared utilities for scanner task tests

use super::super::*;
// Removed unused imports: QueryParams, collect_scan_messages, count_commit_messages
use crate::core::requirements::ScanRequires;
use std::path::Path;
use std::process::Command;
use tempfile::TempDir;

/// Run a git command in a test repository and assert that it succeeds.
pub fn run_git(repo_path: &Path, args: &[&str]) {
    let output = Command::new("git")
        .args(args)
        .current_dir(repo_path)
        .output()
        .expect("Failed to spawn git command");

    assert!(
        output.status.success(),
        "git {} failed\nstdout:\n{}\nstderr:\n{}",
        args.join(" "),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

/// Initialize a non-bare git repository for scanner tests with signing disabled.
pub fn init_test_git_repo(repo_path: &Path) {
    run_git(repo_path, &["init", "--initial-branch=main"]);
    run_git(repo_path, &["config", "user.name", "Test User"]);
    run_git(repo_path, &["config", "user.email", "test@example.com"]);
    run_git(repo_path, &["config", "commit.gpgsign", "false"]);
}

/// Initialize a non-bare SHA-256 git repository for scanner tests with signing disabled.
///
/// Parallel to [`init_test_git_repo`], but creates a repository using the
/// SHA-256 object format (`git init --object-format=sha256`) so scanner
/// behavior can be verified against 64-character object ids as well as the
/// default 40-character SHA-1 ones.
pub fn init_test_git_repo_sha256(repo_path: &Path) {
    run_git(
        repo_path,
        &["init", "--object-format=sha256", "--initial-branch=main"],
    );
    run_git(repo_path, &["config", "user.name", "Test User"]);
    run_git(repo_path, &["config", "user.email", "test@example.com"]);
    run_git(repo_path, &["config", "commit.gpgsign", "false"]);
}

/// Run `git rev-parse <rev>` in a test repository and return the resolved,
/// full-length object id as a string.
pub fn rev_parse(repo_path: &Path, rev: &str) -> String {
    let output = Command::new("git")
        .args(["rev-parse", rev])
        .current_dir(repo_path)
        .output()
        .expect("Failed to spawn git rev-parse");

    assert!(
        output.status.success(),
        "git rev-parse {} failed\nstderr:\n{}",
        rev,
        String::from_utf8_lossy(&output.stderr)
    );

    String::from_utf8_lossy(&output.stdout).trim().to_string()
}

/// Stage all changes and create an unsigned test commit.
pub fn commit_all(repo_path: &Path, message: &str) {
    run_git(repo_path, &["add", "."]);
    run_git(
        repo_path,
        &["-c", "commit.gpgsign=false", "commit", "-m", message],
    );
}

/// Helper to create a test git repository
pub fn create_test_repo() -> (TempDir, gix::Repository) {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let repo_path = temp_dir.path();
    // Initialize a bare git repo for testing
    let repo = gix::init_bare(repo_path).expect("Failed to init git repo");
    (temp_dir, repo)
}

/// Helper to create a ScannerTask with specific requirements
pub fn create_test_scanner_task(requirements: ScanRequires) -> (TempDir, ScannerTask) {
    let (_temp_dir, repo) = create_test_repo();
    let repo_path = repo.git_dir().to_string_lossy().to_string();

    let scanner = ScannerTask::builder_for_tests("test-scanner-123".to_string(), repo_path, repo)
        .with_requirements(requirements)
        .build();
    (_temp_dir, scanner)
}

/// Helper to create a test git repository with commits and history
pub fn create_test_repository() -> (TempDir, gix::Repository) {
    let temp_dir = TempDir::new().unwrap();
    let repo_path = temp_dir.path();

    init_test_git_repo(repo_path);

    // Create initial commit
    std::fs::write(repo_path.join("file1.txt"), "initial content").unwrap();
    commit_all(repo_path, "Initial commit");

    let repo = gix::open(repo_path).expect("Failed to open repository");
    (temp_dir, repo)
}

/// Helper to create a SHA-256 test git repository with commits and history.
///
/// Parallel to [`create_test_repository`], but using the SHA-256 object
/// format, so tests can exercise the same scanner behavior against a
/// repository with 64-character object ids.
pub fn create_test_repository_sha256() -> (TempDir, gix::Repository) {
    let temp_dir = TempDir::new().unwrap();
    let repo_path = temp_dir.path();

    init_test_git_repo_sha256(repo_path);

    // Create initial commit
    std::fs::write(repo_path.join("file1.txt"), "initial content").unwrap();
    commit_all(repo_path, "Initial commit");

    let repo = gix::open(repo_path).expect("Failed to open SHA-256 repository");
    (temp_dir, repo)
}
