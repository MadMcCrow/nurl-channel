//! the content of the manifest file
//!
//! On disk, two sections:
//!  - `sources` : what the user wants (can be written by hand)
//!  - `status`  : what was resolved (written by `update`)

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use eyre::{Result, WrapErr, eyre};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::manifest::format::Format;
use crate::manifest::schema::{SCHEMA_VERSION, migrate};
use crate::manifest::{Entry, Pin};
use crate::output::Output;

/// the hand-writable part of an entry
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Spec {
    #[serde(flatten)]
    source: Pin,
    /// defaults to `<name>.nix` next to the manifest
    #[serde(skip_serializing_if = "Option::is_none")]
    output: Option<Output>,
}

/// the generated part of an entry
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct State {
    fetched: Option<String>,
    last_updated: u64,
    last_notified: u64,
}

/// the file layout
#[derive(Debug, Serialize, Deserialize)]
struct Raw {
    #[serde(default)]
    schema: u32,
    #[serde(default)]
    sources: BTreeMap<String, Spec>,
    #[serde(default)]
    status: BTreeMap<String, State>,
}

/// The manifest content
#[derive(Debug)]
pub struct Content {
    /// each entry, by name
    map: BTreeMap<String, Entry>,

    /// version to use
    schema: u32,
}

impl Content {
    pub fn new() -> Self {
        Self {
            map: BTreeMap::new(),
            schema: SCHEMA_VERSION,
        }
    }

    /// parse the file. `dir` is the manifest directory (default place of outputs)
    /// returns true if the content was migrated and must be saved
    pub fn import(text: &str, dir: &Path, format: &Format) -> Result<(Self, bool)> {
        let mut value: Value = format.parse(text).wrap_err("error parsing the manifest")?;
        let migrated = migrate(&mut value)?;
        let Raw {
            schema,
            sources,
            status,
        } = serde_json::from_value(value).wrap_err("error reading the manifest")?;

        let map = sources
            .into_iter()
            .map(|(name, spec)| {
                let state = status.get(&name).cloned().unwrap_or_default();
                let output = spec
                    .output
                    .unwrap_or_else(|| Output::new_default(dir.join(format!("{name}.nix"))));
                let entry = Entry {
                    source: spec.source,
                    fetched: state.fetched,
                    last_updated: state.last_updated,
                    last_notified: state.last_notified,
                    output,
                };
                (name, entry)
            })
            .collect();
        Ok((Self { map, schema }, migrated))
    }

    /// serialize to the two-section layout
    pub fn export(&self) -> Result<String> {
        let mut sources = BTreeMap::new();
        let mut status = BTreeMap::new();
        for (name, entry) in &self.map {
            sources.insert(
                name.clone(),
                Spec {
                    source: entry.source.clone(),
                    output: Some(entry.output.clone()),
                },
            );
            status.insert(
                name.clone(),
                State {
                    fetched: entry.fetched.clone(),
                    last_updated: entry.last_updated,
                    last_notified: entry.last_notified,
                },
            );
        }
        let raw = Raw {
            schema: self.schema.clone(),
            sources,
            status,
        };
        Ok(serde_json::to_string_pretty(&raw)?)
    }

    /// all the source names
    pub fn keys(&self) -> Vec<&str> {
        self.map.keys().map(|x| x.as_ref()).collect()
    }

    /// all the files we write to
    pub fn outputs(&self) -> Vec<PathBuf> {
        self.map
            .values()
            .map(|e| <Output as Into<PathBuf>>::into(e.output.clone()))
            .collect()
    }

    pub fn remove(&mut self, name: &str) -> Result<Entry> {
        if !self.map.contains_key(name) {
            return Err(eyre!("entry {name} does not exist"));
        }
        self.map
            .remove(name)
            .ok_or_else(|| eyre::eyre!("could not remove entry {name}"))
    }

    pub fn insert(&mut self, name: &str, entry: Entry) -> Result<&Entry> {
        if self.map.contains_key(name) {
            return Err(eyre!("entry {name} already exists"));
        }
        self.map.insert(name.to_owned(), entry);
        let inserted = self.map.get(name);
        inserted.ok_or(eyre!("failed to retrieve {name}"))
    }

    /// find an entry
    pub fn find(&self, name: &str) -> Result<&Entry> {
        self.map
            .get(name)
            .ok_or_else(|| eyre!("unknown source: {name}"))
    }

    /// we do not allow updating manually the entry. this is a helper
    pub fn find_mut(&mut self, name: &str) -> Result<&mut Entry> {
        self.map
            .get_mut(name)
            .ok_or_else(|| eyre!("unknown source: {name}"))
    }
}
