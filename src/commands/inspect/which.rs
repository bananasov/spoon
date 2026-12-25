use std::env;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::Result;

use crate::args::inspect::which::WhichArgs;
use crate::commands::Command;
use crate::config::Config;
use crate::context::Context;
use crate::paths;

mod shim;

impl Command for WhichArgs {
    fn run(self, ctx: &mut Context) -> Result<ExitCode> {
        let Some(path) = locate(&self.command, &ctx.config) else {
            ctx.output.warn(format!(
                "'{}' not found, not a scoop shim, or a broken shim.",
                self.command
            ));
            return Ok(ExitCode::from(2));
        };

        ctx.output.print(paths::friendly_path(path).display());
        Ok(ExitCode::SUCCESS)
    }
}

/// Resolves a command name to the path it ultimately points at.
fn locate(command: &str, config: &Config) -> Option<PathBuf> {
    let path = find_command(command)?;

    let user_shims = paths::scoop_dir(config)
        .ok()
        .and_then(|dir| std::path::absolute(dir.join("shims")).ok());
    let global_shims = std::path::absolute(global_dir(config).join("shims")).ok();

    if user_shims
        .as_deref()
        .is_some_and(|shims| is_alias(&path, shims))
    {
        return Some(path);
    }

    let is_shim = [user_shims.as_deref(), global_shims.as_deref()]
        .into_iter()
        .flatten()
        .any(|shims| is_under(&path, shims));

    if is_shim {
        return shim::resolve_shim(&path);
    }

    Some(path)
}

/// Finds a command on `PATH`, including PowerShell shims that `which` skips.
fn find_command(command: &str) -> Option<PathBuf> {
    if let Ok(path) = which::which(command) {
        return Some(path);
    }

    // `.PS1` is not in `PATHEXT` by default, so `which` misses PowerShell
    // aliases and script-only shims.
    if Path::new(command).extension().is_none()
        && let Ok(path) = which::which(format!("{command}.ps1"))
    {
        return Some(path);
    }

    None
}

/// Returns the global Scoop root directory.
fn global_dir(config: &Config) -> PathBuf {
    if let Some(dir) = env::var_os("SCOOP_GLOBAL").filter(|value| !value.is_empty()) {
        return PathBuf::from(dir);
    }

    if let Some(dir) = config
        .global_path
        .as_ref()
        .filter(|path| !path.as_os_str().is_empty())
    {
        return dir.clone();
    }

    let base = env::var_os("ProgramData")
        .filter(|value| !value.is_empty())
        .map_or_else(|| PathBuf::from(r"C:\ProgramData"), PathBuf::from);
    base.join("scoop")
}

/// Returns whether `path` is a Scoop PowerShell alias.
fn is_alias(path: &Path, user_shims: &Path) -> bool {
    if !is_under(path, user_shims) {
        return false;
    }

    let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
        return false;
    };

    name.get(..6)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case("scoop-"))
        && path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("ps1"))
}

/// Returns whether `path` is `dir` or lives under it, ignoring case.
fn is_under(path: &Path, dir: &Path) -> bool {
    let mut path_components = path.components();

    dir.components().all(|dir_component| {
        path_components.next().is_some_and(|path_component| {
            path_component.as_os_str().to_string_lossy().to_lowercase()
                == dir_component.as_os_str().to_string_lossy().to_lowercase()
        })
    })
}
