use clap::{ArgAction, Parser, ValueHint};

#[derive(Parser, Debug)]
#[command(version, about="Run command in a sandbox", long_about = None)]
pub struct Args {
    #[arg(short, long, help = "Dump sandbox profile")]
    pub dump_profile: bool,
    #[arg(
        short = 'r',
        long,
        value_hint = ValueHint::AnyPath,
        action = ArgAction::Append,
        help = "Allow reading the specified path. If it ends in / then allow all subpaths.",
    )]
    pub read: Vec<String>,
    #[arg(
        short = 'w',
        long,
        value_hint = ValueHint::AnyPath,
        action = ArgAction::Append,
        help = "Allow reading and writing the specified path. If it ends in / then allow all subpaths.",
    )]
    pub write: Vec<String>,
    #[arg(
        value_hint = ValueHint::CommandWithArguments,
        num_args = 1..,
        trailing_var_arg = true,
        help = "Command and arguments to execute in sandbox."
    )]
    pub command: Vec<String>,
}
