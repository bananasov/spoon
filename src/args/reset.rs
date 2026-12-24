use clap::Args;

/// Reset an app to resolve conflicts
#[derive(Debug, Clone, Args)]
pub struct ResetArgs {
    /// Name of the app to reset, or `*` for all apps
    pub app: Option<String>,
    /// Reset all apps (alternative to '*')
    #[clap(short, long)]
    pub all: bool,
}
