use std::collections::HashMap;

use serde::Deserialize;

use super::common::{OneOrMany, StringOrArrayOrNestedArray};
use super::installer::{Installer, PsModule};
use super::license::License;

/// Automatic update configuration.
#[derive(Debug, Clone, Deserialize)]
pub struct Autoupdate {
    pub architecture: Option<AutoupdateArchitecture>,
    pub bin: Option<StringOrArrayOrNestedArray>,
    pub env_add_path: Option<OneOrMany<String>>,
    pub env_set: Option<HashMap<String, String>>,
    pub extract_dir: Option<OneOrMany<String>>,
    pub hash: Option<OneOrMany<HashExtraction>>,
    pub installer: Option<Installer>,
    pub license: Option<License>,
    pub notes: Option<OneOrMany<String>>,
    pub persist: Option<StringOrArrayOrNestedArray>,
    pub psmodule: Option<PsModule>,
    pub shortcuts: Option<Vec<Vec<String>>>,
    pub url: Option<OneOrMany<String>>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AutoupdateArchitecture {
    #[serde(rename = "32bit")]
    pub x86: Option<AutoupdateArch>,

    #[serde(rename = "64bit")]
    pub x64: Option<AutoupdateArch>,

    #[serde(rename = "arm64")]
    pub arm64: Option<AutoupdateArch>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AutoupdateArch {
    pub bin: Option<StringOrArrayOrNestedArray>,
    pub env_add_path: Option<OneOrMany<String>>,
    pub env_set: Option<HashMap<String, String>>,
    pub extract_dir: Option<OneOrMany<String>>,
    pub hash: Option<OneOrMany<HashExtraction>>,
    pub installer: Option<Installer>,
    pub shortcuts: Option<Vec<Vec<String>>>,
    pub url: Option<OneOrMany<String>>,
}

/// Instructions for extracting a hash from a remote source.
#[derive(Debug, Clone, Deserialize)]
pub struct HashExtraction {
    pub find: Option<String>,
    pub regex: Option<String>,
    pub jp: Option<String>,
    pub jsonpath: Option<String>,
    pub xpath: Option<String>,
    pub mode: Option<HashMode>,
    #[serde(rename = "type")]
    pub hash_type: Option<HashType>,
    pub url: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HashMode {
    Github,
    Download,
    Extract,
    Json,
    Xpath,
    Rdf,
    Metalink,
    Fosshub,
    Sourceforge,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HashType {
    Md5,
    Sha1,
    Sha256,
    Sha512,
}
