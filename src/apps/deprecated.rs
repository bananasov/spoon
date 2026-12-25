//! Deprecated package detection.

use std::fs;
use std::path::Path;

use anyhow::{Context, Result};

use super::sanitary_path;
use crate::config::Config;
use crate::paths;

/// Returns whether an app is listed under its bucket's `deprecated` directory.
///
/// An empty or missing bucket name resolves to `main`, matching Scoop's
/// `Find-BucketDirectory`.
///
/// # Errors
///
/// Returns an error if the bucket root cannot be determined or the deprecated
/// directory cannot be read.
pub fn is_deprecated(config: &Config, app: &str, bucket: Option<&str>) -> Result<bool> {
    let root = paths::bucket_root(config, bucket.unwrap_or_default())?;
    is_deprecated_in(&root, app)
}

fn is_deprecated_in(bucket_root: &Path, app: &str) -> Result<bool> {
    let deprecated_dir = bucket_root.join("deprecated");
    let filename = format!("{}.json", sanitary_path(app));
    contains_file(&deprecated_dir, &filename)
}

fn contains_file(dir: &Path, filename: &str) -> Result<bool> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(false),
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
            if contains_file(&path, filename)? {
                return Ok(true);
            }
        } else if file_type.is_file()
            && entry
                .file_name()
                .to_str()
                .is_some_and(|name| name.eq_ignore_ascii_case(filename))
        {
            return Ok(true);
        }
    }

    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn finds_deprecated_manifest_recursively() {
        let dir = temp_dir("deprecated-recursive");
        let bucket = dir.join("bucket");
        let nested = bucket.join("deprecated").join("nested");
        fs::create_dir_all(&nested).expect("create deprecated dir");
        fs::write(nested.join("foo.json"), "{}").expect("write deprecated manifest");

        assert!(is_deprecated_in(&bucket, "foo").expect("check deprecated"));
        assert!(!is_deprecated_in(&bucket, "bar").expect("check deprecated"));

        fs::remove_dir_all(&dir).expect("remove temp dir");
    }

    #[test]
    fn matches_deprecated_manifest_case_insensitively() {
        let dir = temp_dir("deprecated-case");
        let bucket = dir.join("bucket");
        let deprecated = bucket.join("deprecated");
        fs::create_dir_all(&deprecated).expect("create deprecated dir");
        fs::write(deprecated.join("Foo.json"), "{}").expect("write deprecated manifest");

        assert!(is_deprecated_in(&bucket, "foo").expect("check deprecated"));

        fs::remove_dir_all(&dir).expect("remove temp dir");
    }

    #[test]
    fn sanitizes_app_name_when_looking_up_deprecated_manifest() {
        let dir = temp_dir("deprecated-sanitized");
        let bucket = dir.join("bucket");
        let deprecated = bucket.join("deprecated");
        fs::create_dir_all(&deprecated).expect("create deprecated dir");
        fs::write(deprecated.join("ab.json"), "{}").expect("write deprecated manifest");

        assert!(is_deprecated_in(&bucket, "a/b").expect("check deprecated"));

        fs::remove_dir_all(&dir).expect("remove temp dir");
    }

    #[test]
    fn returns_false_when_deprecated_directory_is_missing() {
        let dir = temp_dir("deprecated-missing");
        let bucket = dir.join("bucket");
        fs::create_dir_all(&bucket).expect("create bucket dir");

        assert!(!is_deprecated_in(&bucket, "foo").expect("check deprecated"));

        fs::remove_dir_all(&dir).expect("remove temp dir");
    }

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "spoon-deprecated-test-{}-{name}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }
}
