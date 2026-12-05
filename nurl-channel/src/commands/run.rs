//! run trait for commands

use eyre::Result;

use crate::cli::Cli;

/// did the command change the manifest/option
/// more verbose that a simple bool
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    NoChange(String),
    Updated(String),
}

/// trait for building commands
pub trait Run {
    fn run(&self, cli: &Cli) -> Result<Outcome>;
}
