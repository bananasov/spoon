use std::fs;
use std::time::SystemTime;

use anyhow::Result;
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

use crate::config::Config;
use crate::git::Git;
use crate::paths;

use super::local::local_buckets;

/// Information about a locally installed bucket.
#[derive(Debug, Clone)]
pub struct BucketInfo {
    pub name: String,
    pub source: String,
    pub updated: Option<String>,
    pub manifests: usize,
}

/// Lists local buckets, ordered with known buckets first.
///
/// # Errors
///
/// Returns an error if the buckets directory cannot be read or bucket metadata
/// cannot be collected.
pub fn list_buckets(config: &Config) -> Result<Vec<BucketInfo>> {
    let git = Git::discover(config).ok();
    let mut buckets = Vec::new();

    for name in local_buckets(config)? {
        let root = paths::bucket_root(config, &name)?;
        let has_git = root.join(".git").exists();

        let source = if has_git {
            git.as_ref()
                .and_then(|git| git.remote_origin_url(&root).ok())
                .unwrap_or_else(|| paths::friendly_path(&root).display().to_string())
        } else {
            paths::friendly_path(&root).display().to_string()
        };

        let updated = if has_git {
            git.as_ref()
                .and_then(|git| git.last_commit_date(&root).ok())
        } else {
            None
        }
        .or_else(|| {
            fs::metadata(root.join("bucket"))
                .and_then(|metadata| metadata.modified())
                .ok()
                .and_then(format_system_time)
        });

        let manifests = paths::count_bucket_manifests(config, &name)?;
        buckets.push(BucketInfo {
            name,
            source,
            updated,
            manifests,
        });
    }

    Ok(buckets)
}

fn format_system_time(time: SystemTime) -> Option<String> {
    OffsetDateTime::from(time).format(&Rfc3339).ok()
}
