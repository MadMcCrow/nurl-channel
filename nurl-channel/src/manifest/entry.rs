//! Define tools for manifest operations

use super::pin::Record;
use crate::check_name;
use crate::sources::Source;
use eyre::Result;

/// The status of a manifest Entry
#[derive(Clone)]
pub enum Status {
    UpToDate(String),
    UpdateAvailable(/* old */ String, /* new */ String),
    InvalidOutput(/* exists */ bool),
}

/// did the command change the manifest/output ?
/// more verbose than a simple bool
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome<T> {
    Change(T),
    NoChange(T),
}

impl<T> Outcome<T> {
    pub const fn is_change(&self) -> bool {
        matches!(self, Self::Change(_))
    }

    pub const fn unwrap(&self) -> &T {
        match self {
            Self::NoChange(x) | Self::Change(x) => x,
        }
    }

    pub fn into_inner(self) -> T {
        match self {
            Self::NoChange(x) | Self::Change(x) => x,
        }
    }

    pub fn result(self) -> Result<T> {
        Ok(self.into_inner())
    }

    pub fn map<U>(self, f: impl FnOnce(T) -> U) -> Outcome<U> {
        match self {
            Self::Change(x) => Outcome::Change(f(x)),
            Self::NoChange(x) => Outcome::NoChange(f(x)),
        }
    }
}

/// a named struct to represent a pair in the manifest
pub struct Entry {
    pub name: String,
    pub record: Record,
}

impl Entry {
    pub fn try_new(name: &str, record: &Record) -> Result<Self> {
        Ok(Self {
            name: check_name(name)?.to_string(),
            record: record.clone(),
        })
    }

    pub fn status(&self) -> Status {
        let rec = &self.record;
        let latest = rec.pin.latest().unwrap_or_default();
        let current = rec.state.fetched.clone().unwrap_or_default();
        let Some(output) = rec.pin.output() else {
            return Status::InvalidOutput(false);
        };
        if !output.exists() {
            Status::InvalidOutput(false)
        } else if output.check(&rec.pin, &current).is_err() {
            Status::InvalidOutput(true)
        } else if current == latest {
            Status::UpToDate(latest)
        } else {
            Status::UpdateAvailable(current, latest)
        }
    }
}
