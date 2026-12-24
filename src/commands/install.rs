use std::process::ExitCode;

use anyhow::{Result, bail};

use crate::args::install::InstallArgs;
use crate::commands::Command;
use crate::context::Context;

impl Command for InstallArgs {
    fn run(self, _ctx: &mut Context) -> Result<ExitCode> {
        bail!("install is not implemented yet")
    }
}
