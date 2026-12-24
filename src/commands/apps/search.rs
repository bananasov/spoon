use std::process::ExitCode;

use anyhow::{Result, bail};

use crate::args::apps::search::SearchArgs;
use crate::commands::Command;
use crate::context::Context;

impl Command for SearchArgs {
    fn run(self, _ctx: &mut Context) -> Result<ExitCode> {
        bail!("search is not implemented yet")
    }
}
