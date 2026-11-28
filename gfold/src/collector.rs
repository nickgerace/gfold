//! This module contains the functionality for generating reports.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::Result;
use log::error;
use rayon::prelude::*;
use target::TargetCollector;

use crate::repository_view::RepositoryView;

mod target;

/// This type represents a [`BTreeMap`] using an optional [`String`] for keys, which represents the
/// parent directory for a group of reports ([`Vec<RepositoryView>`]). The values corresponding to those keys
/// are the actual groups of reports.
///
/// We use a [`BTreeMap`] instead of a [`HashMap`](std::collections::HashMap) in order to have
/// sorted keys.
pub type RepositoryCollection = BTreeMap<Option<String>, Vec<RepositoryView>>;

type UnprocessedRepositoryView = (PathBuf, Result<RepositoryView>);

/// Generate [`RepositoryCollection`] for a given path and its children.
pub fn run(
    path: &Path,
    include_email: bool,
    include_submodules: bool,
) -> Result<RepositoryCollection> {
    let unprocessed = TargetCollector::run(path.to_path_buf())?
        .into_par_iter()
        .map(|path| {
            let view = RepositoryView::new(&path, include_email, include_submodules);
            (path, view)
        })
        .collect::<Vec<UnprocessedRepositoryView>>();

    let mut processed = RepositoryCollection::new();
    for (repo_path, maybe_view) in unprocessed {
        let view = match maybe_view {
            Ok(view) => view,
            Err(e) => {
                error!(
                    "could not inspect repository at {}: {e:#}",
                    repo_path.display()
                );
                continue;
            }
        };
        processed.entry(view.parent.clone()).or_default().push(view);
    }
    Ok(processed)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use git2::RepositoryInitOptions;
    use tempfile::tempdir;

    use super::*;

    #[allow(clippy::panic_in_result_fn)]
    #[test]
    fn skips_orphaned_worktree_and_keeps_valid_repos() -> Result<()> {
        let root = tempdir()?;
        let good_repo = root.path().join("good-repo");
        let mut opts = RepositoryInitOptions::new();
        opts.initial_head("main");
        git2::Repository::init_opts(&good_repo, &opts)?;

        let orphaned_worktree = root.path().join("orphaned-worktree");
        fs::create_dir(&orphaned_worktree)?;
        fs::write(
            orphaned_worktree.join(".git"),
            format!(
                "gitdir: {}/nonexistent/.git/worktrees/foo\n",
                root.path().display()
            ),
        )?;

        let collection = run(root.path(), true, true)?;
        let key = Some(root.path().to_string_lossy().into_owned());
        let views = collection
            .get(&key)
            .expect("expected valid repository group in collection");
        assert_eq!(views.len(), 1);
        assert_eq!(views[0].name, "good-repo");
        Ok(())
    }

    #[allow(clippy::panic_in_result_fn)]
    #[test]
    fn skips_corrupt_git_directory_and_keeps_valid_repos() -> Result<()> {
        let root = tempdir()?;
        let good_repo = root.path().join("good-repo");
        let mut opts = RepositoryInitOptions::new();
        opts.initial_head("main");
        git2::Repository::init_opts(&good_repo, &opts)?;

        let corrupt_repo = root.path().join("corrupt-repo");
        fs::create_dir_all(corrupt_repo.join(".git"))?;

        let collection = run(root.path(), false, false)?;
        let key = Some(root.path().to_string_lossy().into_owned());
        let views = collection
            .get(&key)
            .expect("expected valid repository group in collection");
        assert_eq!(views.len(), 1);
        assert_eq!(views[0].name, "good-repo");
        Ok(())
    }
}
