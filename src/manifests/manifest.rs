use std::collections::HashMap;

use serde::Deserialize;

use super::architecture::Architecture;
use super::autoupdate::Autoupdate;
use super::checkver::Checkver;
use super::common::{OneOrMany, StringOrArrayOrNestedArray};
use super::installer::{Installer, Msi, PsModule};
use super::license::License;

/// A Scoop app manifest.
#[derive(Debug, Clone, Deserialize)]
pub struct Manifest {
    #[serde(rename = "$schema")]
    pub schema: Option<String>,

    /// Deprecated comment field. Use `##` instead.
    #[serde(rename = "_comment")]
    pub deprecated_comment: Option<OneOrMany<String>>,

    /// A comment.
    #[serde(rename = "##")]
    pub comment: Option<OneOrMany<String>>,

    /// The version of the app that this manifest installs.
    pub version: String,

    /// A one line string containing a short description of the program.
    pub description: Option<String>,

    /// The home page for the program.
    pub homepage: Option<String>,

    /// The software license for the program.
    pub license: Option<License>,

    /// Architecture-specific instructions.
    pub architecture: Option<Architecture>,

    /// Definition of how the manifest can be updated automatically.
    pub autoupdate: Option<Autoupdate>,

    /// Programs (executables or scripts) to make available on the user's path.
    pub bin: Option<StringOrArrayOrNestedArray>,

    /// App maintainers and developers can use the bin/checkver tool to check for
    /// updated versions of apps.
    pub checkver: Option<Checkver>,

    /// Undocumented property.
    pub cookie: Option<HashMap<String, serde_json::Value>>,

    /// Runtime dependencies for the app which will be installed automatically.
    pub depends: Option<OneOrMany<String>>,

    /// Add this directory to the user's path (or system path if `--global` is used).
    pub env_add_path: Option<OneOrMany<String>>,

    /// Sets one or more environment variables for the user (or system if `--global` is used).
    pub env_set: Option<HashMap<String, String>>,

    /// If `url` points to a compressed file, Scoop will extract just the directory specified from it.
    pub extract_dir: Option<OneOrMany<String>>,

    /// If `url` points to a compressed file, Scoop will extract all content to the directory specified.
    pub extract_to: Option<OneOrMany<String>>,

    /// A file hash for each URL in `url`.
    pub hash: Option<OneOrMany<String>>,

    /// Set to `true` if the installer is InnoSetup based.
    pub innosetup: Option<bool>,

    /// Instructions for running a non-MSI installer.
    pub installer: Option<Installer>,

    /// Deprecated MSI installer settings.
    pub msi: Option<Msi>,

    /// A message to be displayed after installing the app.
    pub notes: Option<OneOrMany<String>>,

    /// Directories and files to persist inside the data directory for the app.
    pub persist: Option<StringOrArrayOrNestedArray>,

    /// Commands to be executed after an application is installed.
    pub post_install: Option<OneOrMany<String>>,

    /// Commands to be executed after an application is uninstalled.
    pub post_uninstall: Option<OneOrMany<String>>,

    /// Commands to be executed before an application is installed.
    pub pre_install: Option<OneOrMany<String>>,

    /// Commands to be executed before an application is uninstalled.
    pub pre_uninstall: Option<OneOrMany<String>>,

    /// Install as a PowerShell module in `~/scoop/modules`.
    pub psmodule: Option<PsModule>,

    /// Shortcut values to make available in the start menu.
    pub shortcuts: Option<Vec<Vec<String>>>,

    /// Display a message suggesting optional apps that provide complementary features.
    pub suggest: Option<HashMap<String, OneOrMany<String>>>,

    /// Same options as `installer`, but the file/script is run to uninstall the application.
    pub uninstaller: Option<Installer>,

    /// The URL or URLs of files to download.
    pub url: Option<OneOrMany<String>>,
}
