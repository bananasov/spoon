use clap::Args;

/// Locate a shim/executable (similar to 'which' on Linux)
#[derive(Debug, Clone, Args)]
pub struct WhichArgs {
    /// Name of the command
    pub command: String,
}
