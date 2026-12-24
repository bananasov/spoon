use std::process::ExitCode;

use anyhow::{Result, bail};

use crate::args::apps::cat::CatArgs;
use crate::commands::Command;
use crate::context::Context;

impl Command for CatArgs {
    fn run(self, _ctx: &mut Context) -> Result<ExitCode> {
        bail!("cat is not implemented yet")
    }
}
