//! Installed app version resolution.

use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use serde::Deserialize;

use super::installed::installed_versions;
use super::{InstallScope, app_dir};
use crate::config::Config;

/// Resolves the current version of an installed app.
///
/// Reads the `current` manifest unless `no_junction` is enabled, then falls
/// back to the newest version directory with install info.
///
/// # Errors
///
/// Returns an error if the app directory or manifest cannot be read.
pub fn current_version(config: &Config, app: &str, scope: InstallScope) -> Result<Option<String>> {
    let app_path = app_dir(config, app, scope)?;
    let current = app_path.join("current");

    if !config.no_junction
        && let Some(version) = current_manifest_version_in(&current)?
    {
        if version == "nightly" {
            if let Some(target) = current_junction_version_in(&current)? {
                return Ok(Some(target));
            }
        } else {
            return Ok(Some(version));
        }
    }

    Ok(installed_versions(config, app, scope)?.pop())
}

#[derive(Deserialize)]
struct VersionManifest {
    version: Option<String>,
}

fn current_manifest_version_in(current: &Path) -> Result<Option<String>> {
    for file in ["scoop-manifest.json", "manifest.json"] {
        let path = current.join(file);
        let content = match fs::read_to_string(&path) {
            Ok(content) => content,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => continue,
            Err(err) => {
                return Err(err)
                    .with_context(|| format!("failed to read manifest {}", path.display()));
            }
        };

        // Scoop warns and falls back when the manifest cannot be parsed.
        let Ok(manifest) = serde_json::from_str::<VersionManifest>(&content) else {
            return Ok(None);
        };
        return Ok(manifest.version);
    }

    Ok(None)
}

fn current_junction_version_in(current: &Path) -> Result<Option<String>> {
    let metadata = match fs::symlink_metadata(current) {
        Ok(metadata) => metadata,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(err) => {
            return Err(err)
                .with_context(|| format!("failed to read metadata for {}", current.display()));
        }
    };
    if !metadata.file_type().is_symlink() {
        return Ok(None);
    }

    let target = fs::read_link(current)
        .with_context(|| format!("failed to read current junction {}", current.display()))?;

    Ok(target
        .file_name()
        .and_then(|name| name.to_str())
        .map(str::to_owned))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn current_manifest_version_reads_scoop_manifest_first() {
        let dir = temp_dir("manifest-first");
        let current = dir.join("current");
        fs::create_dir_all(&current).expect("create current");
        fs::write(
            current.join("scoop-manifest.json"),
            r#"{"version": "1.2.3"}"#,
        )
        .expect("write scoop manifest");
        fs::write(current.join("manifest.json"), r#"{"version": "9.9.9"}"#)
            .expect("write manifest");

        assert_eq!(
            current_manifest_version_in(&current).expect("read version"),
            Some("1.2.3".to_owned())
        );

        fs::remove_dir_all(&dir).expect("remove temp dir");
    }

    #[test]
    fn current_manifest_version_falls_back_to_manifest_json() {
        let dir = temp_dir("manifest-fallback");
        let current = dir.join("current");
        fs::create_dir_all(&current).expect("create current");
        fs::write(current.join("manifest.json"), r#"{"version": "4.5.6"}"#)
            .expect("write manifest");

        assert_eq!(
            current_manifest_version_in(&current).expect("read version"),
            Some("4.5.6".to_owned())
        );

        fs::remove_dir_all(&dir).expect("remove temp dir");
    }

    #[test]
    fn current_manifest_version_returns_none_for_invalid_json() {
        let dir = temp_dir("manifest-invalid");
        let current = dir.join("current");
        fs::create_dir_all(&current).expect("create current");
        fs::write(current.join("scoop-manifest.json"), "{").expect("write manifest");

        assert_eq!(
            current_manifest_version_in(&current).expect("read version"),
            None
        );

        fs::remove_dir_all(&dir).expect("remove temp dir");
    }

    #[test]
    fn current_junction_version_returns_none_for_regular_directory() {
        let dir = temp_dir("regular-current");
        let current = dir.join("current");
        fs::create_dir_all(&current).expect("create current");

        assert_eq!(
            current_junction_version_in(&current).expect("read junction"),
            None
        );

        fs::remove_dir_all(&dir).expect("remove temp dir");
    }

    fn temp_dir(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("spoon-version-test-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }
}
