use crate::args::Args;
use anyhow::{Context, anyhow};
use std::{collections::HashSet, ffi::CString, path::PathBuf};

#[derive(Eq, PartialEq, Hash)]
enum PathSpec {
    Literal(PathBuf),
    Prefix(PathBuf),
}

impl PathSpec {
    fn literal(path: impl Into<PathBuf>) -> Self {
        let path = path.into();
        Self::Literal(path.canonicalize().unwrap_or(path))
    }
    fn prefix(path: impl Into<PathBuf>) -> Self {
        let path = path.into();
        Self::Prefix(path.canonicalize().unwrap_or(path))
    }
}

impl TryFrom<PathSpec> for String {
    type Error = anyhow::Error;

    fn try_from(path: PathSpec) -> anyhow::Result<Self> {
        match path {
            PathSpec::Literal(path) => Ok(format!(
                "    (literal \"{}\")\n",
                path.to_str().ok_or(anyhow!("invalid path"))?
            )),
            PathSpec::Prefix(path) => Ok(format!(
                "    (subpath \"{}\")\n",
                path.to_str().ok_or(anyhow!("invalid path"))?
            )),
        }
    }
}

pub struct Profile {
    profile: String,
}

impl Profile {
    pub fn new(args: &Args) -> anyhow::Result<Self> {
        let home_path = std::env::home_dir().unwrap_or_default();
        let home = home_path.to_str().unwrap_or("");
        let mut profile = format!(include_str!("profile.sb"), home = home);

        let read_pathspecs = args
            .read
            .iter()
            .map(|p| {
                if p.ends_with(std::path::MAIN_SEPARATOR) {
                    PathSpec::prefix(p)
                } else {
                    PathSpec::literal(p)
                }
            })
            .collect::<HashSet<_>>();

        if !read_pathspecs.is_empty() {
            profile.push_str("(allow file-read*\n");
            for pathspec in read_pathspecs {
                let s: String = pathspec.try_into()?;
                profile.push_str(&s);
            }
            profile.push_str(")\n");
        }

        let write_pathspecs = args
            .write
            .iter()
            .map(|p| {
                if p.ends_with(std::path::MAIN_SEPARATOR) {
                    PathSpec::prefix(p)
                } else {
                    PathSpec::literal(p)
                }
            })
            .collect::<HashSet<_>>();

        if !write_pathspecs.is_empty() {
            profile.push_str("(allow file-write* file-read*\n");
            for pathspec in write_pathspecs {
                let s: String = pathspec.try_into()?;
                profile.push_str(&s);
            }
            profile.push_str(")\n");
        }

        if args.dump_profile {
            eprintln!("{}", profile);
        }
        Ok(Self { profile })
    }
}

impl TryFrom<Profile> for CString {
    type Error = anyhow::Error;

    fn try_from(profile: Profile) -> anyhow::Result<Self, Self::Error> {
        CString::new(profile.profile).context("invalid profile")
    }
}
