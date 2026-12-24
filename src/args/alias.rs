use clap::{Args, Subcommand};

/// Manage scoop aliases
#[derive(Debug, Clone, Args)]
pub struct AliasArgs {
    #[clap(subcommand)]
    pub command: AliasCommand,
}

#[derive(Debug, Clone, Subcommand)]
pub enum AliasCommand {
    /// Add a custom alias
    Add(AliasAddArgs),
    /// Remove an alias
    Rm(AliasRmArgs),
    /// List all aliases
    List(AliasListArgs),
}

#[derive(Debug, Clone, Args)]
pub struct AliasAddArgs {
    /// Name of the alias
    pub name: String,
    /// Command to run
    pub command: String,
    /// Description of the alias
    pub description: Option<String>,
}

#[derive(Debug, Clone, Args)]
pub struct AliasRmArgs {
    /// Name of the alias
    pub name: String,
}

#[derive(Debug, Clone, Args)]
pub struct AliasListArgs {
    /// Show alias description and table headers
    #[clap(short, long)]
    pub verbose: bool,
}
