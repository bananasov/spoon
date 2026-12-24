use clap::Args;

/// Show help for a command
#[derive(Debug, Clone, Args)]
pub struct HelpArgs {
    /// Command to show help for
    pub command: Option<String>,
}
