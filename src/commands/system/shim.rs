use std::process::ExitCode;

use anyhow::{Result, bail};

use crate::args::system::shim::ShimArgs;
use crate::commands::Command;
use crate::context::Context;

impl Command for ShimArgs {
    fn run(self, _ctx: &mut Context) -> Result<ExitCode> {
        bail!("shim is not implemented yet")
    }
}
