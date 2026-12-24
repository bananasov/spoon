use clap::Args;

/// Hold an app to disable updates
#[derive(Debug, Clone, Args)]
pub struct HoldArgs {
    /// Names of the apps to hold
    #[clap(required = true)]
    pub apps: Vec<String>,
    /// Hold globally installed apps
    #[clap(short, long)]
    pub global: bool,
}
