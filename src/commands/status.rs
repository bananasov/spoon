use std::process::ExitCode;

use anyhow::{Result, bail};

use crate::args::status::StatusArgs;
use crate::commands::Command;
use crate::context::Context;

impl Command for StatusArgs {
    fn run(self, _ctx: &mut Context) -> Result<ExitCode> {
        bail!("status is not implemented yet")
    }
}
