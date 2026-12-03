//! the content of the manifest file
//!
//! On disk, two sections:
//!  - `sources` : what the user wants (can be written by hand)
//!  - `status`  : what was resolved (written by `update`)

use std::{
    collections::BTreeMap,
    path::{PathBuf},
    sync::RwLock,
};

use eyre::{Result, Report, eyre};
use rayon::prelude::*;

use crate::manifest::Entry;
use crate::output::Output;

use super::format::{Format, Text};
use super::schema::{Map, SCHEMA_VERSION};

/// The manifest content
#[derive(Debug)]
pub(super) struct Content {
    /// each entry, by name
    map: BTreeMap<String, RwLock<Entry>>,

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

    /// parse a string into a content
    /// serial operation
    /// returns true if the content was migrated and must be saved
    pub fn import(text: &str, format: &Format) -> Result<(Self, bool)> {
        let value = Text::parse(text, format)?;
        let (map, migrated) = Map::import(&value)?;
        // move to a locked entry
        Ok (( Self  {
             map : map.par_iter().map(|(n,entry)| (n.clone(), RwLock::new(entry.clone()))).collect(),
             schema : SCHEMA_VERSION,
        } , migrated ))
    }

    pub fn export(&self, format: &Format) -> Result<String> {
        let map: Map = Map{
                    inner : self.map
                    .iter()
                    .map(|(n, lock)| (n.clone(), lock.read().unwrap().clone()))
                    .collect(),
        schema : self.schema
    };
        let text = map.export()?;
        text.to_string(format)
    }

    /// all the source names
    pub fn keys(&self) -> Vec<&str> {
        self.map.keys().map(|x| x.as_ref()).collect()
    }

    /// all the files we write to
    pub fn outputs(&self) -> Vec<PathBuf> {
        self.map
            .values()
            .map(|e| <Output as Into<PathBuf>>::into(e.read().unwrap().output.clone()))
            .collect()
    }

    pub fn remove(&mut self, name: &str) -> Result<Entry> {
        if !self.map.contains_key(name) {
            return Err(eyre!("entry {name} does not exist"));
        }
        let removed_lock = self
            .map
            .remove(name)
            .ok_or_else(|| eyre::eyre!("could not remove entry {name}"))?;
        let removed = removed_lock.read().unwrap();
        Ok(removed.clone())
    }

    pub fn insert(&mut self, name: &str, entry: &Entry) -> Result<()> {
        if self.map.contains_key(name) {
            return Err(eyre!("entry {name} already exists"));
        }
        self.map.insert(name.to_owned(), RwLock::new(entry.clone()));
        // checj we can later retrieve it :
        self.find_or(name, eyre!("failed to retrieve {name}"))?;
        Ok(())
    }

    fn find_or(&self, name: &str, err: Report) -> Result<Entry> {
        let entry = self
            .map
            .get(name)
            .ok_or_else(|| err)?
            .read()
            .unwrap()
            .clone();
        Ok(entry)
    }

    /// find an entry
    pub fn find(&self, name: &str) -> Result<Entry> {
        self.find_or(name, eyre!("unknown source: {name}"))
    }

    /// we do not allow updating manually the entry. this is a helper
    pub fn set(&mut self, name: &str, entry: &Entry) -> Result<()> {
        let lock = self
            .map
            .get_mut(name)
            .ok_or_else(|| eyre!("unknown source: {name}"))?;
        let mut value = lock.write().unwrap();
        *value = entry.clone();
        Ok(())
    }
}
