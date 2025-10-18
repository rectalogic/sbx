use std::path::PathBuf;

use clap::{ArgAction, Parser, ValueHint};

#[derive(Parser, Debug)]
#[command(version, about="Run command in a sandbox", long_about = None)]
pub struct Args {
    #[arg(short, long, help = "Dump sandbox profile")]
    pub dump_profile: bool,
    #[arg(
        short = 'r',
        long,
        alias = "read",
        value_hint = ValueHint::AnyPath,
        action = ArgAction::Append,
        help = "Allow reading the specified path",
    )]
    pub read_path: Vec<PathBuf>,
    #[arg(
        long,
        alias = "rp",
        value_hint = ValueHint::DirPath,
        action = ArgAction::Append,
        help = "Allow reading at and below the specified path prefix",
    )]
    pub read_prefix: Vec<PathBuf>,
    #[arg(
        long,
        alias = "rx",
        action = ArgAction::Append,
        help = "Allow reading the specified path regular expression",
    )]
    pub read_regex: Vec<String>,
    #[arg(
        short = 'w',
        long,
        alias = "write",
        value_hint = ValueHint::AnyPath,
        action = ArgAction::Append,
        help = "Allow writing the specified path",
    )]
    pub write_path: Vec<PathBuf>,
    #[arg(
        long,
        alias = "wp",value_hint = ValueHint::DirPath,
        action = ArgAction::Append,
        help = "Allow writing at and below the specified path prefix",
    )]
    pub write_prefix: Vec<PathBuf>,
    #[arg(
        long,
        alias = "wx",
        action = ArgAction::Append,
        help = "Allow reading the specified path regular expression",
    )]
    pub write_regex: Vec<String>,
    #[arg(
        value_hint = ValueHint::CommandWithArguments,
        num_args = 1..,
        trailing_var_arg = true
    )]
    pub command: Vec<String>,
}
