use std::process::ExitCode;

use anyhow::{Result, bail};

use crate::args::manifests::export::ExportArgs;
use crate::commands::Command;
use crate::context::Context;

impl Command for ExportArgs {
    fn run(self, _ctx: &mut Context) -> Result<ExitCode> {
        bail!("export is not implemented yet")
    }
}
