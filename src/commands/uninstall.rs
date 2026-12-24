use std::process::ExitCode;

use anyhow::{Result, bail};

use crate::args::uninstall::UninstallArgs;
use crate::commands::Command;
use crate::context::Context;

impl Command for UninstallArgs {
    fn run(self, _ctx: &mut Context) -> Result<ExitCode> {
        bail!("uninstall is not implemented yet")
    }
}
