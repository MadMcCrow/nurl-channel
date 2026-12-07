//! all commands
mod add;
mod check;
mod run;
mod update;

use clap::Subcommand;
use eyre::Result;

use crate::cli::Cli;
use crate::manifest::Outcome;

pub use add::{Add, AddSource};
pub use check::Check;
pub use run::Run;
pub use update::Update;

#[derive(Debug, Clone, Subcommand)]
pub enum Command {
    /// add a new source
    Add(Add),
    /// show which sources have a new version
    Check(Check),
    /// fetch new versions and update output
    Update(Update),
}

impl Run for Command {
    fn run(&self, cli: &Cli) -> Result<Outcome<String>> {
        match self {
            Self::Add(cmd) => cmd.run(cli),
            Self::Check(cmd) => cmd.run(cli),
            Self::Update(cmd) => cmd.run(cli),
        }
    }
}
