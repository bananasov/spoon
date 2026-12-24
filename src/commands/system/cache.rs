use std::process::ExitCode;

use anyhow::{Result, bail};

use crate::args::system::cache::CacheArgs;
use crate::commands::Command;
use crate::context::Context;

impl Command for CacheArgs {
    fn run(self, _ctx: &mut Context) -> Result<ExitCode> {
        bail!("cache is not implemented yet")
    }
}
