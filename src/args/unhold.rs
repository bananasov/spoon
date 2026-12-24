use clap::Args;

/// Unhold an app to enable updates
#[derive(Debug, Clone, Args)]
pub struct UnholdArgs {
    /// Name of the app
    pub app: String,
    /// Unhold globally installed apps
    #[clap(short, long)]
    pub global: bool,
}
