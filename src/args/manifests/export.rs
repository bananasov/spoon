use clap::Args;

/// Exports installed apps, buckets (and optionally configs) in JSON format
#[derive(Debug, Clone, Args)]
pub struct ExportArgs {
    /// Export the Scoop configuration file too
    #[clap(short, long)]
    pub config: bool,
}
