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
    pub output: PathBuf,
}

impl Entry {
    /// CTR
    pub fn new(source: Pin, output: Option<PathBuf>) -> Self {
        let rev = source.latest();
        Self {
            source: source.clone(),
            fetched: match rev {
                Ok(x) => Some(x),
                _ => None,
            },
            last_updated: timestamp(), //UNIX_EPOCH -> 1/1/70 -> just like the nix store
            last_notified: 0,
            output: match output {
                Some(x) => x,
                None => {
                    let filename = source.name();
                    PathBuf::from(format!("{filename}.nix"))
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
}

/// Can export an entry to a sourceable file
impl Output for Entry {
    fn source(&self) -> &impl Source {
        &self.source
    }
    fn revision(&self) -> Result<String> {
        match &self.fetched {
            Some(x) => Ok(x.clone()),
            None => self.source.latest(),
        }
    }
    fn filepath(&self) -> &PathBuf {
        &self.output
    }
}
