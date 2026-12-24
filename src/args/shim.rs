use clap::{Args, Subcommand};

/// Manipulate Scoop shims
#[derive(Debug, Clone, Args)]
pub struct ShimArgs {
    #[clap(subcommand)]
    pub command: ShimCommand,
    /// Manipulate global shim(s)
    #[clap(short, long, global = true)]
    pub global: bool,
}

#[derive(Debug, Clone, Subcommand)]
pub enum ShimCommand {
    /// Add a custom shim
    Add(ShimAddArgs),
    /// Remove shims
    Rm(ShimRmArgs),
    /// List all shims or matching shims
    List(ShimListArgs),
    /// Show a shim's information
    Info(ShimInfoArgs),
    /// Alternate a shim's target source
    Alter(ShimAlterArgs),
}

#[derive(Debug, Clone, Args)]
pub struct ShimAddArgs {
    /// Name of the shim
    pub shim_name: String,
    /// Path to the command
    pub command_path: String,
    /// Arguments passed to the shim
    #[clap(last = true)]
    pub args: Vec<String>,
}

#[derive(Debug, Clone, Args)]
pub struct ShimRmArgs {
    /// Names of the shims to remove
    #[clap(required = true)]
    pub shim_names: Vec<String>,
}

#[derive(Debug, Clone, Args)]
pub struct ShimListArgs {
    /// Regular expressions to match shim names
    pub patterns: Vec<String>,
}

#[derive(Debug, Clone, Args)]
pub struct ShimInfoArgs {
    /// Name of the shim
    pub shim_name: String,
}

#[derive(Debug, Clone, Args)]
pub struct ShimAlterArgs {
    /// Name of the shim
    pub shim_name: String,
}
