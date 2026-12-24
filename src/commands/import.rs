use std::process::ExitCode;

use anyhow::{Result, bail};

use crate::args::import::ImportArgs;
use crate::commands::Command;
use crate::context::Context;

impl Command for ImportArgs {
    fn run(self, _ctx: &mut Context) -> Result<ExitCode> {
        bail!("import is not implemented yet")
    }
}
