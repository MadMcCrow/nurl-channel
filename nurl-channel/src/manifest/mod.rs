//! Store the sources and the currently applied version in a json file

mod entry;
mod format;
mod pin;
mod schema;

use std::{
    collections::{btree_map, BTreeMap},
    fs,
    ops::{DerefMut, Deref},
    path::PathBuf,
    sync::{RwLock,RwLockReadGuard, RwLockWriteGuard},
};
use eyre::{Result, WrapErr, Report, eyre};
use oneormany::OneOrMany;
use rayon::prelude::*;

use crate::{Output, timestamp, write_atomic};

use format::{Format, Content};
use schema::{SCHEMA_VERSION, Map};

pub use pin::Pin;
pub use entry::Entry;

/// default name of the manifest file
const MANIFEST_FILE: &str = "sources.json";

// type alias for shorter names
type ReadGuard<'a> = RwLockReadGuard<'a, Entry>;
type WriteGuard<'a> = RwLockWriteGuard<'a, Entry>;


/// fix a manifest file path
fn file_path(in_path: impl Into<PathBuf>) -> PathBuf {
    let path = in_path.into();
    if path.is_dir() {
        path.join(MANIFEST_FILE)
    } else {
        path
    }
}


/// a representation of a file that contains Sources
pub struct Manifest {
    /// Where it is
    pub path: Option<PathBuf>,

    /// each entry, by name
    map: BTreeMap<String, RwLock<Entry>>,

    /// current version in use
    schema: u32,
}

impl Manifest {

    /// create new manifest object, from path
    fn new(in_path: impl Into<PathBuf>) -> Self {
        let path = file_path(in_path);
        Self {
            path: Some(path),
            map: BTreeMap::new(),
            schema: SCHEMA_VERSION,
        }
    }

    /// read from file, fails if file does not exist
    pub fn load(in_path: impl Into<PathBuf>, format : Option<Format>) -> Result<Self> {
        let pb = file_path(in_path);
        if !pb.exists() {
            return Err(eyre!("path {} is not valid", pb.display()));
        }
        let format = format.unwrap_or_else(|| Format::from_path(&pb).unwrap_or(Format::Json));
        let (result, migrated) = Self::import(
            fs::read_to_string(&pb)?.as_str(),
            &format)?;
        if migrated {
            // if we wanted to keep the old file without migrating it :
            // let mut bak = pb.as_os_str().to_owned();
            // bak.push(".bak");
            // fs::copy(&pb, PathBuf::from(bak))?;
            result.save()?;
        }
        Ok(result)
    }

    /// choose between load automatically
    pub fn load_or_new(in_path: impl Into<PathBuf>) -> Self {
        let pb = file_path(in_path);
        match Self::load(&pb, None) {
            Ok(x) => x, // pass
            Err(_) => Self::new(&pb),
        }
    }


    /// parse a string into a content
    /// serial operation
    /// returns true if the content was migrated and must be saved
    pub fn import(text: &str, format: &Format) -> Result<(Self, bool)> {
        let value = Content::parse(text, format)?;
        let (map, migrated) = Map::import(&value)?;
        Ok (( Self  {
             path : None,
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

    /// write the file
    pub fn save(&self) -> Result<()> {
        let path = &self.path.ok_or(eyre!("no path for manifest"))?;
        let text = self.export(&Format::from_path(path).unwrap_or(Format::Json))?;
        write_atomic(path, &text).wrap_err_with(|| format!("writing {}", path.display()))
    }

    /// helper for finding entries
    fn find_or(&self, name: &str, err: Report) -> Result<ReadGuard> {
        let entry = self
            .map
            .get_mut(name)
            .ok_or(err)?
            .read()
            .map_err(|_| eyre!("could not read entry {name}"))?;
        Ok(entry)
    }
    /// mutable equivalent of find_or
    fn find_or_mut(&mut self, name: &str, err: Report) -> Result<WriteGuard> {
        let entry = self
            .map
            .get_mut(name)
            .ok_or(err)?
            .write()
            .map_err(|_| eyre!("could not edit entry {name}"))?;
        Ok(entry)
    }

    /// implementation function for a single entry
    fn update_entry(&mut self, pair : (&str, Option<String>)) -> Result<Entry> {
        let (name, revision) = pair;
        let mut entry = self.find_or_mut(name, eyre!("failed to retrieve {name}"))?;
        entry.deref_mut().update(&revision, revision.is_some())?;
        Ok(entry.deref().clone())
    }

    /// add a new source. fails if the name is taken or the source cannot be fetched
    /// the manifest is only saved once the output has been written
    pub fn insert(&mut self, entries: OneOrMany<(&str, impl Into<Entry>)> ) -> Result<()> {
            for (name, entry) in entries.iter() {
                match self.map.entry(name.to_string()) {
                    btree_map::Entry::Occupied(_) => {
                        return Err(eyre!("entry {name} already exists"));
                    }
                    btree_map::Entry::Vacant(e) => {
                        e.insert(RwLock::new(entry.as_ref().into()));
                    }
                }
            }

            let update_entries = entries.into_many().par_iter()
                .map(|(k, _v)| (*k, None))
                .collect();

        self.update(update_entries)?;
        self.save()
    }

    /// update with revision parameters
    pub fn update(&mut self, entries: OneOrMany<(&str, Option<String>)>) -> Result<&OneOrMany<Entry>> {
        let results = entries
            .into_many()
            .par_iter()
            .map(|p| self.update_entry(p.clone()))
            .collect();
        self.save()?;
        results
    }

    /// make sure it has been notified
    pub fn notified(&mut self, name: &str) -> Result<&Entry> {
        {
            let mut entry = self.find_or_mut(name)?;
            entry.last_notified = timestamp();
        }
        self.save()?;
        self.find_or(name, eyre!("updating failed : cannot retrieve {name}"))
    }

    /// remove a source. fails if the name doesn't exist. return previous result
    pub fn remove(&mut self, name: &str) -> Result<()> {
        if !self.map.contains_key(name) {
            return Err(eyre!("entry {name} does not exist"));
        }
        let removed_lock = self
            .map
            .remove(name)
            .ok_or_else(|| eyre::eyre!("could not remove entry {name}"))?;
        let removed = removed_lock.read().unwrap();
        save_content(&self.content, &self.path)?;
        Ok(())
    }

    /// get the list of entry names
    pub fn names(&self) -> Vec<&str> {
        self.map.keys().map(|x| x.as_ref()).collect()
    }

    /// the files we write to
    pub fn outputs(&self) -> Vec<PathBuf> {
        self.map
            .values()
            .map(|e| <Output as Into<PathBuf>>::into(e.read().unwrap().output.clone()))
            .collect()
    }
}
