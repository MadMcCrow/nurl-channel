//! Command for adding a source

use std::path::PathBuf;

use clap::{Args, Subcommand};
use eyre::Result;

use super::run::Run;
use crate::{
    Mult,
    cli::Cli,
    manifest::{Manifest, Record, Outcome},
    output::Output,
};

/// The kind of source to add.
#[derive(Debug, Clone, Subcommand)]
pub enum AddSource {
    /// follow a channel link (tar file)
    Channel {
        /// channel link
        url: String,
    },
    /// follow a branch of a git repository
    Git {
        /// repository url
        url: String,
        /// branch to follow
        branch: String,
    },
}

/// add a new source
#[derive(Debug, Clone, Args)]
pub struct Add {
    /// name of the source
    name: String,
    /// git, or tarfile channel
    #[command(subcommand)]
    source: AddSource,
    /// default to <name>.nix
    output: Option<PathBuf>,
    /// write builtins.<fetcher> expressions instead of nixpkgs fetchers
    #[arg(
        short = 'b',
        long = "only-builtins",
        env = "NURL_CHANNEL_ONLY_BUILTINS"
    )]
    only_builtins: bool,
}

impl Run for Add {
    /// insert a new entry into manifest
    fn run(&self, cli: &Cli) -> Result<Outcome<&str>> {
        let mut manifest = Manifest::load_or_new(cli.manifest.clone());
        let output = self
            .output
            .clone()
            .unwrap_or_else(|| manifest.dir().join(format!("{}.nix", self.name)));
        let record = Record::new(
            self.source.clone().into(),
            Some(Output::new(output, self.only_builtins)),
        );
        let to_insert: Mult<(&str, &Record)> = (self.name.as_str(), &record).into();
        manifest.insert(to_insert)?;
        Ok(Outcome::Updated(format!("added new input {}", self.name)))
    }
}
