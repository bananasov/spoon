use clap::Args;

/// Search available apps
#[derive(Debug, Clone, Args)]
pub struct SearchArgs {
    /// Query to search for
    pub query: Option<String>,
}
