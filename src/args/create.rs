use clap::Args;

/// Create a custom app manifest
#[derive(Debug, Clone, Args)]
pub struct CreateArgs {
    /// URL of the manifest
    pub url: String,
}
