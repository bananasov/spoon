use clap::Args;

/// Show status and check for new app versions
#[derive(Debug, Clone, Args)]
pub struct StatusArgs {
    /// Checks the status for only the locally installed apps,
    /// and disables remote fetching/checking for Scoop and buckets
    #[clap(short, long)]
    pub local: bool,
}
