//! App installation paths and discovery.

pub mod architecture;
pub mod deprecated;
pub mod install_info;
pub mod installed;
pub mod list;
pub mod query;
pub mod version;

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, anyhow};

use crate::config::Config;
use crate::paths;

/// Whether an app is installed for the current user or for all users.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallScope {
    /// Installed under the user's Scoop root.
    Local,
    /// Installed under the global Scoop root.
    Global,
}

/// Returns the apps directory for the given installation scope.
///
/// # Errors
///
/// Returns an error if the local Scoop root directory cannot be determined.
pub fn apps_dir(config: &Config, scope: InstallScope) -> Result<PathBuf> {
    let root = match scope {
        InstallScope::Local => paths::scoop_dir(config)?,
        InstallScope::Global => paths::global_dir(config),
    };
    Ok(root.join("apps"))
}

/// Returns the directory for an installed app.
///
/// # Errors
///
/// Returns an error if the apps directory cannot be determined.
pub fn app_dir(config: &Config, app: &str, scope: InstallScope) -> Result<PathBuf> {
    Ok(apps_dir(config, scope)?.join(app))
}

/// Returns the directory for an installed app version.
///
/// # Errors
///
/// Returns an error if the app directory cannot be determined.
pub fn version_dir(
    config: &Config,
    app: &str,
    version: &str,
    scope: InstallScope,
) -> Result<PathBuf> {
    Ok(app_dir(config, app, scope)?.join(version))
}

/// Returns the `current` junction directory for an installed app.
///
/// # Errors
///
/// Returns an error if the app directory cannot be determined.
pub fn current_dir(config: &Config, app: &str, scope: InstallScope) -> Result<PathBuf> {
    Ok(app_dir(config, app, scope)?.join("current"))
}

/// Returns the path to an app's user manifest.
///
/// # Errors
///
/// Returns an error if the Scoop root directory cannot be determined.
pub fn usermanifest(config: &Config, app: &str) -> Result<PathBuf> {
    Ok(paths::scoop_dir(config)?
        .join("workspace")
        .join(format!("{app}.json")))
}

/// Removes characters that are invalid in Windows file names.
#[must_use]
pub fn sanitary_path(name: &str) -> String {
    name.chars()
        .filter(|ch| !matches!(ch, '/' | '\\' | '?' | ':' | '*' | '<' | '>' | '|'))
        .collect()
}

/// Lists installed app directory names for the given installation scope.
///
/// Hidden and system directories are skipped, as is the `scoop` directory.
///
/// # Errors
///
/// Returns an error if the apps directory cannot be read or an app directory
/// name is not valid UTF-8.
pub fn installed_apps(config: &Config, scope: InstallScope) -> Result<Vec<String>> {
    installed_apps_in(&apps_dir(config, scope)?)
}

fn installed_apps_in(dir: &Path) -> Result<Vec<String>> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(err) => {
            return Err(err)
                .with_context(|| format!("failed to read apps directory {}", dir.display()));
        }
    };

    let mut apps = Vec::new();
    for entry in entries {
        let entry = entry.with_context(|| format!("failed to read entry in {}", dir.display()))?;
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }

        let metadata = fs::metadata(&path)
            .with_context(|| format!("failed to read metadata for {}", path.display()))?;
        if is_hidden(&metadata) {
            continue;
        }

        let name = entry.file_name().into_string().map_err(|name| {
            anyhow!(
                "app directory name is not valid UTF-8: {}",
                name.to_string_lossy()
            )
        })?;
        if name.eq_ignore_ascii_case("scoop") {
            continue;
        }

        apps.push(name);
    }

    apps.sort_by_cached_key(|name| name.to_lowercase());
    Ok(apps)
}

#[cfg(windows)]
fn is_hidden(metadata: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;

    const FILE_ATTRIBUTE_HIDDEN: u32 = 0x2;
    const FILE_ATTRIBUTE_SYSTEM: u32 = 0x4;

    metadata.file_attributes() & (FILE_ATTRIBUTE_HIDDEN | FILE_ATTRIBUTE_SYSTEM) != 0
}

#[cfg(not(windows))]
fn is_hidden(_metadata: &fs::Metadata) -> bool {
    false
}
