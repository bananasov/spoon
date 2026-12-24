use std::process::ExitCode;

use anyhow::{Result, bail};

use crate::args::system::bucket::{BucketArgs, BucketCommand};
use crate::buckets::known_buckets;
use crate::commands::Command;
use crate::context::Context;

impl Command for BucketArgs {
    fn run(self, ctx: &mut Context) -> Result<ExitCode> {
        match self.command {
            BucketCommand::Known => {
                for name in known_buckets() {
                    ctx.output.print(name);
                }

                Ok(ExitCode::SUCCESS)
            }
            BucketCommand::Add(_) => bail!("bucket add is not implemented yet"),
            BucketCommand::List => bail!("bucket list is not implemented yet"),
            BucketCommand::Rm(_) => bail!("bucket rm is not implemented yet"),
        }
    }
}
