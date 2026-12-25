//! Installed app version discovery.

use std::fs;
use std::path::Path;
use std::time::SystemTime;

use anyhow::{Context, Result, anyhow};

use super::{InstallScope, app_dir};
use crate::config::Config;

/// Lists installed versions of an app, oldest first.
///
/// Versions are ordered by the modified time of their install info file. The
/// `current` directory and `_*.old*` directories are excluded.
///
/// # Errors
///
/// Returns an error if the app directory cannot be read.
pub fn installed_versions(config: &Config, app: &str, scope: InstallScope) -> Result<Vec<String>> {
    installed_versions_in(&app_dir(config, app, scope)?)
}

pub(super) fn installed_versions_in(app_path: &Path) -> Result<Vec<String>> {
    let entries = match fs::read_dir(app_path) {
        Ok(entries) => entries,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(err) => {
            return Err(err)
                .with_context(|| format!("failed to read app directory {}", app_path.display()));
        }
    };

    let mut versions = Vec::new();
    for entry in entries {
        let entry =
            entry.with_context(|| format!("failed to read entry in {}", app_path.display()))?;
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }

        let name = entry.file_name().into_string().map_err(|name| {
            anyhow!(
                "version directory name is not valid UTF-8: {}",
                name.to_string_lossy()
            )
        })?;
        if is_current_or_old(&name) {
            continue;
        }

        let Some(modified) = install_info_modified(&path)? else {
            continue;
        };
        versions.push((modified, name));
    }

    versions.sort_by_cached_key(|(modified, name)| (*modified, name.to_lowercase()));
    Ok(versions.into_iter().map(|(_, name)| name).collect())
}

fn install_info_modified(dir: &Path) -> Result<Option<SystemTime>> {
    let mut modified: Option<SystemTime> = None;

    for file in ["scoop-install.json", "install.json"] {
        let path = dir.join(file);
        let metadata = match fs::metadata(&path) {
            Ok(metadata) => metadata,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => continue,
            Err(err) => {
                return Err(err)
                    .with_context(|| format!("failed to read metadata for {}", path.display()));
            }
        };
        if !metadata.is_file() {
            continue;
        }

        let time = metadata
            .modified()
            .with_context(|| format!("failed to read modified time for {}", path.display()))?;
        modified = Some(modified.map_or(time, |current| current.min(time)));
    }

    Ok(modified)
}

fn is_current_or_old(name: &str) -> bool {
    name.eq_ignore_ascii_case("current")
        || (name.starts_with('_') && name.to_ascii_lowercase().contains(".old"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::thread::sleep;
    use std::time::Duration;

    #[test]
    fn installed_versions_sorts_by_install_info_time() {
        let dir = temp_dir("installed-versions");
        let app = dir.join("app");
        fs::create_dir_all(app.join("2.0")).expect("create 2.0");
        fs::create_dir_all(app.join("1.0")).expect("create 1.0");
        fs::create_dir_all(app.join("current")).expect("create current");
        fs::create_dir_all(app.join("_1.0.old")).expect("create old");
        fs::create_dir_all(app.join("3.0")).expect("create 3.0");

        fs::write(app.join("2.0").join("install.json"), "{}").expect("write 2.0 info");
        sleep(Duration::from_millis(20));
        fs::write(app.join("1.0").join("scoop-install.json"), "{}").expect("write 1.0 info");
        fs::write(app.join("current").join("install.json"), "{}").expect("write current info");
        fs::write(app.join("_1.0.old").join("install.json"), "{}").expect("write old info");

        assert_eq!(
            installed_versions_in(&app).expect("list versions"),
            vec!["2.0".to_owned(), "1.0".to_owned()]
        );

        fs::remove_dir_all(&dir).expect("remove temp dir");
    }

    #[test]
    fn installed_versions_returns_empty_for_missing_app() {
        let dir = temp_dir("missing-app");
        let app = dir.join("missing");

        assert_eq!(
            installed_versions_in(&app).expect("list versions"),
            Vec::<String>::new()
        );

        fs::remove_dir_all(&dir).expect("remove temp dir");
    }

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "spoon-installed-test-{}-{name}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }
}
