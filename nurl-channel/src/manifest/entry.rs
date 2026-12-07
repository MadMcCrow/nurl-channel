//! Define tools for manifest operations

use eyre::Result;
use super::pin::Record;

/// The status of a manifest Entry
#[derive(Clone)]
pub enum Status {
    UpToDate(String),
    UpdateAvailable(/* old */ String,/* new */ String),
    InvalidOutput(/* exists */ bool),
}

/// did the command change the manifest/option
/// more verbose that a simple bool
/// If we were using unstable rust,
///  we could make it work with Try/FromResidual
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome<T> {
    Change(T),
    NoChange(T),
}

impl<T> Outcome<T> {
    /// get as result.
    /// when the try traits gets in stable it will be this
    pub fn result(&self) -> Result<T> {
        Ok(self.unwrap())
    }
    pub fn unwrap(&self) -> &T {
        match self {
            Self::NoChange(x) => x,
            Self::Updated(x) => x,
        }
    }
}



/// a named struct to represent a pair in the manifest
pub struct Entry {
    pub name : String,
    pub record : Record,
}

impl Entry {
    pub fn new(name : &str, record : &Record) -> Self {
        Self {
            name : name.to_string(),
            record : record.clone(),
        }
    }
    pub fn status(&self) -> Status {
        let rec = &self.record;
        let latest = rec.source.latest().unwrap_or_default();
        let current = rec.fetched.clone().unwrap_or_default();
        let output = &rec.output;
        if !output.exists() {
            Status::InvalidOutput(false)
        } else
        if output.check(&rec.source, &current).is_err() {
            Status::InvalidOutput(true)
        } else
        if current == latest {
            Status::UpToDate(latest)
        } else {
            Status::UpdateAvailable(current, latest)
        }
    }
}
