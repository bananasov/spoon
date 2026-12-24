use clap::Args;

/// Imports apps, buckets and configs from a Scoopfile in JSON format
#[derive(Debug, Clone, Args)]
pub struct ImportArgs {
    /// Path or URL to scoopfile.json
    pub path: String,
}
