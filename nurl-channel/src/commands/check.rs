//! Check a source or all sources for update
use clap::Args;
use eyre::Result;

use super::run::Run;

use crate::{
    Mult,
    cli::Cli,
    manifest::{Manifest, Outcome},
    sources::Source,
};

/// Check subcommand
#[derive(Debug, Clone, Args)]
pub struct Check {
    /// only this source
    pub name: Option<String>,

    /// exit with code 3 when an update is available
    #[arg(long)]
    pub exit_code: bool,
}

impl Run for Check {
    /// run command : check one source or all
    fn run(&self, cli: &Cli) -> Result<Outcome<String>> {
        let manifest = Manifest::load(cli.manifest.clone(), None)?;
        let names: Mult<&str> = match self.name.as_deref() {
            Some(n) => vec![n],
            None => manifest.names(),
        }
        .into();
        let entries = manifest.check(names)?;
        let message = entries
            .iter()
            .map(|e| {
                format!(
                    "{0} : new version available({1})",
                    e.name,
                    e.record
                        .source
                        .latest()
                        .unwrap_or_else(|_| "no-rev".to_string())
                )
            })
            .collect::<Vec<_>>()
            .join("\n");
        Ok(Outcome::NoChange(message))
    }
}
