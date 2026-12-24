use clap::Args;

/// Look for app's hash or url on virustotal.com
#[derive(Debug, Clone, Args)]
pub struct VirustotalArgs {
    /// Apps to check, or `*` for all installed apps
    pub apps: Vec<String>,
    /// Check for all installed apps
    #[clap(short, long)]
    pub all: bool,
    /// Send download URL for analysis when VirusTotal has no information
    #[clap(short, long)]
    pub scan: bool,
    /// Don't check dependencies
    #[clap(short, long)]
    pub no_depends: bool,
    /// Don't update Scoop before checking if it's outdated
    #[clap(short = 'u', long)]
    pub no_update_scoop: bool,
    /// Return reports as objects
    #[clap(short, long)]
    pub passthru: bool,
}
