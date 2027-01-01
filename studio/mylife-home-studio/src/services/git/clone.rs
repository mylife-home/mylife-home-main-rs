//! Brings the repository in when the studio starts without one.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use git2::{FetchOptions, build::RepoBuilder};
use thiserror::Error;

use super::repo::{Credentials, callbacks};

#[derive(Debug, Error)]
pub enum CloneError {
    #[error("'{}' holds files but no usable repository: {source}", root.display())]
    NotARepository { root: PathBuf, source: git2::Error },
    #[error("could not clone '{url}': {source}")]
    Clone { url: String, source: git2::Error },
    #[error("could not prepare '{}': {source}", path.display())]
    Io { path: PathBuf, source: io::Error },
    #[error("clone task failed: {0}")]
    TaskFailed(#[from] tokio::task::JoinError),
}

/// Clones `url` into `root` when it is missing or empty. A repository already
/// there is kept as it is, and anything else is left alone and reported.
pub async fn clone_if_missing(
    root: PathBuf,
    url: String,
    credentials: Credentials,
) -> Result<(), CloneError> {
    tokio::task::spawn_blocking(move || prepare(&root, &url, credentials)).await?
}

fn prepare(root: &Path, url: &str, credentials: Credentials) -> Result<(), CloneError> {
    if !is_missing_or_empty(root)? {
        return match git2::Repository::open(root) {
            Ok(_) => {
                tracing::info!(root = %root.display(), "keeping the repository already there");
                Ok(())
            }
            Err(source) => Err(CloneError::NotARepository {
                root: root.to_owned(),
                source,
            }),
        };
    }

    tracing::info!(url, root = %root.display(), "cloning the repository");

    clone(root, url, credentials)?;

    tracing::info!("repository cloned");

    Ok(())
}

/// Clones next to the root and moves the result there once complete, so that a
/// clone cut short is never taken for a repository. The root must then be a
/// folder inside the mounted volume, not its mount point.
fn clone(root: &Path, url: &str, credentials: Credentials) -> Result<(), CloneError> {
    let name = root.file_name().unwrap_or_default().to_string_lossy();
    let partial = root.with_file_name(format!(".{name}.partial"));

    if partial.exists() {
        fs::remove_dir_all(&partial).map_err(io_error(&partial))?;
    }

    fs::create_dir_all(&partial).map_err(io_error(&partial))?;

    let mut options = FetchOptions::new();
    options.remote_callbacks(callbacks(credentials));

    RepoBuilder::new()
        .fetch_options(options)
        .clone(url, &partial)
        .map_err(|source| CloneError::Clone {
            url: url.to_owned(),
            source,
        })?;

    fs::rename(&partial, root).map_err(io_error(root))
}

fn is_missing_or_empty(root: &Path) -> Result<bool, CloneError> {
    match fs::read_dir(root) {
        Ok(mut entries) => Ok(entries.next().is_none()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(true),
        Err(error) => Err(io_error(root)(error)),
    }
}

fn io_error(path: &Path) -> impl FnOnce(io::Error) -> CloneError + use<> {
    let path = path.to_owned();
    move |source| CloneError::Io { path, source }
}

#[cfg(test)]
mod tests {
    use super::super::repo::tests::{Fixture, TempDir};
    use super::*;

    fn url(fixture: &Fixture) -> String {
        fixture.root.to_string_lossy().into_owned()
    }

    #[test]
    fn a_missing_or_empty_root_is_cloned_and_tracks_its_remote() {
        let origin = Fixture::new("clone-origin");
        let dir = TempDir::new("clone");

        let missing = dir.path.join("missing");
        let empty = dir.path.join("empty");
        fs::create_dir(&empty).unwrap();

        for root in [missing, empty] {
            prepare(&root, &url(&origin), Credentials::default()).unwrap();

            assert!(root.join("tracked.txt").is_file());

            let repo = git2::Repository::open(&root).unwrap();
            let branch = repo.head().unwrap().shorthand().unwrap().to_owned();
            let branch = repo.find_branch(&branch, git2::BranchType::Local).unwrap();
            assert!(branch.upstream().is_ok());
        }
    }

    #[test]
    fn a_repository_already_there_keeps_its_edits() {
        let origin = Fixture::new("keep-origin");
        let dir = TempDir::new("keep");
        let root = dir.path.join("data");

        prepare(&root, &url(&origin), Credentials::default()).unwrap();
        fs::write(root.join("tracked.txt"), "edited").unwrap();
        prepare(&root, &url(&origin), Credentials::default()).unwrap();

        assert_eq!(
            fs::read_to_string(root.join("tracked.txt")).unwrap(),
            "edited"
        );
    }

    #[test]
    fn a_folder_of_something_else_is_refused_and_left_alone() {
        let origin = Fixture::new("refuse-origin");
        let dir = TempDir::new("refuse");
        let root = dir.path.join("data");
        fs::create_dir(&root).unwrap();
        fs::write(root.join("precious.txt"), "precious").unwrap();

        let error = prepare(&root, &url(&origin), Credentials::default()).unwrap_err();

        assert!(matches!(error, CloneError::NotARepository { .. }));
        assert_eq!(fs::read_dir(&root).unwrap().count(), 1);
    }

    #[test]
    fn a_failed_clone_leaves_the_root_free_for_the_next_try() {
        let origin = Fixture::new("retry-origin");
        let dir = TempDir::new("retry");
        let root = dir.path.join("data");
        let nowhere = dir.path.join("nowhere").to_string_lossy().into_owned();

        let error = prepare(&root, &nowhere, Credentials::default()).unwrap_err();
        assert!(matches!(error, CloneError::Clone { .. }));
        assert!(!root.exists());

        // What a clone killed halfway leaves behind.
        fs::create_dir_all(dir.path.join(".data.partial/.git")).unwrap();

        prepare(&root, &url(&origin), Credentials::default()).unwrap();
        assert!(root.join("tracked.txt").is_file());
    }
}
