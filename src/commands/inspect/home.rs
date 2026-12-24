use std::process::ExitCode;

use anyhow::{Result, bail};

use crate::args::inspect::home::HomeArgs;
use crate::commands::Command;
use crate::context::Context;

impl Command for HomeArgs {
    fn run(self, _ctx: &mut Context) -> Result<ExitCode> {
        bail!("home is not implemented yet")
    }
}
