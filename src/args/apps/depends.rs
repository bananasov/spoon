use clap::Args;

/// List dependencies for an app, in the order they'll be installed
#[derive(Debug, Clone, Args)]
pub struct DependsArgs {
    /// Name of the app
    pub app: String,
}
