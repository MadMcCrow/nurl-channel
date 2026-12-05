//! Check a source or all sources for update
use clap::Args;
use eyre::Result;

use super::{Outcome, Run};
use crate::cli::Cli;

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
    /// run command : update one source or all
    fn run(&self, cli: &Cli) -> Result<Outcome> {
        let manifest = self.try_get_manifest()?;
        // prepare parameter for the manifest function
        let names = self.name
            .map_or_else(|| manifest.names(), |x| vec![x])
            .map(|s| (s, None));
        let entries = manifest.check(names)?;
        let message = entries.map(|e| format!("{0} : new version available({1})", e.name, e.record.source.latest().or("no-rev"))).join("\n");
        Ok(Outcome::NoChange(message))
    }
}
