use clap::{Parser, Subcommand, ValueEnum};

pub mod alias;
pub mod bucket;
pub mod cache;
pub mod cat;
pub mod checkup;
pub mod cleanup;
pub mod config;
pub mod create;
pub mod depends;
pub mod download;
pub mod export;
pub mod help;
pub mod hold;
pub mod home;
pub mod import;
pub mod info;
pub mod install;
pub mod list;
pub mod prefix;
pub mod reset;
pub mod search;
pub mod shim;
pub mod status;
pub mod unhold;
pub mod uninstall;
pub mod update;
pub mod virustotal;
pub mod which;

use alias::AliasArgs;
use bucket::BucketArgs;
use cache::CacheArgs;
use cat::CatArgs;
use checkup::CheckupArgs;
use cleanup::CleanupArgs;
use config::ConfigArgs;
use create::CreateArgs;
use depends::DependsArgs;
use download::DownloadArgs;
use export::ExportArgs;
use help::HelpArgs;
use hold::HoldArgs;
use home::HomeArgs;
use import::ImportArgs;
use info::InfoArgs;
use install::InstallArgs;
use list::ListArgs;
use prefix::PrefixArgs;
use reset::ResetArgs;
use search::SearchArgs;
use shim::ShimArgs;
use status::StatusArgs;
use unhold::UnholdArgs;
use uninstall::UninstallArgs;
use update::UpdateArgs;
use virustotal::VirustotalArgs;
use which::WhichArgs;

#[derive(Debug, Clone, Parser)]
#[clap(disable_help_subcommand = true)]
pub struct Args {
    #[clap(subcommand)]
    pub subcommand: SubCommand,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum Architecture {
    #[value(name = "32bit")]
    X86,
    #[value(name = "64bit")]
    X64,
    #[value(name = "arm64")]
    Arm64,
}

#[derive(Debug, Clone, Subcommand)]
pub enum SubCommand {
    /// Manage scoop aliases
    Alias(AliasArgs),

    /// Manage Scoop buckets
    Bucket(BucketArgs),

    /// Show or clear the download cache
    Cache(CacheArgs),

    /// Show content of specified manifest.
    Cat(CatArgs),

    /// Check for potential problems
    Checkup(CheckupArgs),

    /// Cleanup apps by removing old versions
    Cleanup(CleanupArgs),

    /// Get or set configuration values
    Config(ConfigArgs),

    /// Create a custom app manifest
    Create(CreateArgs),

    /// List dependencies for an app, in the order they'll be installed
    Depends(DependsArgs),

    /// Download apps in the cache folder and verify hashes
    Download(DownloadArgs),

    /// Exports installed apps, buckets (and optionally configs) in JSON format
    Export(ExportArgs),

    /// Show help for a command
    Help(HelpArgs),

    /// Hold an app to disable updates
    Hold(HoldArgs),

    /// Opens the app homepage
    Home(HomeArgs),

    /// Imports apps, buckets and configs from a Scoopfile in JSON format
    Import(ImportArgs),

    /// Display information about an app
    Info(InfoArgs),

    /// Install apps
    Install(InstallArgs),

    /// List installed apps
    List(ListArgs),

    /// Returns the path to the specified app
    Prefix(PrefixArgs),

    /// Reset an app to resolve conflicts
    Reset(ResetArgs),

    /// Search available apps
    Search(SearchArgs),

    /// Manipulate Scoop shims
    Shim(ShimArgs),

    /// Show status and check for new app versions
    Status(StatusArgs),

    /// Unhold an app to enable updates
    Unhold(UnholdArgs),

    /// Uninstall an app
    Uninstall(UninstallArgs),

    /// Update apps, or Scoop itself
    Update(UpdateArgs),

    /// Look for app's hash or url on virustotal.com
    Virustotal(VirustotalArgs),

    /// Locate a shim/executable (similar to 'which' on Linux)
    Which(WhichArgs),
}
