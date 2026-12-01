//! an entry in the manifest file

use eyre::Result;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use crate::manifest::Pin;
use crate::output::Output;
use crate::sources::Source;
use crate::timestamp;

/// One entry of the sources file
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entry {
    #[serde(flatten)]
    pub source: Pin,
    /// what was fetched last
    #[serde(default)]
    pub fetched: Option<String>,
    //
    #[serde(default)]
    pub last_updated: u64,
    //
    #[serde(default)]
    pub last_notified: u64,
    // where the file is saved
    #[serde(default)]
    pub output: Output,
}

impl Entry {
    /// CTR
    pub fn new(source: Pin, output: Option<impl Into<Output>>) -> Self {
        let rev = source.latest();
        Self {
            source: source.clone(),
            fetched: match rev {
                Ok(x) => Some(x),
                _ => None,
            },
            last_updated: timestamp(), // right when creating it
            last_notified: 0,          //UNIX_EPOCH -> 1/1/70 -> just like the nix store
            output: match output {
                Some(x) => x.into(),
                None => {
                    let filename = source.name();
                    Output::new_default(PathBuf::from(format!("{filename}.nix")))
                }
            },
        }
    }

    /// return true if updated, false otherwise, error if encountered a problem
    pub fn update(&mut self, rev: &Option<String>, force: bool) -> Result<bool> {
        // get new revision
        let new_rev = match rev {
            None => Some(self.source.latest()?),
            x => x.clone(),
        };
        // handle non forced case
        if !force {
            // skip when nothing changed and the file exists
            if self.fetched == new_rev && self.output.exists() {
                return Ok(false);
            }
        }
        // update and write output
        self.fetched = new_rev;
        self.last_updated = timestamp();
        self.write()?;
        Ok(true)
    }

    /// write the entry output, as is
    pub fn write(&self) -> Result<()> {
        self.output
            .write(&self.source, self.fetched.as_deref().unwrap_or(""))
    }
}
