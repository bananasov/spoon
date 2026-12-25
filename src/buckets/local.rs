use std::fs;

use anyhow::{Context, Result};

use crate::config::Config;
use crate::paths;

use super::known::known_buckets;

pub fn local_buckets(config: &Config) -> Result<Vec<String>> {
    let dir = paths::buckets_dir(config)?;
    let entries = match fs::read_dir(&dir) {
        Ok(entries) => entries,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(err) => {
            return Err(err)
                .with_context(|| format!("failed to read buckets directory {}", dir.display()));
        }
    };

    let mut names = Vec::new();
    for entry in entries {
        let entry = entry.with_context(|| format!("failed to read entry in {}", dir.display()))?;
        let file_type = entry
            .file_type()
            .with_context(|| format!("failed to read file type for {}", entry.path().display()))?;
        if file_type.is_dir() {
            names.push(entry.file_name().to_string_lossy().into_owned());
        }
    }

    names.sort();
    Ok(order_buckets(names))
}

fn order_buckets(mut names: Vec<String>) -> Vec<String> {
    let mut ordered = Vec::with_capacity(names.len());
    for known in known_buckets() {
        if let Some(index) = names
            .iter()
            .position(|name| name.eq_ignore_ascii_case(known))
        {
            ordered.push(names.remove(index));
        }
    }
    ordered.extend(names);
    ordered
}
