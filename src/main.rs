use clap::Parser;

mod args;
pub mod config;
pub mod manifests;

fn main() -> anyhow::Result<()> {
    let args = args::Args::parse();

    Ok(())
}
