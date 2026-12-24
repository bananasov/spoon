use clap::Args;

/// Cleanup apps by removing old versions
#[derive(Debug, Clone, Args)]
pub struct CleanupArgs {
    /// Name of the app to clean up, or `*` for all apps
    pub app: Option<String>,
    /// Cleanup all apps (alternative to '*')
    #[clap(short, long)]
    pub all: bool,
    /// Cleanup a globally installed app
    #[clap(short, long)]
    pub global: bool,
    /// Remove outdated download cache
    #[clap(short, long)]
    pub cache: bool,
}
