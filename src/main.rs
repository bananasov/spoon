use clap::Parser;

mod args;

fn main() -> anyhow::Result<()> {
    let args = args::Args::parse();

    Ok(())
}
