use std::process::ExitCode;

use anyhow::{Result, bail};
use clap::CommandFactory;

use crate::args::Args;
use crate::args::system::help::HelpArgs;
use crate::commands::Command;
use crate::context::Context;

impl Command for HelpArgs {
    fn run(self, _ctx: &mut Context) -> Result<ExitCode> {
        let mut command = Args::command();

        if let Some(name) = self.command {
            let Some(subcommand) = command.find_subcommand_mut(&name) else {
                bail!("unknown command '{name}'");
            };
            subcommand.print_help()?;
        } else {
            command.print_help()?;
        }

        Ok(ExitCode::SUCCESS)
    }
}
