use std::process::ExitCode;

use anyhow::{Result, bail};

use crate::args::apps::unhold::UnholdArgs;
use crate::commands::Command;
use crate::context::Context;

impl Command for UnholdArgs {
    fn run(self, _ctx: &mut Context) -> Result<ExitCode> {
        bail!("unhold is not implemented yet")
    }
}
