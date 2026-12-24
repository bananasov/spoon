use std::process::ExitCode;

use anyhow::{Result, bail};

use crate::args::apps::download::DownloadArgs;
use crate::commands::Command;
use crate::context::Context;

impl Command for DownloadArgs {
    fn run(self, _ctx: &mut Context) -> Result<ExitCode> {
        bail!("download is not implemented yet")
    }
}
