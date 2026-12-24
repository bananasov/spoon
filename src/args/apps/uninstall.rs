use clap::Args;

/// Uninstall an app
#[derive(Debug, Clone, Args)]
pub struct UninstallArgs {
    /// Name of the app
    pub app: String,
    /// Uninstall a globally installed app
    #[clap(short, long)]
    pub global: bool,
    /// Remove all persistent data
    #[clap(short, long)]
    pub purge: bool,
}
