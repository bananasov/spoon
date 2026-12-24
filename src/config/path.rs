use std::env;
use std::path::PathBuf;

use anyhow::{Context, Result};

/// Returns Scoop's config directory
#[must_use]
pub fn config_dir() -> Option<PathBuf> {
    dirs::config_local_dir().map(|dir| dir.join("scoop"))
}

/// Returns the path to Scoop's config file.
///
/// A portable config at `<scoop-root>/config.json` takes precedence when Spoon
/// is running from `<scoop-root>/apps/scoop/current`.
///
/// # Errors
///
/// Returns an error if the portable config cannot be checked or the config directory cannot be determined.
pub fn config_file() -> Result<PathBuf> {
    if let Some(portable) = portable_config_file()
        && portable
            .try_exists()
            .context("failed to check portable config")?
    {
        return Ok(portable);
    }

    config_dir()
        .map(|dir| dir.join("config.json"))
        .context("could not determine Scoop config path")
}

/// Returns the portable config path when the executable is under
/// `<scoop-root>/apps/scoop/current`.
#[must_use]
pub fn portable_config_file() -> Option<PathBuf> {
    let exe = env::current_exe().ok()?;

    for ancestor in exe.ancestors() {
        let Some(name) = ancestor.file_name() else {
            continue;
        };
        if !name.to_string_lossy().eq_ignore_ascii_case("current") {
            continue;
        }

        let Some(scoop) = ancestor.parent() else {
            continue;
        };
        let Some(apps) = scoop.parent() else {
            continue;
        };

        let is_scoop = scoop
            .file_name()
            .is_some_and(|name| name.to_string_lossy().eq_ignore_ascii_case("scoop"));
        let is_apps = apps
            .file_name()
            .is_some_and(|name| name.to_string_lossy().eq_ignore_ascii_case("apps"));

        if is_scoop
            && is_apps
            && let Some(root) = apps.parent()
        {
            return Some(root.join("config.json"));
        }
    }

    None
}
