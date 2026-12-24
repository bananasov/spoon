use std::process::ExitCode;

use anyhow::{Result, bail};

use crate::args::apps::hold::HoldArgs;
use crate::commands::Command;
use crate::context::Context;

impl Command for HoldArgs {
    fn run(self, _ctx: &mut Context) -> Result<ExitCode> {
        bail!("hold is not implemented yet")
    }
}
