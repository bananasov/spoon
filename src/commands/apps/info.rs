use std::process::ExitCode;

use anyhow::{Result, bail};

use crate::args::apps::info::InfoArgs;
use crate::commands::Command;
use crate::context::Context;

impl Command for InfoArgs {
    fn run(self, _ctx: &mut Context) -> Result<ExitCode> {
        bail!("info is not implemented yet")
    }
}
