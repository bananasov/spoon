use std::process::ExitCode;

use anyhow::{Result, bail};

use crate::args::system::alias::AliasArgs;
use crate::commands::Command;
use crate::context::Context;

impl Command for AliasArgs {
    fn run(self, _ctx: &mut Context) -> Result<ExitCode> {
        bail!("alias is not implemented yet")
    }
}
