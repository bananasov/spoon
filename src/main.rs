use clap::Parser;

mod args;
pub mod config;
pub mod manifests;
pub mod paths;

fn main() -> anyhow::Result<()> {
    let args = args::Args::parse();

    Ok(())
}
