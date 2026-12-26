use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

pub mod path;

pub use path::{config_dir, config_file, portable_config_file};

/// Scoop configuration loaded from `config.json`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Config {
    #[serde(skip)]
    path: PathBuf,

    /// Use SQLite database for caching.
    #[serde(default)]
    pub use_sqlite_cache: bool,

    /// Proxy configuration.
    #[serde(default)]
    pub proxy: Option<String>,

    /// Path to the Scoop root directory.
    #[serde(default)]
    pub root_path: Option<PathBuf>,

    /// Path to the Scoop root directory for global apps.
    #[serde(default)]
    pub global_path: Option<PathBuf>,

    /// Path to the download cache directory.
    #[serde(default)]
    pub cache_path: Option<PathBuf>,

    /// Skip the `current` junction and resolve versions from version directories.
    #[serde(default)]
    pub no_junction: bool,

    /// Default architecture used when installing apps.
    #[serde(default)]
    pub default_architecture: Option<String>,

    /// Style passed to `bat` when printing manifests.
    #[serde(default)]
    pub cat_style: Option<String>,

    /// Unknown configuration options preserved when loading and saving.
    #[serde(flatten)]
    extra: Map<String, Value>,
}

impl Config {
    /// Loads the config from the default Scoop config path.
    ///
    /// # Errors
    ///
    /// Returns an error if the config path cannot be determined or the file cannot be read or parsed.
    pub fn load() -> Result<Self> {
        let path = config_file()?;
        Self::load_from(path)
    }

    /// Loads the config from a specific path. A missing file is treated as an empty config.
    ///
    /// # Errors
    ///
    /// Returns an error if the file cannot be read or does not contain a JSON object.
    pub fn load_from(path: impl Into<PathBuf>) -> Result<Self> {
        let path = path.into();
        let content = match fs::read_to_string(&path) {
            Ok(content) => content,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                return Ok(Self {
                    path,
                    ..Self::default()
                });
            }
            Err(err) => {
                return Err(err)
                    .with_context(|| format!("failed to read config file {}", path.display()));
            }
        };

        if content.trim().is_empty() {
            return Ok(Self {
                path,
                ..Self::default()
            });
        }

        let mut config: Self = serde_json::from_str::<Option<Self>>(&content)
            .with_context(|| format!("failed to parse config file {}", path.display()))?
            .unwrap_or_default();
        config.path = path;
        Ok(config)
    }

    /// Returns the path this config was loaded from.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Saves the config to disk, creating parent directories if needed.
    ///
    /// # Errors
    ///
    /// Returns an error if the config cannot be serialized or written.
    pub fn save(&self) -> Result<()> {
        if let Some(parent) = self
            .path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
        {
            fs::create_dir_all(parent).with_context(|| {
                format!("failed to create config directory {}", parent.display())
            })?;
        }

        let mut content =
            serde_json::to_string_pretty(self).context("failed to serialize config")?;
        content.push('\n');

        let tmp = self
            .path
            .with_extension(format!("json.{}.tmp", std::process::id()));
        fs::write(&tmp, content)
            .with_context(|| format!("failed to write temp config file {}", tmp.display()))?;

        if let Err(err) = fs::rename(&tmp, &self.path) {
            let _ = fs::remove_file(&tmp);

            return Err(err)
                .with_context(|| format!("failed to replace config file {}", self.path.display()));
        }

        Ok(())
    }
}
