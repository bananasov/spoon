use std::process::ExitCode;

use anyhow::{Result, bail};

use crate::args::apps::cleanup::CleanupArgs;
use crate::commands::Command;
use crate::context::Context;

impl Command for CleanupArgs {
    fn run(self, _ctx: &mut Context) -> Result<ExitCode> {
        bail!("cleanup is not implemented yet")
    }
}
