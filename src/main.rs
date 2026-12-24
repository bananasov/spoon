use clap::Parser;

mod args;
pub mod manifests;

fn main() -> anyhow::Result<()> {
    let args = args::Args::parse();

    Ok(())
}
