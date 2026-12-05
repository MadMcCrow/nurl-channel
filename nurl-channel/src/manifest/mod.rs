//! Store the sources and the currently applied version in a json file
mod format;
mod pin;
mod schema;

// std
use std::{
    collections::{btree_map, BTreeMap},
    fs,
    ops::{DerefMut, Deref},
    path::PathBuf,
    sync::{RwLock,RwLockReadGuard, RwLockWriteGuard},
};

//deps
use eyre::{Result, WrapErr, Report, eyre};
use oneormany::OneOrMany;
use rayon::prelude::*;

// crate
use crate::{Output, timestamp, write_atomic};
use crate::sources::Source;

// mods
use format::{Format, Content};
use schema::{SCHEMA_VERSION, Map};
use pin::Record;

// re-export
pub use pin::Pin;


/// default name of the manifest file
const MANIFEST_FILE: &str = "sources.json";

// type alias for shorter names
type ReadGuard<'a> = RwLockReadGuard<'a, Record>;
type WriteGuard<'a> = RwLockWriteGuard<'a, Record>;

/// fix a manifest file path
fn file_path(in_path: impl Into<PathBuf>) -> PathBuf {
    let path = in_path.into().canonicalize();
    if path.is_dir() {
        path.join(MANIFEST_FILE)
    } else {
        path
    }
}

/// The status of a manifest Entry
#[derive(Clone)]
pub enum Status {
    UpToDate(String),
    UpdateAvailable(/* old */ String,/* new */ String),
    InvalidOutput(/* exists */ bool),
}

/// a named struct to represent a pair in the manifest
pub struct Entry {
    pub name : String,
    pub record : Record,
}
type Entries = OneOrMany<Entry>;

impl Entry {
    pub fn new(name : &str, record : &Record) -> Self {
        Self {
            name : name.to_string(),
            record : record.clone(),
        }
    }
    pub fn status(&self) -> Status {
        let rec = self.record;
        let latest  : &str = rec.source.latest().map_or("", |s| &s);
        let current : &str = rec.fetched.map_or("", |s| &s);
        let output = &rec.output;
        if !output.exists() {
            Status::InvalidOutput(false)
        } else
        if output.check(&rec.source, current).is_err() {
            Status::InvalidOutput(true)
        } else
        if current == latest {
            Status::UpToDate(latest.to_string())
        } else {
            Status::UpdateAvailable(current.to_string(), latest.to_string())
        }
    }
}

/// a representation of a file that contains Sources
pub struct Manifest {
    /// Where it is
    pub path: Option<PathBuf>,

    /// each Record, by name
    map: BTreeMap<String, RwLock<Record>>,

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
             map : map.par_iter().map(|(n,Record)| (n.clone(), RwLock::new(Record.clone()))).collect(),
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
        let rec = self
            .map
            .get_mut(name)
            .ok_or(err)?
            .read()
            .map_err(|_| eyre!("could not read Record {name}"))?;
        Ok(rec)
    }
    /// mutable equivalent of find_or
    fn find_or_mut(&mut self, name: &str, err: Report) -> Result<WriteGuard> {
        let rec = self
            .map
            .get_mut(name)
            .ok_or(err)?
            .write()
            .map_err(|_| eyre!("could not edit Record {name}"))?;
        Ok(rec)
    }

    /// Check that a pin has an update
    fn check_one(&self, name: &str) -> Result<Option<Entry>> {
        let ro = self.find_or(name, eyre!("failed to retrieve {name}"))?;
        let rec = ro.deref();
        let res = Entry::new(name, rec);
        match res.status() {
            Status::UpToDate(current) => Ok(None),
            Status::UpdateAvailable(old, new) => Ok(Some(res)),
            Status::InvalidOutput(exists) => {
                if exists {
                    Err(eyre!("invalid output for {name} (file exists)"))
                } else
                {
                    Err(eyre!("invalid output for {name} (file missing)"))
                }
            }
        }
    }

    pub fn check(&self, names : OneOrMany<&str>) -> Result<Entries> {
        let results = names
            .into_many()
            .par_iter()
            .map(|n| self.check_one(n))
            .flat_map(Result::ok)
            .flatten()
            .collect::<Vec<_>>()
            .into();
        Ok(results)
    }

    /// implementation function for a single entry
    fn update_one(&mut self, name : &str, revision:Option<String>) -> Result<Entry> {
        let mut rec = self.find_or_mut(name, eyre!("failed to retrieve {name}"))?;
        rec.deref_mut().update(&revision, revision.is_some())?;
        Ok(Entry::new(name, rec.deref()))
    }

    /// update with revision parameters
    pub fn update(&mut self, entries: OneOrMany<(&str, Option<String>)>) -> Result<Entries> {
        let results = entries
            .into_many()
            .par_iter()
            .map(|(n,v)| self.update_one(n, v.clone()))
            .filter_map(Result::ok)
            .collect::<Vec<_>>()
            .into();
        self.save()?;
        Ok(results)
    }


    /// add a new source. fails if the name is taken or the source cannot be fetched
    /// the manifest is only saved once the output has been written
    pub fn insert(&mut self, entries: OneOrMany<(&str,&Record)> ) -> Result<Entries> {

            for (name, source) in entries.iter() {
                match self.map.entry(name.to_string()) {
                    btree_map::Entry::Occupied(_) => {
                        return Err(eyre!("Record {name} already exists"));
                    }
                    btree_map::Entry::Vacant(e) => {
                        e.insert(RwLock::new(rec.clone()));
                    }
                }
            }

        let update_entries = entries
                .into_many()
                .par_iter()
                .map(|(k, _v)| (*k, None))
                .collect::<Vec<_>>()
                .into();

        let result = self.update(update_entries)?;
        self.save()?;
        // TODO: if anything fails :
        // revert in memory
        Ok(result)
    }

    /// make sure it has been notified
    fn notified_one(&mut self, name: &str) -> Result<Entry> {
        let mut rec = self.find_or_mut(name, eyre!("notifying failed : cannot retrieve {name}"))?;
        rec.last_notified = timestamp();
        Ok(Entry::new(name, rec.deref()))
    }

    fn notified(&mut self, names: OneOrMany<&str> ) -> Result<OneOrMany<Entry>> {
        let results = names
            .into_many()
            .par_iter()
            .map(|n| self.notified_one(n))
            .filter_map(Result::ok)
            .collect::<Vec<_>>()
            .into();
        self.save()?;
        Ok(results)
    }

    /// remove a source. fails if the name doesn't exist. return previous result
    pub fn remove(&mut self, name: &str) -> Result<Entry> {
        if !self.map.contains_key(name) {
            return Err(eyre!("Record {name} does not exist"));
        }
        let removed_lock = self
            .map
            .remove(name)
            .ok_or_else(|| eyre::eyre!("could not remove Record {name}"))?;
        let removed = removed_lock.read().unwrap().clone();
        self.save()?;
        Ok(Entry{name : name.to_string(), record : removed})
    }

    /// get the list of Record names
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

    /// get the owning directory
    pub fn dir(&self) -> PathBuf {

    }
}
