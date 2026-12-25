use clap::Args;

use crate::args::architecture::Architecture;

/// Install apps
#[derive(Debug, Clone, Args)]
pub struct InstallArgs {
    /// App name, manifest URL, or path to manifest
    pub app: String,
    /// Install the app globally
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
    /// Don't update Scoop before installing if it's outdated
    #[clap(short = 'u', long)]
    pub no_update_scoop: bool,
    /// Use the specified architecture, if the app supports it
    #[clap(short, long)]
    pub arch: Option<Architecture>,
}
