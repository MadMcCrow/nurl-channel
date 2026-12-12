//! How to write a Source in the manifest.

use std::collections::BTreeMap;

use eyre::Result;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::commands::AddSource;
use crate::output::Output;
use crate::sources::{Channel, Git, Source};

/// A source, as written in the manifest.
/// also the hand-writable part of a Record
/// allows to abstract the sources and de/serialize
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Pin {
    Git {
        #[serde(flatten)]
        source: Git,
        #[serde(skip_serializing_if = "Option::is_none")]
        output: Option<Output>,
    },
    Channel {
        #[serde(flatten)]
        source: Channel,
        #[serde(skip_serializing_if = "Option::is_none")]
        output: Option<Output>,
    },
}

impl Pin {
    /// where the file is saved
    pub const fn output(&self) -> Option<&Output> {
        match self {
            Self::Git { output, .. } | Self::Channel { output, .. } => output.as_ref(),
        }
    }

    pub const fn output_mut(&mut self) -> &mut Option<Output> {
        match self {
            Self::Git { output, .. } | Self::Channel { output, .. } => output,
        }
    }
}

impl Source for Pin {
    fn latest(&self) -> Result<String> {
        match self {
            Self::Git { source, .. } => source.latest(),
            Self::Channel { source, .. } => source.latest(),
        }
    }

    fn nurl_args(&self, latest: &str) -> Vec<String> {
        match self {
            Self::Git { source, .. } => source.nurl_args(latest),
            Self::Channel { source, .. } => source.nurl_args(latest),
        }
    }

    fn name(&self) -> &str {
        match self {
            Self::Git { source, .. } => source.name(),
            Self::Channel { source, .. } => source.name(),
        }
    }
}

impl From<AddSource> for Pin {
    fn from(source: AddSource) -> Self {
        match source {
            AddSource::Channel { url } => Self::Channel {
                source: Channel { url },
                output: None,
            },
            AddSource::Git { url, branch } => Self::Git {
                source: Git { url, branch },
                output: None,
            },
        }
    }
}

// serde requires a reference here
#[allow(clippy::trivially_copy_pass_by_ref)]
const fn is_zero(n: &u64) -> bool {
    *n == 0
}

/// the generated, program managed part of a record
/// (written in file)
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct State {
    /// what was fetched last
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fetched: Option<String>,
    /// last time (since EPOCH) that we updated this source
    #[serde(skip_serializing_if = "is_zero")]
    pub last_updated: u64,
    /// extra data, added by other programs
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub metadata: BTreeMap<String, Value>,
}

/// Record regroups the source and its current status
/// it is stored in the manifest at runtime
/// allows to abstract the sources and de/serialize
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    /// what we store
    pub pin: Pin,
    /// current status
    pub state: State,
}

impl Record {
    /// CTR
    pub fn new(pin: impl Into<Pin>) -> Self {
        Self {
            pin: pin.into(),
            state: State::default(),
        }
    }
}
