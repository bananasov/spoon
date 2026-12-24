use std::process::ExitCode;

use anyhow::{Result, bail};

use crate::args::system::checkup::CheckupArgs;
use crate::commands::Command;
use crate::context::Context;

impl Command for CheckupArgs {
    fn run(self, _ctx: &mut Context) -> Result<ExitCode> {
        bail!("checkup is not implemented yet")
    }
}
