use std::process::ExitCode;

use anyhow::{Result, bail};

use crate::args::system::config::ConfigArgs;
use crate::commands::Command;
use crate::context::Context;

impl Command for ConfigArgs {
    fn run(self, _ctx: &mut Context) -> Result<ExitCode> {
        bail!("config is not implemented yet")
    }
}
