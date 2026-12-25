use clap::Args;

use crate::args::architecture::Architecture;

/// Download apps in the cache folder and verify hashes
#[derive(Debug, Clone, Args)]
pub struct DownloadArgs {
    /// App name, manifest URL, or path to manifest
    pub app: String,
    /// Force download (overwrite cache)
    #[clap(short, long)]
    pub force: bool,
    /// Skip hash verification (use with caution!)
    #[clap(short, long)]
    pub skip_hash_check: bool,
    /// Don't update Scoop before downloading if it's outdated
    #[clap(short = 'u', long)]
    pub no_update_scoop: bool,
    /// Use the specified architecture, if the app supports it
    #[clap(short, long)]
    pub arch: Option<Architecture>,
}
