use std::process::ExitCode;

use anyhow::{Result, bail};

use crate::args::inspect::prefix::PrefixArgs;
use crate::commands::Command;
use crate::context::Context;

impl Command for PrefixArgs {
    fn run(self, _ctx: &mut Context) -> Result<ExitCode> {
        bail!("prefix is not implemented yet")
    }
}
