use std::fs;
use std::process::Command;

use anyhow::Result;
use git2::RepositoryInitOptions;
use tempfile::tempdir;

#[test]
fn skips_orphaned_worktree_and_logs_path() -> Result<()> {
    let root = tempdir()?;
    let canonical_root = root.path().canonicalize()?;

    let good_repo = canonical_root.join("good-repo");
    let mut opts = RepositoryInitOptions::new();
    opts.initial_head("main");
    git2::Repository::init_opts(&good_repo, &opts)?;

    let orphaned_worktree = canonical_root.join("orphaned-worktree");
    fs::create_dir(&orphaned_worktree)?;
    fs::write(
        orphaned_worktree.join(".git"),
        format!(
            "gitdir: {}/nonexistent/.git/worktrees/foo\n",
            canonical_root.display()
        ),
    )?;

    let output = Command::new(env!("CARGO_BIN_EXE_gfold"))
        .args(["--ignore-config-file", "--color-mode", "never"])
        .arg(&canonical_root)
        .output()?;

    assert!(
        output.status.success(),
        "expected exit 0, got {:?}, stderr: {}",
        output.status.code(),
        String::from_utf8_lossy(&output.stderr)
    );

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    assert!(
        stdout.contains("good-repo"),
        "expected stdout to report good-repo, got: {stdout}"
    );
    assert!(
        !stdout.contains("orphaned-worktree"),
        "expected stdout not to contain orphaned-worktree, got: {stdout}"
    );

    let expected_path = orphaned_worktree.display().to_string();
    assert!(
        stderr.contains("could not inspect repository at") && stderr.contains(&expected_path),
        "expected stderr to log offending repository path {expected_path}, got: {stderr}"
    );

    Ok(())
}
