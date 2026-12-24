use std::process::ExitCode;

use anyhow::Result;

use crate::args::SubCommand;
use crate::context::Context;

pub mod apps;
pub mod inspect;
pub mod manifests;
pub mod system;

/// Uniform interface for CLI commands.
pub trait Command {
    /// Executes the command and returns the process exit code.
    ///
    /// # Errors
    ///
    /// Returns an error when the command fails.
    fn run(self, ctx: &mut Context) -> Result<ExitCode>;
}

impl Command for SubCommand {
    fn run(self, ctx: &mut Context) -> Result<ExitCode> {
        match self {
            Self::Alias(args) => args.run(ctx),
            Self::Bucket(args) => args.run(ctx),
            Self::Cache(args) => args.run(ctx),
            Self::Cat(args) => args.run(ctx),
            Self::Checkup(args) => args.run(ctx),
            Self::Cleanup(args) => args.run(ctx),
            Self::Config(args) => args.run(ctx),
            Self::Create(args) => args.run(ctx),
            Self::Depends(args) => args.run(ctx),
            Self::Download(args) => args.run(ctx),
            Self::Export(args) => args.run(ctx),
            Self::Help(args) => args.run(ctx),
            Self::Hold(args) => args.run(ctx),
            Self::Home(args) => args.run(ctx),
            Self::Import(args) => args.run(ctx),
            Self::Info(args) => args.run(ctx),
            Self::Install(args) => args.run(ctx),
            Self::List(args) => args.run(ctx),
            Self::Prefix(args) => args.run(ctx),
            Self::Reset(args) => args.run(ctx),
            Self::Search(args) => args.run(ctx),
            Self::Shim(args) => args.run(ctx),
            Self::Status(args) => args.run(ctx),
            Self::Unhold(args) => args.run(ctx),
            Self::Uninstall(args) => args.run(ctx),
            Self::Update(args) => args.run(ctx),
            Self::Virustotal(args) => args.run(ctx),
            Self::Which(args) => args.run(ctx),
        }
    }
}

/// Runs a parsed subcommand.
///
/// # Errors
///
/// Returns an error when the command fails.
pub fn run(subcommand: SubCommand, ctx: &mut Context) -> Result<ExitCode> {
    subcommand.run(ctx)
}
