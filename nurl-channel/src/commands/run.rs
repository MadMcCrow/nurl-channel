//! run trait for commands

use crate::{cli::Cli, manifest::Outcome};
use eyre::Result;

/// trait for building commands
pub trait Run {
    fn run(&self, cli: &Cli) -> Result<Outcome<String>>;
}
