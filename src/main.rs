use std::process::ExitCode;

use clap::Parser;

pub mod apps;
mod args;
pub mod buckets;
pub mod commands;
pub mod config;
pub mod context;
pub mod database;
pub mod git;
pub mod manifests;
pub mod paths;

#[tokio::main]
async fn main() -> ExitCode {
    let args = args::Args::parse();

    let mut ctx = match context::Context::load() {
        Ok(ctx) => ctx,
        Err(err) => {
            eprintln!("ERROR {err:#}");
            return ExitCode::FAILURE;
        }
    };

    match commands::run(args.subcommand, &mut ctx) {
        Ok(code) => code,
        Err(err) => {
            ctx.output.error(format!("{err:#}"));
            ExitCode::FAILURE
        }
    }
}
