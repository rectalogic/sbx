use clap::Parser;

use sbx::{cli::Cli, profile::Profile, sandbox::Sandbox};

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let profile = Profile::new(&cli)?;
    let sandbox = Sandbox::new(profile);
    sandbox.exec(cli.command())?;
    Ok(())
}
