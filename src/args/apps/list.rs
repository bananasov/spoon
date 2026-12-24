use clap::Args;

/// List installed apps
#[derive(Debug, Clone, Args)]
pub struct ListArgs {
    /// Query to filter installed apps
    pub query: Option<String>,
}
