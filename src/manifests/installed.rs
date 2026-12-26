//! Installed app manifest resolution.

use std::path::Path;

use anyhow::Result;
use serde_json::Value;

use super::find::{
    find_bucket_manifest, find_deprecated_manifest, is_remote_url, read_manifest_file,
};
use crate::apps::install_info::read_install_info;
use crate::apps::version::current_version;
use crate::apps::{InstallScope, version_dir};
use crate::config::Config;

pub struct InstalledLookup {
    pub manifest: Option<Value>,
    pub bucket: Option<String>,
    pub url: Option<String>,
}

pub fn resolve_installed_manifest(config: &Config, app: &str) -> Result<InstalledLookup> {
    let scope = if current_version(config, app, InstallScope::Global)?.is_some() {
        InstallScope::Global
    } else {
        InstallScope::Local
    };
    let Some(version) = current_version(config, app, scope)? else {
        return Ok(InstalledLookup {
            manifest: None,
            bucket: None,
            url: None,
        });
    };

    let Some(info) = read_install_info(config, app, &version, scope)? else {
        return Ok(InstalledLookup {
            manifest: None,
            bucket: None,
            url: None,
        });
    };

    if let Some(bucket) = info.bucket.as_deref().filter(|bucket| !bucket.is_empty()) {
        let manifest = match find_bucket_manifest(config, bucket, app)? {
            Some(manifest) => Some(manifest),
            None => find_deprecated_manifest(config, bucket, app)?,
        };
        return Ok(InstalledLookup {
            manifest,
            bucket: Some(bucket.to_owned()),
            url: None,
        });
    }

    let url = info.url;
    if let Some(url) = url.as_deref() {
        if is_remote_url(url) {
            return Ok(InstalledLookup {
                manifest: None,
                bucket: None,
                url: Some(url.to_owned()),
            });
        }
        if Path::new(url).is_file() {
            let manifest = read_manifest_file(Path::new(url))?;
            return Ok(InstalledLookup {
                manifest: Some(manifest),
                bucket: None,
                url: Some(url.to_owned()),
            });
        }
    }

    let manifest = installed_manifest(config, app, &version, scope)?;
    Ok(InstalledLookup {
        manifest,
        bucket: None,
        url,
    })
}

fn installed_manifest(
    config: &Config,
    app: &str,
    version: &str,
    scope: InstallScope,
) -> Result<Option<Value>> {
    let dir = version_dir(config, app, version, scope)?;
    for file in ["scoop-manifest.json", "manifest.json"] {
        let path = dir.join(file);
        if path.is_file() {
            return Ok(Some(read_manifest_file(&path)?));
        }
    }
    Ok(None)
}
