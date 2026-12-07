//! library for ourselve or othe apps

// mods
mod commands;
mod manifest;
mod output;
mod sources;
mod cli;

// std
use std::{
    collections::{HashMap, HashSet},
    fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

// deps
use eyre::{Result, eyre};
use oneormany::OneOrMany;
use rayon::prelude::*;

// ours
use crate::{
    manifest::{Entry, Manifest, Pin, Status, Outcome},
    output::Output,
};

/// using an enum avoids unnecessary heap allocations
/// used for :  Mult<&str>, Mult<Entries>, etc...
pub(crate) enum Mult<T> {
    One(T),
    Many(Vec<T>),
}

impl<T> Mult<T> {
    // creates sequential iterator
    pub fn iter(&self) -> impl Iterator<Item = &T> {
            match self {
                Self::One(e) => std::iter::once(e),
                Self::Many(e) => e.iter(),
            }
        }
    // create parallel iterator
    pub fn par_iter(&self) -> impl ParallelIterator<Item = &T> {
        match self {
            Self::One(e) => rayon::iter::once(e),
            Self::Many(e) => e.par_iter(),
        }
    }
}

// add support for collect
impl<T> FromIterator<T> for Mult<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let mut iter = iter.into_iter();
        match iter.next() {
            None => Self::Many(Vec::new()),
            Some(first) => match iter.next() {
                None => Self::One(first),
                Some(second) => {
                    let mut vec = vec![first, second];
                    vec.extend(iter);
                    Self::Many(vec)
                }
            },
        }
    }
}


/// generate a string to describe time of update/notify
pub fn timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("Error getting system time")
        .as_secs()
}

/// write in two steps : first write a temp file and then swap
pub fn write_atomic(path: &Path, text: &str) -> Result<()> {
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    fs::write(&tmp, format!("{}\n", text.trim_end()))?;
    fs::rename(&tmp, path)?;
    Ok(())
}

/// `.nix` files in `dir` that no source of the manifest writes to
pub fn find_orphans(manifest: &Manifest, dir: &Path) -> Result<Vec<PathBuf>> {
    let known: HashSet<PathBuf> = manifest
        .outputs()
        .iter()
        .filter_map(|p| fs::canonicalize(p).ok())
        .collect();
    let mut orphans = Vec::new();
    for item in fs::read_dir(dir)? {
        let path = item?.path();
        let is_nix = path.extension().is_some_and(|e| e == "nix");
        if is_nix && fs::canonicalize(&path).is_ok_and(|p| !known.contains(&p)) {
            orphans.push(path);
        }
    }
    orphans.sort();
    Ok(orphans)
}

/// Check that a pin has an update
pub fn check_pin(manifest: &Manifest, name: &str) -> Result<Status> {
    let checks : Result<OneOrMany<Entry>> = manifest.check(name.into());
    checks.map(|x| match x {
           OneOrMany::One(entry) => entry.status(),
           OneOrMany::Many(entries) => entries[0].status(),
       })
}

/// Check all pins, in parallel
/// return true if has updates, false otherwise
pub fn check(manifest: &Manifest, names: Vec<String>) -> Result<bool> {
    // check every pin in parallel
    let results: HashMap<&str, Result<Status>> = names
        .par_iter()
        .map(|x| (x.as_str(), check_pin(manifest, x)))
        .collect::<Vec<_>>()
        .into_iter()
        .collect();

    let has_updates = !results
        .par_iter()
        .filter(|(_, v)| matches!(v, Ok(Status::UpdateAvailable(_, _) )))
        .count()
        > 0;
    let has_errors = !results.par_iter().filter(|(_, v)| !v.is_ok()).count() > 0;
    // print changes :
    for (name, value) in &results {
        match value {
            Ok(Status::UpdateAvailable(_,_)) => println!("{name}: update available"),
            Err(x) => eprintln!("error : {name}, error fetching update :{x}"),
            _ => (),
        }
    }
    if has_errors {
        return Err(eyre!("Errors while checking updates"));
    }
    if has_updates {
        return Ok(true);
    }
    Ok(false)
}

/// update a single pin
pub fn update_pin(manifest: &mut Manifest, name: &str) -> Result<Option<String>> {
    // let prev = manifest.find(name).map(|x| x.record.fetched.or(Some("".to_string())))?;
    let to_update = (name, None /* no forced revision */);
    let entry = manifest.update(to_update.into())?.first();
    let new_ref = entry
        .fetched
        .as_ref()
        .expect("failed to update entry revision");
    Ok(Some(new_ref.to_string()))
}

/// Update multiple pins at once via parallelism
/// returns true if updates were done
pub fn update(manifest: &mut Manifest, names: Vec<String>) -> Result<bool> {
    let results: HashMap<&str, Result<Outcome>> = names
        .iter()
        .map(|x| (x.as_str(), update_pin(manifest, x.as_str())))
        .collect::<Vec<_>>()
        .into_iter()
        .collect();
    // parallel filter/count
    let updated = !results
        .par_iter()
        .filter(|(_, v)| !matches!(v, Ok(Outcome::NoChange(_))))
        .count()
        > 0;
    let errored = !results.par_iter().filter(|(_, v)| !v.is_ok()).count() > 0;
    // print changes :
    for (name, value) in &results {
        match value {
            Ok(Outcome::Updated(x)) => println!("{name}: updated to {x}"),
            Err(x) => eprintln!("error : {name}, error fetching update :{x}"),
            _ => (),
        }
    }
    if updated {
        return Ok(true);
    }
    if errored {
        return Err(eyre!("Errors while fetching updates"));
    }
    Ok(false)
}

/// add a new source to the state file. creates the directory and file if needed.
pub fn add_pin(
    manifest: &mut Manifest,
    name: &str,
    source: Pin,
    output: impl Into<Output>,
) -> Result<()> {
    // the name becomes a file name
    let valid = !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        && !name.starts_with('.');
    if !valid {
        return Err(eyre!(
            "invalid source name {name:?} : use letters, digits, '-', '_' and '.'"
        ));
    }
    manifest.add(name, Entry::new(source, Some(output.into())))?;
    println!("{name}: added");
    Ok(())
}
