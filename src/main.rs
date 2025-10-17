use clap::Parser;
use std::process::Command;

use sandbox::{args::Args, profile::Profile, sandbox::Sandbox};

fn main() -> anyhow::Result<()> {
    let args = Args::parse();

    let mut command = Command::new(&args.command[0]);
    command.args(&args.command[1..]);
    let profile = Profile::new(&args)?;
    let mut sandbox = Sandbox::new(profile);
    sandbox.exec(command)?;
    Ok(())
}
