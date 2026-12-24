use clap::{Args, Subcommand};

/// Show or clear the download cache
#[derive(Debug, Clone, Args)]
pub struct CacheArgs {
    #[clap(subcommand)]
    pub command: CacheCommand,
}

#[derive(Debug, Clone, Subcommand)]
pub enum CacheCommand {
    /// Show what's in the cache
    Show,
    /// Remove downloads from the cache
    Rm(CacheRmArgs),
}

#[derive(Debug, Clone, Args)]
pub struct CacheRmArgs {
    /// Apps to remove from the cache, or `*` for all
    pub apps: Vec<String>,
    /// Remove all downloads from the cache
    #[clap(short, long)]
    pub all: bool,
}
