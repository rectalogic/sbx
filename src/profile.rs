use crate::cli::{Action, Cli};
use anyhow::Context;
use std::{
    ffi::CString,
    fmt::{Display, Write},
    path::PathBuf,
};

#[derive(Eq, PartialEq, Hash, Clone, Debug)]
pub enum PathSpec {
    Literal(PathBuf),
    Prefix(PathBuf),
}

impl PathSpec {
    pub fn literal(path: impl Into<PathBuf>) -> Self {
        let path = path.into();
        Self::Literal(path.canonicalize().unwrap_or(path))
    }
    pub fn prefix(path: impl Into<PathBuf>) -> Self {
        let path = path.into();
        Self::Prefix(path.canonicalize().unwrap_or(path))
    }
}

impl Display for PathSpec {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PathSpec::Literal(path) => write!(f, "(literal \"{}\")", path.to_string_lossy()),
            PathSpec::Prefix(path) => write!(f, "(subpath \"{}\")", path.to_string_lossy()),
        }
    }
}

pub struct Profile {
    profile: String,
}

impl Profile {
    pub fn new(cli: &Cli) -> anyhow::Result<Self> {
        let mut profile = include_str!("sb/preamble.sb").to_owned();
        match &cli.action {
            Action::Allow { args, deny_network } => {
                profile.push_str(include_str!("sb/allow.sb"));
                write_section(
                    &mut profile,
                    "deny file-read-data (with message log-suffix)",
                    &args.deny_read,
                )?;
                write_section(
                    &mut profile,
                    "deny file-write* (with message log-suffix)",
                    &args.deny_write,
                )?;
                write_section(
                    &mut profile,
                    "allow file-read* (log-allow) (with message log-suffix)",
                    &args.allow_read,
                )?;
                write_section(
                    &mut profile,
                    "allow file-read* file-write* (log-allow) (with message log-suffix)",
                    &args.allow_write,
                )?;
                if *deny_network {
                    writeln!(
                        &mut profile,
                        "(deny system-socket (with message log-suffix))"
                    )?;
                    writeln!(
                        &mut profile,
                        "(deny network-outbound (with message log-suffix))"
                    )?;
                    writeln!(
                        &mut profile,
                        "(deny network-inbound (with message log-suffix))"
                    )?;
                }
            }
            Action::Deny {
                args,
                allow_network,
            } => {
                profile.push_str(include_str!("sb/deny.sb"));
                write_section(
                    &mut profile,
                    "allow file-read* (log-allow) (with message log-suffix)",
                    &args.allow_read,
                )?;
                write_section(
                    &mut profile,
                    "allow file-read* file-write* (log-allow) (with message log-suffix)",
                    &args.allow_write,
                )?;
                write_section(
                    &mut profile,
                    "deny file-read* (with message log-suffix)",
                    &args.deny_read,
                )?;
                write_section(
                    &mut profile,
                    "deny file-write* (with message log-suffix)",
                    &args.deny_write,
                )?;
                if *allow_network {
                    writeln!(&mut profile, "(system-network)")?;
                    writeln!(
                        &mut profile,
                        "(allow network-outbound (log-allow) (with message log-suffix))"
                    )?;
                    writeln!(
                        &mut profile,
                        "(allow network-inbound (log-allow) (with message log-suffix))"
                    )?;
                }
            }
        };

        if cli.dump_profile {
            eprintln!("{}", profile);
        }
        Ok(Self { profile })
    }
}

fn write_section(profile: &mut String, action: &str, paths: &[PathSpec]) -> anyhow::Result<()> {
    if !paths.is_empty() {
        writeln!(profile, "({action}")?;
        for pathspec in paths {
            writeln!(profile, "  {pathspec}")?;
        }
        writeln!(profile, ")")?;
    }
    Ok(())
}

impl TryFrom<Profile> for CString {
    type Error = anyhow::Error;

    fn try_from(profile: Profile) -> anyhow::Result<Self, Self::Error> {
        CString::new(profile.profile).context("invalid profile")
    }
}
