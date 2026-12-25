//! Default architecture resolution.

use std::env;

use crate::config::Config;

/// Resolved default architecture and any configuration warning.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DefaultArchitecture {
    /// Normalized architecture name.
    pub architecture: String,
    /// Warning produced when the configured value was invalid.
    pub warning: Option<String>,
}

impl DefaultArchitecture {
    /// Returns whether an installed architecture differs from the default.
    #[must_use]
    pub fn differs_from(&self, installed: Option<&str>) -> bool {
        installed.is_some_and(|installed| {
            !installed.is_empty() && !installed.eq_ignore_ascii_case(&self.architecture)
        })
    }
}

/// Resolves the default architecture from config or the host system.
///
/// Configured values are normalized to `64bit`, `32bit`, or `arm64`. Invalid
/// values fall back to the system architecture and produce a warning.
#[must_use]
pub fn default_architecture(config: &Config) -> DefaultArchitecture {
    let Some(configured) = config.default_architecture.as_deref() else {
        return DefaultArchitecture {
            architecture: system_architecture().to_owned(),
            warning: None,
        };
    };

    normalize_architecture(configured).map_or_else(
        || DefaultArchitecture {
            architecture: system_architecture().to_owned(),
            warning: Some(
                "Invalid default architecture configured. Determining default system architecture"
                    .to_owned(),
            ),
        },
        |architecture| DefaultArchitecture {
            architecture: architecture.to_owned(),
            warning: None,
        },
    )
}

fn normalize_architecture(value: &str) -> Option<&'static str> {
    match value.to_ascii_lowercase().as_str() {
        "64bit" | "64" | "x64" | "amd64" | "x86_64" | "x86-64" => Some("64bit"),
        "32bit" | "32" | "x86" | "i386" | "386" | "i686" => Some("32bit"),
        "arm64" | "arm" | "aarch64" => Some("arm64"),
        _ => None,
    }
}

fn system_architecture() -> &'static str {
    if is_arm64_os() {
        "arm64"
    } else if is_64_bit_os() {
        "64bit"
    } else {
        "32bit"
    }
}

fn is_arm64_os() -> bool {
    if cfg!(target_arch = "aarch64") {
        return true;
    }

    env::var_os("PROCESSOR_ARCHITEW6432")
        .into_iter()
        .chain(env::var_os("PROCESSOR_ARCHITECTURE"))
        .any(|value| value.to_string_lossy().eq_ignore_ascii_case("ARM64"))
}

fn is_64_bit_os() -> bool {
    if cfg!(target_pointer_width = "64") {
        return true;
    }

    env::var_os("PROCESSOR_ARCHITEW6432").is_some_and(|value| !value.is_empty())
        || env::var_os("PROCESSOR_ARCHITECTURE")
            .is_some_and(|value| !value.to_string_lossy().eq_ignore_ascii_case("x86"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    #[test]
    fn normalizes_architecture_aliases() {
        for alias in ["64bit", "64", "x64", "amd64", "x86_64", "x86-64", "X64"] {
            assert_eq!(
                normalize_architecture(alias),
                Some("64bit"),
                "alias {alias}"
            );
        }
        for alias in ["32bit", "32", "x86", "i386", "386", "i686", "X86"] {
            assert_eq!(
                normalize_architecture(alias),
                Some("32bit"),
                "alias {alias}"
            );
        }
        for alias in ["arm64", "arm", "aarch64", "ARM64"] {
            assert_eq!(
                normalize_architecture(alias),
                Some("arm64"),
                "alias {alias}"
            );
        }
        assert_eq!(normalize_architecture("bogus"), None);
    }

    #[test]
    fn uses_configured_architecture() {
        let dir = temp_dir("configured");
        let config = load_config(&dir, r#"{"default_architecture": "x64"}"#);

        assert_eq!(
            default_architecture(&config),
            DefaultArchitecture {
                architecture: "64bit".to_owned(),
                warning: None,
            }
        );

        fs::remove_dir_all(&dir).expect("remove temp dir");
    }

    #[test]
    fn falls_back_for_invalid_architecture() {
        let dir = temp_dir("invalid");
        let config = load_config(&dir, r#"{"default_architecture": "bogus"}"#);
        let resolved = default_architecture(&config);

        assert_eq!(resolved.architecture, system_architecture());
        assert_eq!(
            resolved.warning.as_deref(),
            Some(
                "Invalid default architecture configured. Determining default system architecture"
            )
        );

        fs::remove_dir_all(&dir).expect("remove temp dir");
    }

    #[test]
    fn uses_system_architecture_when_unset() {
        let resolved = default_architecture(&Config::default());

        assert_eq!(resolved.architecture, system_architecture());
        assert_eq!(resolved.warning, None);
    }

    #[test]
    fn compares_installed_architecture() {
        let resolved = DefaultArchitecture {
            architecture: "64bit".to_owned(),
            warning: None,
        };

        assert!(!resolved.differs_from(None));
        assert!(!resolved.differs_from(Some("")));
        assert!(!resolved.differs_from(Some("64bit")));
        assert!(!resolved.differs_from(Some("64BIT")));
        assert!(resolved.differs_from(Some("32bit")));
    }

    fn load_config(dir: &std::path::Path, content: &str) -> Config {
        let path = dir.join("config.json");
        fs::write(&path, content).expect("write config");
        Config::load_from(path).expect("load config")
    }

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "spoon-architecture-test-{}-{name}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }
}
