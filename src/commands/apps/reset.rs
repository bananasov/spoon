use std::process::ExitCode;

use anyhow::{Result, bail};

use crate::args::apps::reset::ResetArgs;
use crate::commands::Command;
use crate::context::Context;

impl Command for ResetArgs {
    fn run(self, _ctx: &mut Context) -> Result<ExitCode> {
        bail!("reset is not implemented yet")
    }
}
