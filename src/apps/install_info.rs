//! Installed app install info.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use super::{InstallScope, version_dir};
use crate::config::Config;

/// Metadata written when an app version is installed.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct InstallInfo {
    /// Architecture the app was installed for.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub architecture: Option<String>,

    /// Manifest URL for URL or pinned installs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,

    /// Bucket the app was installed from.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bucket: Option<String>,

    /// Whether updates are disabled for the app.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hold: Option<bool>,
}

/// Returns the install info file for an installed app version.
///
/// Checks `scoop-install.json`, falling back to `install.json`.
///
/// # Errors
///
/// Returns an error if the version directory cannot be determined.
pub fn install_info_path(
    config: &Config,
    app: &str,
    version: &str,
    scope: InstallScope,
) -> Result<Option<PathBuf>> {
    Ok(install_info_path_in(&version_dir(
        config, app, version, scope,
    )?))
}

fn install_info_path_in(dir: &Path) -> Option<PathBuf> {
    ["scoop-install.json", "install.json"]
        .into_iter()
        .map(|file| dir.join(file))
        .find(|path| path.is_file())
}

/// Reads install info for an installed app version.
///
/// Reads `scoop-install.json`, falling back to `install.json`. A missing or
/// invalid file returns `None`.
///
/// # Errors
///
/// Returns an error if the version directory cannot be determined or an install
/// info file cannot be read.
pub fn read_install_info(
    config: &Config,
    app: &str,
    version: &str,
    scope: InstallScope,
) -> Result<Option<InstallInfo>> {
    read_install_info_in(&version_dir(config, app, version, scope)?)
}

fn read_install_info_in(dir: &Path) -> Result<Option<InstallInfo>> {
    let Some(path) = install_info_path_in(dir) else {
        return Ok(None);
    };
    read_install_info_file(&path)
}

fn read_install_info_file(path: &Path) -> Result<Option<InstallInfo>> {
    let content = match fs::read_to_string(path) {
        Ok(content) => content,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(err) => {
            return Err(err)
                .with_context(|| format!("failed to read install info {}", path.display()));
        }
    };

    // Scoop treats an invalid install info file as missing.
    Ok(serde_json::from_str::<InstallInfo>(&content).ok())
}

/// Returns the modified time of an install info file.
///
/// # Errors
///
/// Returns an error if the file metadata or modified time cannot be read.
pub fn install_info_modified(path: &Path) -> Result<SystemTime> {
    fs::metadata(path)
        .with_context(|| format!("failed to read metadata for {}", path.display()))?
        .modified()
        .with_context(|| format!("failed to read modified time for {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn reads_scoop_install_json_first() {
        let dir = temp_dir("scoop-install-first");
        fs::write(
            dir.join("scoop-install.json"),
            r#"{"architecture": "64bit", "bucket": "main", "hold": true}"#,
        )
        .expect("write scoop install info");
        fs::write(dir.join("install.json"), r#"{"bucket": "extras"}"#).expect("write install info");

        assert_eq!(
            read_install_info_in(&dir).expect("read install info"),
            Some(InstallInfo {
                architecture: Some("64bit".to_owned()),
                url: None,
                bucket: Some("main".to_owned()),
                hold: Some(true),
            })
        );

        fs::remove_dir_all(&dir).expect("remove temp dir");
    }

    #[test]
    fn falls_back_to_install_json() {
        let dir = temp_dir("install-fallback");
        fs::write(
            dir.join("install.json"),
            r#"{"architecture": "32bit", "url": "https://example.com/app.json"}"#,
        )
        .expect("write install info");

        assert_eq!(
            read_install_info_in(&dir).expect("read install info"),
            Some(InstallInfo {
                architecture: Some("32bit".to_owned()),
                url: Some("https://example.com/app.json".to_owned()),
                bucket: None,
                hold: None,
            })
        );

        fs::remove_dir_all(&dir).expect("remove temp dir");
    }

    #[test]
    fn returns_none_for_missing_or_invalid_install_info() {
        let dir = temp_dir("missing-install");
        assert_eq!(read_install_info_in(&dir).expect("read install info"), None);

        fs::write(dir.join("scoop-install.json"), "{").expect("write invalid install info");
        assert_eq!(read_install_info_in(&dir).expect("read install info"), None);

        fs::remove_dir_all(&dir).expect("remove temp dir");
    }

    #[test]
    fn serializes_only_present_fields() {
        let info = InstallInfo {
            bucket: Some("main".to_owned()),
            ..InstallInfo::default()
        };

        assert_eq!(
            serde_json::to_string(&info).expect("serialize install info"),
            r#"{"bucket":"main"}"#
        );
    }

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "spoon-install-info-test-{}-{name}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }
}
