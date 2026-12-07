//! the app CLI

use std::{path::PathBuf, process::ExitCode};

use clap::Parser;
use eyre::Result;

use crate::commands::{Command, Run};

// TODO :
/// exit code of `check --exit-code` when an update is available
//pub const EXIT_UPDATE_AVAILABLE: u8 = 3;
/// exit code of `update` when we failed to update one of the pins
//pub const EXIT_PARTIAL_UPDATE: u8 = 1;

/// the actual CLI arguments
#[derive(Parser)]
#[command(version, about)]
pub struct Cli {
    /// manifest, default to "sources.json" in the running directory
    #[arg(short = 'c', long, env = "NURL_CHANNEL_MANIFEST", default_value = "sources.json")]
    pub manifest: PathBuf,

    #[command(subcommand)]
    pub command: Command,
}

impl Cli {
    /// run the selected command
    /// TODO: map Outcome to EXIT_* codes (design decision, left to the owner)
    pub fn run() -> Result<ExitCode> {
        let cli = Self::parse();
        let _outcome = cli.command.run(&cli)?;
        Ok(ExitCode::SUCCESS)
    }
}
