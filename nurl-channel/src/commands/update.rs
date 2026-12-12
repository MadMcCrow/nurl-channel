//! update a named source, or all sources at once

use clap::Args;
use eyre::Result;

use super::run::Run;
use crate::{
    cli::Cli,
    manifest::{Manifest, Outcome},
};

#[derive(Debug, Clone, Args)]
pub struct Update {
    /// only this source
    name: Option<String>,
}

impl Run for Update {
    /// run command : update one source or all
    fn run(&self, cli: &Cli) -> Result<Outcome<String>> {
        let mut manifest = Manifest::load(cli.manifest.clone(), None)?;
        // owned names: no borrow of `manifest` while it is updated
        let names: Vec<String> = match &self.name {
            Some(n) => vec![n.clone()],
            None => manifest.names().into_iter().map(String::from).collect(),
        };
        let targets: Vec<(&str, Option<String>)> =
            names.iter().map(|s| (s.as_str(), None)).collect();
        let outcome = manifest.update(targets.into())?;
        Ok(outcome.map(|entries| {
            entries
                .iter()
                .map(|e| {
                    format!(
                        "{0}: updated to {1}",
                        e.name,
                        e.record.state.fetched.as_deref().unwrap_or("no-rev")
                    )
                })
                .collect::<Vec<_>>()
                .join("\n")
        }))
    }
}
