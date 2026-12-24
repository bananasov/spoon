use std::process::ExitCode;

use anyhow::{Result, bail};

use crate::args::depends::DependsArgs;
use crate::commands::Command;
use crate::context::Context;

impl Command for DependsArgs {
    fn run(self, _ctx: &mut Context) -> Result<ExitCode> {
        bail!("depends is not implemented yet")
    }
}
