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
        let profile = match &cli.action {
            Action::Allow(args) => {
                let mut profile = include_str!("allow.sb").to_owned();
                write_section(&mut profile, "deny file-read*", &args.deny_read)?;
                write_section(&mut profile, "deny file-write*", &args.deny_write)?;
                write_section(&mut profile, "allow file-read*", &args.allow_read)?;
                write_section(
                    &mut profile,
                    "allow file-read* file-write*",
                    &args.allow_write,
                )?;
                profile
            }
            Action::Deny(args) => {
                let mut profile = include_str!("deny.sb").to_owned();
                write_section(&mut profile, "allow file-read*", &args.allow_read)?;
                write_section(
                    &mut profile,
                    "allow file-read* file-write*",
                    &args.allow_write,
                )?;
                write_section(&mut profile, "deny file-read*", &args.deny_read)?;
                write_section(&mut profile, "deny file-write*", &args.deny_write)?;
                profile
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
            writeln!(profile, "    {pathspec}")?;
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
