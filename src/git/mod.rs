use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use anyhow::{Context, Result, bail};

use crate::config::Config;
use crate::paths;

/// Git executable used for bucket operations.
#[derive(Debug, Clone)]
pub struct Git {
    executable: PathBuf,
}

impl Git {
    /// Discovers Git from Scoop's managed installation or `PATH`.
    ///
    /// # Errors
    ///
    /// Returns an error if Git cannot be found.
    pub fn discover(config: &Config) -> Result<Self> {
        if let Ok(scoop_dir) = paths::scoop_dir(config) {
            for relative in [
                "apps/git/current/mingw64/bin/git.exe",
                "apps/git/current/mingw32/bin/git.exe",
            ] {
                let candidate = scoop_dir.join(relative);
                if candidate.is_file() {
                    return Ok(Self {
                        executable: candidate,
                    });
                }
            }
        }

        if command_available("git") {
            return Ok(Self {
                executable: PathBuf::from("git"),
            });
        }

        bail!("Git is required for buckets. Run 'scoop install git' and try again.")
    }

    /// Returns the Git executable path.
    #[must_use]
    pub fn executable(&self) -> &Path {
        &self.executable
    }

    /// Runs `git ls-remote <repo>`.
    ///
    /// # Errors
    ///
    /// Returns an error if Git cannot be started or exits unsuccessfully.
    pub fn ls_remote(&self, repo: &str, proxy: Option<&str>) -> Result<String> {
        self.run_checked(&[OsStr::new("ls-remote"), OsStr::new(repo)], None, proxy)
    }

    /// Clones a repository into `dir`.
    ///
    /// # Errors
    ///
    /// Returns an error if Git cannot be started or exits unsuccessfully.
    pub fn clone(&self, repo: &str, dir: &Path, proxy: Option<&str>) -> Result<()> {
        self.run_checked(
            &[
                OsStr::new("clone"),
                OsStr::new(repo),
                dir.as_os_str(),
                OsStr::new("-q"),
            ],
            None,
            proxy,
        )
        .map(|_| ())
    }

    /// Gets a Git config value from a repository.
    ///
    /// # Errors
    ///
    /// Returns an error if Git cannot be started or exits unsuccessfully.
    pub fn config_get(&self, dir: &Path, key: &str) -> Result<String> {
        self.run_checked(
            &[OsStr::new("config"), OsStr::new("--get"), OsStr::new(key)],
            Some(dir),
            None,
        )
    }

    /// Returns the `remote.origin.url` of a repository.
    ///
    /// # Errors
    ///
    /// Returns an error if Git cannot be started or exits unsuccessfully.
    pub fn remote_origin_url(&self, dir: &Path) -> Result<String> {
        self.config_get(dir, "remote.origin.url")
    }

    /// Returns the author date of the latest commit.
    ///
    /// # Errors
    ///
    /// Returns an error if Git cannot be started or exits unsuccessfully.
    pub fn last_commit_date(&self, dir: &Path) -> Result<String> {
        self.run_checked(
            &[
                OsStr::new("log"),
                OsStr::new("--format=%aI"),
                OsStr::new("-n"),
                OsStr::new("1"),
            ],
            Some(dir),
            None,
        )
    }

    fn run_checked(
        &self,
        args: &[&OsStr],
        cwd: Option<&Path>,
        proxy: Option<&str>,
    ) -> Result<String> {
        let output = self.run(args, cwd, proxy)?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            let stdout = String::from_utf8_lossy(&output.stdout);
            let details = if stderr.trim().is_empty() {
                stdout.trim()
            } else {
                stderr.trim()
            };
            let command = format_args(args);

            bail!("git {command} failed with {}: {details}", output.status);
        }

        Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
    }

    fn run(&self, args: &[&OsStr], cwd: Option<&Path>, proxy: Option<&str>) -> Result<Output> {
        let mut command = Command::new(&self.executable);
        if let Some(cwd) = cwd {
            command.arg("-C").arg(cwd);
        }
        command.args(args);
        apply_proxy(&mut command, proxy);

        command.output().with_context(|| {
            format!(
                "failed to run {} {}",
                self.executable.display(),
                format_args(args)
            )
        })
    }
}

fn command_available(program: &str) -> bool {
    Command::new(program)
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success())
}

fn apply_proxy(command: &mut Command, proxy: Option<&str>) {
    let Some(proxy) =
        proxy.filter(|proxy| !proxy.is_empty() && !proxy.eq_ignore_ascii_case("none"))
    else {
        return;
    };

    let proxy = proxy
        .strip_prefix("currentuser@")
        .map_or_else(|| proxy.to_owned(), |rest| format!(":@{rest}"));

    command.env("HTTPS_PROXY", &proxy).env("HTTP_PROXY", &proxy);
}

fn format_args(args: &[&OsStr]) -> String {
    args.iter()
        .map(|arg| arg.to_string_lossy())
        .collect::<Vec<_>>()
        .join(" ")
}
