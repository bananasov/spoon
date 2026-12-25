use std::fs;

use anyhow::{Context, Result, anyhow, bail};

use crate::config::Config;
use crate::git::Git;
use crate::paths;

use super::known::known_bucket_repo;
use super::local::local_buckets;
use super::repo::normalize_repo_uri;

/// Result of adding a bucket.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AddOutcome {
    Added,
    AlreadyExists,
    DuplicateRepository { bucket: String, repo: String },
}

/// Adds a bucket by cloning its repository.
///
/// # Errors
///
/// Returns an error if the bucket name or repository is invalid, Git fails, or
/// the clone fails.
pub fn add_bucket(
    config: &Config,
    git: &Git,
    name: &str,
    repo: Option<&str>,
) -> Result<AddOutcome> {
    if name.trim().is_empty() {
        bail!("bucket name is required");
    }

    let repo = match repo.filter(|repo| !repo.is_empty()) {
        Some(repo) => repo.to_owned(),
        None => known_bucket_repo(name)
            .map(str::to_owned)
            .ok_or_else(|| anyhow!("unknown bucket '{name}'. Try specifying <repo>."))?,
    };

    let root = paths::bucket_root(config, name)?;
    if root.exists() {
        return Ok(AddOutcome::AlreadyExists);
    }

    let normalized =
        normalize_repo_uri(&repo).ok_or_else(|| anyhow!("'{repo}' is not a valid Git URL"))?;

    for bucket in local_buckets(config)? {
        let bucket_root = paths::bucket_root(config, &bucket)?;
        if !bucket_root.join(".git").exists() {
            continue;
        }

        if let Ok(remote) = git.remote_origin_url(&bucket_root)
            && normalize_repo_uri(&remote).as_deref() == Some(normalized.as_str())
        {
            return Ok(AddOutcome::DuplicateRepository { bucket, repo });
        }
    }

    git.ls_remote(&repo, config.proxy.as_deref())?;
    paths::ensure(paths::buckets_dir(config)?)?;
    paths::ensure(&root)?;

    if let Err(err) = git.clone(&repo, &root, config.proxy.as_deref()) {
        let _ = fs::remove_dir_all(&root);
        return Err(err)
            .with_context(|| format!("failed to clone '{repo}' into {}", root.display()));
    }

    Ok(AddOutcome::Added)
}

/// Removes a local bucket.
///
/// # Errors
///
/// Returns an error if the bucket does not exist or cannot be removed.
pub fn rm_bucket(config: &Config, name: &str) -> Result<()> {
    if name.trim().is_empty() {
        bail!("bucket name is required");
    }

    let root = paths::bucket_root(config, name)?;
    if !root.exists() {
        bail!("bucket '{name}' not found");
    }

    fs::remove_dir_all(&root)
        .with_context(|| format!("failed to remove bucket directory {}", root.display()))?;
    Ok(())
}
