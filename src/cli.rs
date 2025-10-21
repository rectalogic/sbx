use std::process::Command;

use clap::{ArgAction, Args, Parser, Subcommand, ValueHint};

use crate::profile::PathSpec;

#[derive(Parser, Debug)]
#[command(version, about="Run command in a sandbox", long_about = None)]
pub struct Cli {
    #[arg(short, long, help = "Dump sandbox profile")]
    pub dump_profile: bool,

    #[command(subcommand)]
    pub action: Action,
}

#[derive(Subcommand, Debug)]
pub enum Action {
    /// Allow by default.
    Allow {
        #[arg(short = 'n', long, alias = "dn", help = "Deny network access.")]
        deny_network: bool,

        #[command(flatten)]
        args: ActionArgs,
    },
    /// Deny by default.
    Deny {
        #[arg(short = 'n', long, alias = "an", help = "Allow network access.")]
        allow_network: bool,

        #[command(flatten)]
        args: ActionArgs,
    },
}

#[derive(Args, Debug)]
pub struct ActionArgs {
    #[arg(
        short = 'r',
        alias = "ar",
        long,
        value_parser = path_spec,
        value_hint = ValueHint::AnyPath,
        action = ArgAction::Append,
        help = "Allow reads of the specified path. If path ends in / then include all subpaths.",
    )]
    pub allow_read: Vec<PathSpec>,

    #[arg(
        alias = "dr",
        long,
        value_parser = path_spec,
        value_hint = ValueHint::AnyPath,
        action = ArgAction::Append,
        help = "Deny reads of the specified path. If path ends in / then include all subpaths.",
    )]
    pub deny_read: Vec<PathSpec>,

    #[arg(
        short = 'w',
        alias = "aw",
        long,
        value_parser = path_spec,
        value_hint = ValueHint::AnyPath,
        action = ArgAction::Append,
        help = "Allow reads and writes of the specified path. If path ends in / then include all subpaths.",
    )]
    pub allow_write: Vec<PathSpec>,

    #[arg(
        alias = "dw",
        long,
        value_parser = path_spec,
        value_hint = ValueHint::AnyPath,
        action = ArgAction::Append,
        help = "Deny writes of the specified path. If path ends in / then include all subpaths.",
    )]
    pub deny_write: Vec<PathSpec>,

    #[arg(
        value_hint = ValueHint::CommandWithArguments,
        num_args = 1..,
        trailing_var_arg = true,
        help = "Command and arguments to execute in sandbox."
    )]
    command: Vec<String>,
}

fn path_spec(p: &str) -> anyhow::Result<PathSpec> {
    if p.ends_with(std::path::MAIN_SEPARATOR) {
        Ok(PathSpec::prefix(p))
    } else {
        Ok(PathSpec::literal(p))
    }
}

impl Cli {
    pub fn command(&self) -> Command {
        let args = match &self.action {
            Action::Allow { args, .. } => args,
            Action::Deny { args, .. } => args,
        };
        let mut command = Command::new(&args.command[0]);
        command.args(&args.command[1..]);
        command
    }
}
