//! export a source to a path
use std::{
    path::PathBuf,
    fs,
};
use clap::Parser;
use eyre::{Result, eyre};
use nurl::cli::Opts;
use serde::{Deserialize, Serialize};
use crate::{sources::Source, write_atomic};

/// format helper
const FETCHER_REPLACE: &str = "[Fetcher]";

/// format like a `pkgs.callPackage XX.nix {}` importable nix function
const NIX_PACKAGE_FORMAT: &str = "{pkgs,...} :\nwith pkgs;\n[Fetcher]";

/// format like a `import XX.nix` source
const NIX_BUILTIN_FORMAT: &str = "builtins.[Fetcher]";

/// A type we can export
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "output", rename_all = "lowercase")]
pub enum Output {
    /// output to a pkgs fetcher
    Pkgs { path: PathBuf },
    /// output to a builtins fetcher
    Builtin { path: PathBuf },
}

/// defaults to an empty output name
impl Default for Output {
    fn default() -> Self {
        Self::Pkgs {
            path: PathBuf::default(),
        }
    }
}

impl Output {
    pub fn new_default(path: impl Into<PathBuf>) -> Self {
        Self::Pkgs { path: path.into() }
    }

    /// explicit default with CTR
    pub fn new(path: impl Into<PathBuf>, use_builtins: bool) -> Self {
        if use_builtins {
            Self::Builtin { path: path.into() }
        } else {
            Self::Pkgs { path: path.into() }
        }
    }

    fn filepath(&self) -> &PathBuf {
        match self {
            Output::Pkgs { path } | Output::Builtin { path } => path,
        }
    }

    pub fn exists(&self) -> bool {
        self.filepath().exists()
    }

    /// Call nurl with source and revision
    pub fn generate(&self, source: &impl Source, revision: &str) -> Result<String> {
        let mut args = source.nurl_args(revision);

        if matches!(self, Output::Builtin { .. }) {
            args.push("--only-builtins".to_owned());
        }

        let argv = std::iter::once("nurl".to_owned()).chain(args.iter().cloned());

        let fetcher = nurl::nurl(Opts::try_parse_from(argv)?)?;

        let result = match self {
            Output::Pkgs { .. } => NIX_PACKAGE_FORMAT.replace(FETCHER_REPLACE, &fetcher),
            Output::Builtin { .. } => NIX_BUILTIN_FORMAT.replace(FETCHER_REPLACE, &fetcher),
        };

        Ok(result)
    }

    /// given a source, produce the output
    pub fn write(&self, source: &impl Source, revision: &str) -> Result<()> {
        let text = self.generate(source, revision)?;
        write_atomic(self.filepath(), &text)
    }

    // check that the file correspond to the same output
    pub fn check(&self, source: &impl Source, revision: &str) -> Result<()> {
        let content = fs::read_to_string(&self.filepath())?;
        let text = self.generate(source, revision)?;
        if content.as_str() == text
        {
            Ok(())
        }
        else {
             Err(eyre!("invalid output : differs from what it should be"))
        }

    }
}

/// just return the inner path
impl From<Output> for PathBuf {
    fn from(output: Output) -> Self {
        match output {
            Output::Pkgs { path } | Output::Builtin { path } => path,
        }
    }
}
