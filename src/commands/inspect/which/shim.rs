use std::fs;
use std::path::{Path, PathBuf};

/// Resolves a Scoop shim to the executable or script it targets.
pub(super) fn resolve_shim(path: &Path) -> Option<PathBuf> {
    let shim_path = if path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("exe"))
    {
        path.with_extension("shim")
    } else {
        path.to_path_buf()
    };

    let target = shim_target(&shim_path)?;
    resolve_target(&target)
}

/// Extracts the target path from a shim file.
fn shim_target(shim_path: &Path) -> Option<String> {
    // A missing or unreadable shim is reported as a broken shim, matching Scoop.
    let content = fs::read_to_string(shim_path).ok()?;
    let content = content.strip_prefix('\u{feff}').unwrap_or(&content);
    let is_shim = shim_path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("shim"));

    parse_shim_target(content, is_shim)
}

/// Parses a shim file's contents into its target path.
pub(super) fn parse_shim_target(content: &str, is_shim: bool) -> Option<String> {
    if is_shim {
        return parse_shim_file_target(content);
    }

    content
        .lines()
        .find_map(shim_line_target)
        .map(str::to_string)
        .or_else(|| last_quoted_target(content))
}

/// Parses the `path = "..."` line of a `.shim` file.
fn parse_shim_file_target(content: &str) -> Option<String> {
    let first = content.lines().next()?;
    let line = first.trim();
    let target = line
        .strip_prefix("path = ")
        .unwrap_or(line)
        .replace('"', "");
    let target = target.trim();
    (!target.is_empty()).then(|| target.to_string())
}

/// Extracts a target path from a `@rem` or `#` comment line.
fn shim_line_target(line: &str) -> Option<&str> {
    let trimmed = line.trim_start();
    if trimmed.starts_with("#!") {
        return None;
    }

    let rest = trimmed.strip_prefix('#').or_else(|| {
        trimmed
            .get(..4)
            .is_some_and(|prefix| prefix.eq_ignore_ascii_case("@rem"))
            .then(|| trimmed.get(4..))
            .flatten()
    })?;
    let target = rest.trim();
    (!target.is_empty()).then_some(target)
}

/// Returns the last quoted path in a shim file, matching Scoop's fallback.
pub(super) fn last_quoted_target(content: &str) -> Option<String> {
    let mut last = None;
    let mut rest = content;

    while let Some(start) = rest.find(['\'', '"']) {
        let quote = rest[start..].chars().next()?;
        let after = &rest[start + quote.len_utf8()..];
        let Some(end) = after.find(quote) else {
            break;
        };
        let inner = &after[..end];
        if !inner.is_empty() && !inner.contains(['@', '&']) {
            last = Some(inner.to_string());
        }
        rest = &after[end + 1..];
    }

    last
}

/// Resolves a shim target, handling the x86 `Sysnative` rewrite.
fn resolve_target(target: &str) -> Option<PathBuf> {
    if let Some(path) = existing_path(Path::new(target)) {
        return Some(path);
    }

    let rewritten = target.replace("\\Sysnative\\", "\\System32\\");
    if rewritten != target {
        return existing_path(Path::new(&rewritten));
    }

    None
}

/// Returns the absolute path when `path` exists as a file.
fn existing_path(path: &Path) -> Option<PathBuf> {
    if !path.is_file() {
        return None;
    }

    std::path::absolute(path).ok()
}
