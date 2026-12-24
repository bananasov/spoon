use clap::Args;

/// Returns the path to the specified app
#[derive(Debug, Clone, Args)]
pub struct PrefixArgs {
    /// Name of the app
    pub app: String,
}
