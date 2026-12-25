use std::fmt::Display;

use anyhow::Result;

use crate::config::Config;
use crate::database::Database;
use crate::git::Git;

/// Shared command execution context.
#[derive(Debug)]
pub struct Context {
    pub config: Config,
    pub output: Output,
}

impl Context {
    /// Loads the default context.
    ///
    /// # Errors
    ///
    /// Returns an error if the configuration cannot be loaded.
    pub fn load() -> Result<Self> {
        Ok(Self {
            config: Config::load()?,
            output: Output,
        })
    }

    /// Creates a context from an existing config.
    #[must_use]
    pub const fn new(config: Config) -> Self {
        Self {
            config,
            output: Output,
        }
    }

    /// Discovers Git for commands that need it.
    ///
    /// # Errors
    ///
    /// Returns an error if Git cannot be found.
    pub fn git(&self) -> Result<Git> {
        Git::discover(&self.config)
    }

    /// Opens the Scoop manifest cache database.
    ///
    /// # Errors
    ///
    /// Returns an error if the Scoop root cannot be determined or the database
    /// cannot be opened.
    pub async fn database(&self) -> Result<Database> {
        let path = crate::paths::scoop_dir(&self.config)?.join("scoop.db");
        Database::open(path).await
    }
}

/// CLI output helper.
#[derive(Debug, Clone, Copy, Default)]
pub struct Output;

impl Output {
    pub fn info(&self, message: impl Display) {
        println!("INFO  {message}");
    }

    pub fn warn(&self, message: impl Display) {
        eprintln!("WARN  {message}");
    }

    pub fn error(&self, message: impl Display) {
        eprintln!("ERROR {message}");
    }

    pub fn success(&self, message: impl Display) {
        println!("{message}");
    }

    pub fn print(&self, message: impl Display) {
        println!("{message}");
    }
}
