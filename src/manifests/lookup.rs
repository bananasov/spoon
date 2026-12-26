//! App manifest lookup.

use std::path::Path;

use anyhow::{Result, bail};
use serde_json::Value;

use super::find::{find_app_bucket, find_bucket_manifest, is_remote_url, read_manifest_file};
use super::installed::resolve_installed_manifest;
use crate::apps::InstallScope;
use crate::apps::version::current_version;
use crate::config::Config;

/// Result of resolving an app manifest.
#[derive(Debug, Clone)]
pub struct ManifestLookup {
    /// App name derived from the request.
    pub app: String,
    /// Parsed manifest, or `None` when no manifest was found.
    pub manifest: Option<Value>,
    /// Bucket the manifest came from, if any.
    pub bucket: Option<String>,
    /// URL or path the manifest came from, if any.
    pub url: Option<String>,
}

/// Resolves an app manifest from a bucket, installed app, or local path.
///
/// # Errors
///
/// Returns an error if a manifest file cannot be read or parsed.
pub fn resolve_manifest(config: &Config, app: &str) -> Result<ManifestLookup> {
    let app = app.trim_start_matches('/');
    if app.is_empty() {
        bail!("<app> missing");
    }

    if is_remote_url(app) {
        return Ok(ManifestLookup {
            app: app_name_from_url(app),
            manifest: None,
            bucket: None,
            url: Some(app.to_owned()),
        });
    }

    if app.starts_with("\\\\") {
        return resolve_path_manifest(app);
    }

    if !app.contains(['/', '\\']) && is_installed(config, app)? {
        let installed = resolve_installed_manifest(config, app)?;
        return Ok(ManifestLookup {
            app: app.to_owned(),
            manifest: installed.manifest,
            bucket: installed.bucket,
            url: installed.url,
        });
    }

    let (app_name, bucket, _version) = parse_app(app);
    if let Some(bucket) = bucket {
        let manifest = find_bucket_manifest(config, &bucket, &app_name)?;
        return Ok(ManifestLookup {
            app: app_name,
            manifest,
            bucket: Some(bucket),
            url: None,
        });
    }

    if let Some((manifest, bucket)) = find_app_bucket(config, &app_name)? {
        return Ok(ManifestLookup {
            app: app_name,
            manifest: Some(manifest),
            bucket: Some(bucket),
            url: None,
        });
    }

    if Path::new(app).is_file() {
        let manifest = read_manifest_file(Path::new(app))?;
        return Ok(ManifestLookup {
            app: app_name_from_url(app),
            manifest: Some(manifest),
            bucket: None,
            url: Some(app.to_owned()),
        });
    }

    let url = if app.contains(['/', '\\'])
        || Path::new(app)
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("json"))
    {
        Some(app.to_owned())
    } else {
        None
    };
    Ok(ManifestLookup {
        app: app_name_from_url(app),
        manifest: None,
        bucket: None,
        url,
    })
}

fn resolve_path_manifest(path: &str) -> Result<ManifestLookup> {
    let path = Path::new(path);
    let manifest = if path.is_file() {
        Some(read_manifest_file(path)?)
    } else {
        None
    };
    let url = path.to_string_lossy().into_owned();

    Ok(ManifestLookup {
        app: app_name_from_url(&url),
        manifest,
        bucket: None,
        url: Some(url),
    })
}

fn is_installed(config: &Config, app: &str) -> Result<bool> {
    Ok(current_version(config, app, InstallScope::Local)?.is_some()
        || current_version(config, app, InstallScope::Global)?.is_some())
}

fn parse_app(app: &str) -> (String, Option<String>, Option<String>) {
    let (bucket, rest) = match app.split_once('/') {
        Some((bucket, rest)) if is_valid_bucket(bucket) => (Some(bucket.to_owned()), rest),
        _ => (None, app),
    };

    let (name, version) = match rest.rsplit_once('@') {
        Some((name, version)) if !name.is_empty() => (name.to_owned(), Some(version.to_owned())),
        _ => (rest.to_owned(), None),
    };

    (name, bucket, version)
}

fn is_valid_bucket(bucket: &str) -> bool {
    !bucket.is_empty()
        && bucket
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.'))
}

fn app_name_from_url(url: &str) -> String {
    let leaf = url.rsplit(['/', '\\']).next().unwrap_or(url);
    if leaf.len() >= 5 && leaf.to_ascii_lowercase().ends_with(".json") {
        leaf[..leaf.len() - 5].to_owned()
    } else {
        leaf.to_owned()
    }
}
