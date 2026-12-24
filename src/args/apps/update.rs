use clap::Args;

/// Update apps, or Scoop itself
#[derive(Debug, Clone, Args)]
pub struct UpdateArgs {
    /// Name of the app to update, or `*` for all apps
    pub app: Option<String>,
    /// Force update even when there isn't a newer version
    #[clap(short, long)]
    pub force: bool,
    /// Update a globally installed app
    #[clap(short, long)]
    pub global: bool,
    /// Don't install dependencies automatically
    #[clap(short, long)]
    pub independent: bool,
    /// Don't use the download cache
    #[clap(short = 'k', long)]
    pub no_cache: bool,
    /// Skip hash validation (use with caution!)
    #[clap(short, long)]
    pub skip_hash_check: bool,
    /// Hide extraneous messages
    #[clap(short, long)]
    pub quiet: bool,
    /// Update all apps (alternative to '*')
    #[clap(short, long)]
    pub all: bool,
}
