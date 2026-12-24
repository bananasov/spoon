use std::process::ExitCode;

use anyhow::{Result, bail};

use crate::args::inspect::which::WhichArgs;
use crate::commands::Command;
use crate::context::Context;

impl Command for WhichArgs {
    fn run(self, _ctx: &mut Context) -> Result<ExitCode> {
        bail!("which is not implemented yet")
    }
}
