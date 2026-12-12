//! Store the sources and the currently applied version in a json file
mod entry;
mod format;
mod pin;
mod schema;

// std
use std::{
    collections::{BTreeMap, btree_map},
    fs,
    path::PathBuf,
    sync::{RwLock, RwLockReadGuard, RwLockWriteGuard},
};

//deps
use eyre::{Report, Result, WrapErr, eyre};
use rayon::prelude::*;

// crate
use crate::output::Output;
use crate::sources::Source;
use crate::{Mult, timestamp, write_atomic};

// mods
pub use entry::{Entry, Outcome, Status};
use format::{Content, Format};
pub use pin::{Pin, Record};
use schema::{Map, SCHEMA_VERSION};

// use enum variants
use Outcome::{Change, NoChange};

/// default name of the manifest file
const MANIFEST_FILE: &str = "sources.json";

// type alias for shorter names
type ReadGuard<'a> = RwLockReadGuard<'a, Record>;
type WriteGuard<'a> = RwLockWriteGuard<'a, Record>;

/// fix a manifest file path
fn file_path(in_path: impl Into<PathBuf>) -> PathBuf {
    let path: PathBuf = in_path.into();
    // canonicalize fails if the file does not exist yet : keep the path as is
    let path = path.canonicalize().unwrap_or(path);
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
    pub fn load(in_path: impl Into<PathBuf>, format: Option<Format>) -> Result<Self> {
        let pb = file_path(in_path);
        if !pb.exists() {
            return Err(eyre!("path {} is not valid", pb.display()));
        }
        let format = format.unwrap_or_else(|| Format::from_path(&pb).unwrap_or(Format::Json));
        let outcome = Self::import(fs::read_to_string(&pb)?.as_str(), &format)?;
        let migrated = outcome.is_change();
        let mut result = outcome.into_inner();
        result.path = Some(pb);
        if migrated {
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

    /// parse a string into a manifest
    /// `Change` if the content was migrated and must be saved
    pub fn import(text: &str, format: &Format) -> Result<Outcome<Self>> {
        let value = Content::parse(text, format)?;
        let (map, migrated) = Map::import(&value)?;
        let schema = map.schema;
        let manifest = Self {
            path: None,
            map: map
                .par_iter()
                .map(|(n, r)| (n.clone(), RwLock::new(r.clone())))
                .collect(),
            schema,
        };
        Ok(if migrated {
            Change(manifest)
        } else {
            NoChange(manifest)
        })
    }

    pub fn export(&self, format: &Format) -> Result<String> {
        let map: Map = Map {
            inner: self
                .map
                .iter()
                .map(|(n, lock)| (n.clone(), lock.read().unwrap().clone()))
                .collect(),
            schema: self.schema,
        };
        let text = map.export()?;
        text.to_string(format)
    }

    /// write the file
    pub fn save(&self) -> Result<()> {
        let path = &self
            .path
            .clone()
            .ok_or_else(|| eyre!("no path for manifest"))?;
        let text = self.export(&Format::from_path(path).unwrap_or(Format::Json))?;
        write_atomic(path, &text).wrap_err_with(|| format!("writing {}", path.display()))
    }

    /// read an entry (and copy it)
    pub fn find(&self, name: &str) -> Result<Entry> {
        self.find_or(name, eyre!("could not find entry {name}"))
            .map(|x| Entry::try_new(name, &x))?
    }

    /// helper for finding entries
    fn find_or(&self, name: &str, err: Report) -> Result<ReadGuard<'_>> {
        let rec = self
            .map
            .get(name)
            .ok_or(err)?
            .read()
            .map_err(|_| eyre!("could not read Record {name}"))?;
        Ok(rec)
    }

    /// mutable equivalent of `find_or`
    #[allow(dead_code)]
    fn find_or_mut(&mut self, name: &str, err: Report) -> Result<WriteGuard<'_>> {
        let rec = self
            .map
            .get_mut(name)
            .ok_or(err)?
            .write()
            .map_err(|_| eyre!("could not edit Record {name}"))?;
        Ok(rec)
    }

    /// Check that a pin has an update.
    /// `Some(entry)` if an update is available
    fn check_one(&self, name: &str) -> Result<Option<Entry>> {
        let ro = self.find_or(name, eyre!("failed to retrieve {name}"))?;
        let rec = &*ro;
        let res = Entry::try_new(name, rec)?;
        match res.status() {
            Status::UpToDate(_) => Ok(None),
            Status::UpdateAvailable(_, _) => Ok(Some(res)),
            Status::InvalidOutput(exists) => {
                if exists {
                    Err(eyre!("invalid output for {name} (file exists)"))
                } else {
                    Err(eyre!("invalid output for {name} (file missing)"))
                }
            }
        }
    }

    /// entries that have an update available
    pub(crate) fn check(&self, names: Mult<&str>) -> Result<Mult<Entry>> {
        let results = names
            .par_iter()
            .map(|n| self.check_one(n))
            .collect::<Result<Vec<Option<Entry>>>>()?;
        Ok(results.into_iter().flatten().collect())
    }

    /// implementation function for a single entry
    /// takes `&self` : the `RwLock` gives the interior mutability (needed by rayon)
    ///
    /// * `name` - the name of the entry we want to edit
    /// * `op`   - closure to edit the entry
    pub fn edit(
        &self,
        name: &str,
        op: impl Fn(&mut Record) -> Result<()>,
    ) -> Result<Outcome<Entry>> {
        let mut rec = self
            .map
            .get(name)
            .ok_or_else(|| eyre!("failed to retrieve {name}"))?
            .write()
            .map_err(|_| eyre!("could not edit Record {name}"))?;
        let prev_rec = rec.clone();
        op(&mut rec)?;
        let entry = Entry::try_new(name, &rec)?;
        if prev_rec != *rec {
            Ok(Change(entry))
        } else {
            Ok(NoChange(entry))
        }
    }

    /// implementation function for a single entry
    /// takes `&self` : the `RwLock` gives the interior mutability (needed by rayon)
    ///
    /// * `name` - the name of the entry we want to update/edit
    /// * `rev` - optionally the revision to use. if not provided, we just update the entry to latest
    ///
    fn update_one(&self, name: &str, rev: Option<String>) -> Result<Outcome<Entry>> {
        self.edit(name, |rec| {
            // get new revision
            let new_rev = match &rev {
                None => rec.pin.latest()?,
                Some(x) => x.clone(),
            };
            let output = rec
                .pin
                .output()
                .ok_or_else(|| eyre!("no output for {name}"))?;
            // unless a revision is forced, skip when nothing changed and the file exists
            if rev.is_none() && rec.state.fetched.as_ref() == Some(&new_rev) && output.exists() {
                return Ok(());
            }
            // write output and update state
            output.write(&rec.pin, &new_rev)?;
            rec.state.fetched = Some(new_rev);
            rec.state.last_updated = timestamp();
            Ok(())
        })
    }

    /// update with revision parameters
    /// the result only holds the entries that changed
    pub(crate) fn update(
        &mut self,
        entries: Mult<(&str, Option<String>)>,
    ) -> Result<Outcome<Mult<Entry>>> {
        let results: Vec<Result<Outcome<Entry>>> = entries
            .par_iter()
            .map(|(n, v)| self.update_one(n, v.clone()))
            .collect();
        // keep the progress, even if one entry failed
        self.save()?;
        let mut changed = Vec::new();
        for result in results {
            if let Change(entry) = result? {
                changed.push(entry);
            }
        }
        let any = !changed.is_empty();
        let changed: Mult<Entry> = changed.into();
        Ok(if any {
            Change(changed)
        } else {
            NoChange(changed)
        })
    }

    /// add new sources. fails if a name is taken or a source cannot be fetched
    pub(crate) fn insert(&mut self, entries: Mult<Entry>) -> Result<Outcome<Mult<Entry>>> {
        for entry in &entries {
            match self.map.entry(entry.name.clone()) {
                btree_map::Entry::Occupied(_) => {
                    return Err(eyre!("Record {} already exists", entry.name));
                }
                btree_map::Entry::Vacant(e) => {
                    e.insert(RwLock::new(entry.record.clone()));
                }
            }
        }

        let to_update: Vec<(&str, Option<String>)> =
            entries.iter().map(|e| (e.name.as_str(), None)).collect();

        // TODO: if anything fails :
        // revert in memory
        self.update(to_update.into())
    }

    /// remove a source. fails if the name doesn't exist. return previous result
    pub fn remove(&mut self, name: &str) -> Result<Entry> {
        let removed_lock = self
            .map
            .remove(name)
            .ok_or_else(|| eyre!("Record {name} does not exist"))?;
        let removed = removed_lock.read().unwrap().clone();
        self.save()?;
        Ok(Entry {
            name: name.to_string(),
            record: removed,
        })
    }

    /// get the list of Record names
    pub fn names(&self) -> Vec<&str> {
        self.map.keys().map(std::convert::AsRef::as_ref).collect()
    }

    /// the files we write to
    pub fn outputs(&self) -> Vec<PathBuf> {
        self.map
            .values()
            .filter_map(|e| e.read().unwrap().pin.output().cloned())
            .map(<Output as Into<PathBuf>>::into)
            .collect()
    }

    /// get the owning directory
    pub fn dir(&self) -> PathBuf {
        self.path
            .as_deref()
            .and_then(|p| p.parent())
            .map_or_else(|| PathBuf::from("."), PathBuf::from)
    }
}
