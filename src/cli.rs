use std::process::Command;

use clap::{ArgAction, Parser, ValueEnum, ValueHint};

use crate::profile::PathSpec;

#[derive(Parser)]
#[command(version, about="Run command in a sandbox", long_about = None)]
pub struct Cli {
    #[arg(long, alias = "dump", help = "Dump sandbox profile")]
    pub dump_profile: bool,

    #[arg(short = 'd', long, alias = "default", value_enum, default_value_t = DefaultAction::Deny, help = "Default action")]
    pub default_action: DefaultAction,

    #[arg(
        short = 'r',
        alias = "ar",
        long,
        value_parser = path_spec_parser,
        value_hint = ValueHint::AnyPath,
        action = ArgAction::Append,
        help = "Allow reads of the specified path. If path ends in / then include all subpaths.",
    )]
    pub allow_read: Vec<PathSpec>,

    #[arg(
        alias = "dr",
        long,
        value_parser = path_spec_parser,
        value_hint = ValueHint::AnyPath,
        action = ArgAction::Append,
        help = "Deny reads of the specified path. If path ends in / then include all subpaths.",
    )]
    pub deny_read: Vec<PathSpec>,

    #[arg(
        short = 'w',
        alias = "aw",
        long,
        value_parser = path_spec_parser,
        value_hint = ValueHint::AnyPath,
        action = ArgAction::Append,
        help = "Allow reads and writes of the specified path. If path ends in / then include all subpaths.",
    )]
    pub allow_write: Vec<PathSpec>,

    #[arg(
        alias = "dw",
        long,
        value_parser = path_spec_parser,
        value_hint = ValueHint::AnyPath,
        action = ArgAction::Append,
        help = "Deny writes of the specified path. If path ends in / then include all subpaths.",
    )]
    pub deny_write: Vec<PathSpec>,

    #[arg(
        short = 'p',
        long,
        default_value_t = 8080,
        help = "Local port for network proxy if filtering network."
    )]
    pub proxy_port: u16,

    #[arg(long, alias = "an", value_parser = domain_pattern_parser, action = ArgAction::Append, help = "Allow network access for domain globs.")]
    pub allow_network: Option<Vec<glob::Pattern>>,

    #[arg(long, alias = "dn", value_parser = domain_pattern_parser, action = ArgAction::Append, help = "Deny network access for domain globs.")]
    pub deny_network: Option<Vec<glob::Pattern>>,

    #[arg(
        value_hint = ValueHint::CommandWithArguments,
        num_args = 1..,
        trailing_var_arg = true,
        help = "Command and arguments to execute in sandbox."
    )]
    command: Vec<String>,
}

#[derive(ValueEnum, Copy, Clone)]
pub enum DefaultAction {
    /// Allow by default.
    Allow,
    /// Deny by default.
    Deny,
}

fn path_spec_parser(p: &str) -> anyhow::Result<PathSpec> {
    if p.ends_with(std::path::MAIN_SEPARATOR) {
        Ok(PathSpec::prefix(p))
    } else {
        Ok(PathSpec::literal(p))
    }
}

fn domain_pattern_parser(d: &str) -> anyhow::Result<glob::Pattern> {
    Ok(glob::Pattern::new(d)?)
}

impl Cli {
    pub fn command(&self) -> Command {
        let mut command = Command::new(&self.command[0]);
        command.args(&self.command[1..]);
        command
    }
}
