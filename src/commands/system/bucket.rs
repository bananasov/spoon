use std::process::ExitCode;

use anyhow::Result;

use crate::args::system::bucket::{BucketArgs, BucketCommand};
use crate::buckets::{AddOutcome, add_bucket, known_buckets, list_buckets, rm_bucket};
use crate::commands::Command;
use crate::context::Context;

impl Command for BucketArgs {
    fn run(self, ctx: &mut Context) -> Result<ExitCode> {
        match self.command {
            BucketCommand::Add(args) => {
                let git = ctx.git()?;
                match add_bucket(&ctx.config, &git, &args.name, args.repo.as_deref())? {
                    AddOutcome::Added => {
                        ctx.output
                            .success(format!("The {} bucket was added successfully.", args.name));
                        Ok(ExitCode::SUCCESS)
                    }
                    AddOutcome::AlreadyExists => {
                        ctx.output.warn(format!(
                            "The '{}' bucket already exists. To add this bucket again, first remove it by running 'scoop bucket rm {}'.",
                            args.name, args.name
                        ));
                        Ok(ExitCode::from(2))
                    }
                    AddOutcome::DuplicateRepository { bucket, repo } => {
                        ctx.output
                            .warn(format!("Bucket {bucket} already exists for {repo}"));
                        Ok(ExitCode::from(2))
                    }
                }
            }
            BucketCommand::Rm(args) => {
                for name in &args.names {
                    rm_bucket(&ctx.config, name)?;
                    ctx.output
                        .success(format!("The {name} bucket was removed successfully."));
                }
                Ok(ExitCode::SUCCESS)
            }
            BucketCommand::List => {
                let buckets = list_buckets(&ctx.config)?;
                if buckets.is_empty() {
                    ctx.output.warn(
                        "No bucket found. Please run 'scoop bucket add main' to add the default 'main' bucket.",
                    );
                    return Ok(ExitCode::from(2));
                }

                ctx.output.print("Name\tSource\tUpdated\tManifests");
                for bucket in buckets {
                    ctx.output.print(format!(
                        "{}\t{}\t{}\t{}",
                        bucket.name,
                        bucket.source,
                        bucket.updated.as_deref().unwrap_or("-"),
                        bucket.manifests
                    ));
                }
                Ok(ExitCode::SUCCESS)
            }
            BucketCommand::Known => {
                for name in known_buckets() {
                    ctx.output.print(name);
                }
                Ok(ExitCode::SUCCESS)
            }
        }
    }
}
