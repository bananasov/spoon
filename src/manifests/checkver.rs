use serde::Deserialize;

use super::common::OneOrMany;

/// Version checking configuration.
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum Checkver {
    Regex(String),
    Config(CheckverConfig),
}

#[derive(Debug, Clone, Deserialize)]
pub struct CheckverConfig {
    pub github: Option<String>,
    pub re: Option<String>,
    pub regex: Option<String>,
    pub url: Option<String>,
    pub jp: Option<String>,
    pub jsonpath: Option<String>,
    pub xpath: Option<String>,
    pub reverse: Option<bool>,
    pub replace: Option<String>,
    pub useragent: Option<String>,
    pub script: Option<OneOrMany<String>>,
    pub sourceforge: Option<Sourceforge>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum Sourceforge {
    Project(String),
    Config(SourceforgeConfig),
}

#[derive(Debug, Clone, Deserialize)]
pub struct SourceforgeConfig {
    pub project: Option<String>,
    pub path: Option<String>,
}
