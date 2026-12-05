//! How to write a Source in the manifest.

use eyre::Result;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use crate::commands::AddSource;
use crate::output::Output;
use crate::sources::{Channel, Git, Source};
use crate::timestamp;

/// A source, as written in the manifest.
/// allows to abstract the sources and de/serialize
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Pin {
    Git(Git),
    Channel(Channel),
}

impl Source for Pin {
    fn latest(&self) -> Result<String> {
        match self {
            Self::Git(s) => s.latest(),
            Self::Channel(s) => s.latest(),
        }
    }

    fn nurl_args(&self, latest: &str) -> Vec<String> {
        match self {
            Self::Git(s) => s.nurl_args(latest),
            Self::Channel(s) => s.nurl_args(latest),
        }
    }

    fn name(&self) -> &str {
        match self {
            Self::Git(s) => s.name(),
            Self::Channel(s) => s.name(),
        }
    }
}
impl From<AddSource> for Pin {
    fn from(source: AddSource) -> Self {
        match source {
            AddSource::Channel { url } => Pin::Channel(Channel { url }),
            AddSource::Git { url, branch } => Pin::Git(Git { url, branch }),
        }
    }
}

/// Record regroups the source and its current status
/// it is stored in the manifest at runtime
/// allows to abstract the sources and de/serialize
#[derive(Debug, Clone)]
pub struct Record {
    /// what we store
    pub source: Pin,
    /// what was fetched last
    pub fetched: Option<String>,
    /// last time we updated source, 0 is UNIX_EPOCH
    pub last_updated: u64,
    /// last time we notified the user about source, 0 is UNIX_EPOCH
    pub last_notified: u64,
    /// where the file is saved
    pub output: Output,
}

impl Record {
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
