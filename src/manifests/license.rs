use serde::Deserialize;

/// A software license, either an SPDX identifier or an object with identifier and URL.
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum License {
    Identifier(String),
    Object(LicenseObject),
}

#[derive(Debug, Clone, Deserialize)]
pub struct LicenseObject {
    pub identifier: String,
    pub url: Option<String>,
}
