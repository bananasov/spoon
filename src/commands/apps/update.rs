use std::process::ExitCode;

use anyhow::{Result, bail};

use crate::args::apps::update::UpdateArgs;
use crate::commands::Command;
use crate::context::Context;

impl Command for UpdateArgs {
    fn run(self, _ctx: &mut Context) -> Result<ExitCode> {
        bail!("update is not implemented yet")
    }
}
