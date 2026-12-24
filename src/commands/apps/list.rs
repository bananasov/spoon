use std::process::ExitCode;

use anyhow::{Result, bail};

use crate::args::apps::list::ListArgs;
use crate::commands::Command;
use crate::context::Context;

impl Command for ListArgs {
    fn run(self, _ctx: &mut Context) -> Result<ExitCode> {
        bail!("list is not implemented yet")
    }
}
