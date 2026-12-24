use std::collections::HashMap;

use serde::Deserialize;

use super::checkver::Checkver;
use super::common::{OneOrMany, StringOrArrayOrNestedArray};
use super::installer::{Installer, Msi};

/// Architecture-specific manifest instructions.
#[derive(Debug, Clone, Deserialize)]
pub struct Architecture {
    #[serde(rename = "32bit")]
    pub x86: Option<ArchitectureSpec>,

    #[serde(rename = "64bit")]
    pub x64: Option<ArchitectureSpec>,

    #[serde(rename = "arm64")]
    pub arm64: Option<ArchitectureSpec>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ArchitectureSpec {
    pub bin: Option<StringOrArrayOrNestedArray>,
    pub checkver: Option<Checkver>,
    pub env_add_path: Option<OneOrMany<String>>,
    pub env_set: Option<HashMap<String, String>>,
    pub extract_dir: Option<OneOrMany<String>>,
    pub hash: Option<OneOrMany<String>>,
    pub installer: Option<Installer>,
    pub msi: Option<Msi>,
    pub post_install: Option<OneOrMany<String>>,
    pub post_uninstall: Option<OneOrMany<String>>,
    pub pre_install: Option<OneOrMany<String>>,
    pub pre_uninstall: Option<OneOrMany<String>>,
    pub shortcuts: Option<Vec<Vec<String>>>,
    pub uninstaller: Option<Installer>,
    pub url: Option<OneOrMany<String>>,
}
