use clap::Args;

/// Show content of specified manifest.
#[derive(Debug, Clone, Args)]
pub struct CatArgs {
    /// Name of the app
    pub app: String,
}
