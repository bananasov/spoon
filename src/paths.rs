use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use crate::config::Config;

/// Returns the Scoop root directory.
///
/// Resolution order: `SCOOP` environment variable, `root_path` config, then
/// `%USERPROFILE%\scoop`.
///
/// # Errors
///
/// Returns an error if the home directory cannot be determined.
pub fn scoop_dir(config: &Config) -> Result<PathBuf> {
    if let Some(scoop) = env::var_os("SCOOP").filter(|value| !value.is_empty()) {
        return Ok(PathBuf::from(scoop));
    }

    if let Some(root_path) = config
        .root_path
        .as_ref()
        .filter(|path| !path.as_os_str().is_empty())
    {
        return Ok(root_path.clone());
    }

    dirs::home_dir()
        .map(|home| home.join("scoop"))
        .context("could not determine home directory for Scoop root")
}

/// Returns the global Scoop root directory.
///
/// Resolution order: `SCOOP_GLOBAL` environment variable, `global_path`
/// config, then `%ProgramData%\scoop`.
#[must_use]
pub fn global_dir(config: &Config) -> PathBuf {
    if let Some(dir) = env::var_os("SCOOP_GLOBAL").filter(|value| !value.is_empty()) {
        return PathBuf::from(dir);
    }

    if let Some(dir) = config
        .global_path
        .as_ref()
        .filter(|path| !path.as_os_str().is_empty())
    {
        return dir.clone();
    }

    let base = env::var_os("ProgramData")
        .filter(|value| !value.is_empty())
        .map_or_else(|| PathBuf::from(r"C:\ProgramData"), PathBuf::from);
    base.join("scoop")
}

/// Returns the Scoop buckets directory.
///
/// # Errors
///
/// Returns an error if the Scoop root directory cannot be determined.
pub fn buckets_dir(config: &Config) -> Result<PathBuf> {
    Ok(scoop_dir(config)?.join("buckets"))
}

/// Returns the root directory of a bucket.
///
/// An empty bucket name resolves to `main`, matching Scoop's
/// `Find-BucketDirectory`.
///
/// # Errors
///
/// Returns an error if the Scoop root directory cannot be determined.
pub fn bucket_root(config: &Config, name: &str) -> Result<PathBuf> {
    let name = if name.is_empty() { "main" } else { name };
    Ok(buckets_dir(config)?.join(name))
}

/// Returns the manifest directory of a bucket.
///
/// Returns `<bucket-root>/bucket` when that subdirectory exists, otherwise the
/// bucket root. This matches Scoop's `Find-BucketDirectory` without `-Root`.
///
/// # Errors
///
/// Returns an error if the Scoop root directory cannot be determined.
pub fn bucket_dir(config: &Config, name: &str) -> Result<PathBuf> {
    let root = bucket_root(config, name)?;
    let bucket = root.join("bucket");

    if bucket.is_dir() {
        Ok(bucket)
    } else {
        Ok(root)
    }
}

/// Creates a directory and its parents if they do not exist.
///
/// # Errors
///
/// Returns an error if the directory cannot be created.
pub fn ensure(path: impl AsRef<Path>) -> Result<PathBuf> {
    let path = path.as_ref();
    fs::create_dir_all(path)
        .with_context(|| format!("failed to create directory {}", path.display()))?;
    Ok(path.to_path_buf())
}

/// Replaces the home directory prefix with `~`.
#[must_use]
pub fn friendly_path(path: impl AsRef<Path>) -> PathBuf {
    let path = path.as_ref();
    let Some(home) = dirs::home_dir() else {
        return path.to_path_buf();
    };

    let Ok(relative) = path.strip_prefix(&home) else {
        return path.to_path_buf();
    };

    if relative.as_os_str().is_empty() {
        return PathBuf::from("~");
    }

    Path::new("~").join(relative)
}

/// Recursively counts `*.json` manifest files under a directory.
///
/// # Errors
///
/// Returns an error if a directory or entry cannot be read.
pub fn count_manifests(dir: impl AsRef<Path>) -> Result<usize> {
    let dir = dir.as_ref();
    if !dir.exists() {
        return Ok(0);
    }

    let mut count = 0;
    let mut stack = vec![dir.to_path_buf()];

    while let Some(current) = stack.pop() {
        let entries = match fs::read_dir(&current) {
            Ok(entries) => entries,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => continue,
            Err(err) => {
                return Err(err)
                    .with_context(|| format!("failed to read directory {}", current.display()));
            }
        };

        for entry in entries {
            let entry =
                entry.with_context(|| format!("failed to read entry in {}", current.display()))?;
            let path = entry.path();
            let file_type = entry
                .file_type()
                .with_context(|| format!("failed to read file type for {}", path.display()))?;

            if file_type.is_dir() {
                stack.push(path);
            } else if file_type.is_file()
                && path.extension().is_some_and(|extension| {
                    extension.to_string_lossy().eq_ignore_ascii_case("json")
                })
            {
                count += 1;
            }
        }
    }

    Ok(count)
}

/// Recursively counts `*.json` manifests under `<bucket-root>/bucket`.
///
/// # Errors
///
/// Returns an error if the Scoop root directory cannot be determined or a
/// directory cannot be read.
pub fn count_bucket_manifests(config: &Config, name: &str) -> Result<usize> {
    let root = bucket_root(config, name)?;
    count_manifests(root.join("bucket"))
}
