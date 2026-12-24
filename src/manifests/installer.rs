use serde::Deserialize;

use super::common::OneOrMany;

/// Instructions for running an installer or uninstaller.
#[derive(Debug, Clone, Deserialize)]
pub struct Installer {
    /// The installer executable file.
    pub file: Option<String>,

    /// Commands to be executed as an installer/uninstaller instead of `file`.
    pub script: Option<OneOrMany<String>>,

    /// Arguments to pass to the installer.
    pub args: Option<OneOrMany<String>>,

    /// Keep the installer after running.
    pub keep: Option<bool>,
}

/// Deprecated MSI installer settings.
#[derive(Debug, Clone, Deserialize)]
pub struct Msi {
    /// The product code GUID for the MSI installer.
    pub code: String,

    /// Try to install without popups and UAC prompts.
    pub silent: Option<bool>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PsModule {
    pub name: String,
}
