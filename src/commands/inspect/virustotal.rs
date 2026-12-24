use std::process::ExitCode;

use anyhow::{Result, bail};

use crate::args::inspect::virustotal::VirustotalArgs;
use crate::commands::Command;
use crate::context::Context;

impl Command for VirustotalArgs {
    fn run(self, _ctx: &mut Context) -> Result<ExitCode> {
        bail!("virustotal is not implemented yet")
    }
}
