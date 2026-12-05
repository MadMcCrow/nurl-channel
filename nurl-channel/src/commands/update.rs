//! update a named source, or all sources at once

use clap::Args;
use eyre::Result;

use super::{Outcome, Run};
use crate::cli::Cli;

#[derive(Debug, Clone, Args)]
pub struct Update {
    /// only this source
    name: Option<String>,
}

impl Run for Update {
    /// run command : update one source or all
    fn run(&self, cli: &Cli) -> Result<Outcome> {
        let manifest = self.try_get_manifest_mut()?;
        // prepare parameter for the manifest function
        let names = self.name
            .map_or_else(|| manifest.names(), |x| vec![x])
            .map(|s| (s, None));
        let entries = manifest.update(names)?;
        let message = entries.map(|e| format!("{0}: updated to {1}", e.name, e.record.fetched.or("no-rev"))).join("\n");
        Ok(Outcome::Updated(message))
    }
}
