//! Manifest file lookup.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde_json::Value;

use crate::apps::sanitary_path;
use crate::buckets::local_buckets;
use crate::config::Config;
use crate::paths;

pub fn find_bucket_manifest(config: &Config, bucket: &str, app: &str) -> Result<Option<Value>> {
    let dir = paths::bucket_dir(config, bucket)?;
    let filename = format!("{}.json", sanitary_path(app));
    let Some(path) = find_file(&dir, &filename)? else {
        return Ok(None);
    };
    Ok(Some(read_manifest_file(&path)?))
}

pub fn find_deprecated_manifest(config: &Config, bucket: &str, app: &str) -> Result<Option<Value>> {
    let dir = paths::bucket_root(config, bucket)?.join("deprecated");
    let filename = format!("{}.json", sanitary_path(app));
    let Some(path) = find_file(&dir, &filename)? else {
        return Ok(None);
    };
    Ok(Some(read_manifest_file(&path)?))
}

pub fn find_app_bucket(config: &Config, app: &str) -> Result<Option<(Value, String)>> {
    for bucket in local_buckets(config)? {
        if let Some(manifest) = find_bucket_manifest(config, &bucket, app)? {
            return Ok(Some((manifest, bucket)));
        }
    }
    Ok(None)
}

pub fn read_manifest_file(path: &Path) -> Result<Value> {
    let content = fs::read_to_string(path)
        .with_context(|| format!("failed to read manifest {}", path.display()))?;
    serde_json::from_str(&content)
        .with_context(|| format!("failed to parse manifest {}", path.display()))
}

pub fn is_remote_url(app: &str) -> bool {
    let lower = app.to_ascii_lowercase();
    lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with("ftp://")
        || lower.starts_with("ftps://")
}

fn find_file(dir: &Path, filename: &str) -> Result<Option<PathBuf>> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(err) => {
            return Err(err).with_context(|| format!("failed to read directory {}", dir.display()));
        }
    };

    for entry in entries {
        let entry = entry.with_context(|| format!("failed to read entry in {}", dir.display()))?;
        let path = entry.path();
        let file_type = entry
            .file_type()
            .with_context(|| format!("failed to read file type for {}", path.display()))?;

        if file_type.is_dir() {
            if let Some(found) = find_file(&path, filename)? {
                return Ok(Some(found));
            }
        } else if file_type.is_file()
            && entry
                .file_name()
                .to_str()
                .is_some_and(|name| name.eq_ignore_ascii_case(filename))
        {
            return Ok(Some(path));
        }
    }

    Ok(None)
}
