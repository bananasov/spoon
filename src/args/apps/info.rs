use clap::Args;

/// Display information about an app
#[derive(Debug, Clone, Args)]
pub struct InfoArgs {
    /// Name of the app
    pub app: String,
    /// Show full paths and URLs
    #[clap(short, long)]
    pub verbose: bool,
}
