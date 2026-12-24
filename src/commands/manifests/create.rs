use std::process::ExitCode;

use anyhow::{Result, bail};

use crate::args::manifests::create::CreateArgs;
use crate::commands::Command;
use crate::context::Context;

impl Command for CreateArgs {
    fn run(self, _ctx: &mut Context) -> Result<ExitCode> {
        bail!("create is not implemented yet")
    }
}
