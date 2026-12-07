//! the app CLI

use std::{path::PathBuf, process::ExitCode};

use clap::Parser;
use eyre::Result;

use crate::commands::{Command, Run};
use crate::manifest::Outcome;

/// the actual CLI arguments
#[derive(Parser)]
#[command(version, about)]
pub struct Cli {
    /// manifest, default to "sources.json" in the running directory
    #[arg(
        short = 'c',
        long,
        env = "NURL_CHANNEL_MANIFEST",
        default_value = "sources.json"
    )]
    pub manifest: PathBuf,

    #[command(subcommand)]
    pub command: Command,
}

impl Cli {
    /// run the selected command
    /// TODO: map Outcome to EXIT_* codes
    pub fn run() -> Result<ExitCode> {
        let cli = Self::parse();
        let outcome = cli.command.run(&cli)?;
        if matches!(outcome, Outcome::Change(_)) {
            println!("manifest {} updated", cli.manifest.display());
        }
        Ok(ExitCode::SUCCESS)
    }
}
