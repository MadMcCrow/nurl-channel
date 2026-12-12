//! library for ourselve or othe apps

// ignore superfluous remarks
#![allow(
    clippy::option_if_let_else,
    clippy::significant_drop_tightening,
    clippy::iter_on_single_items,
    clippy::iter_on_empty_collections
)]

// mods
mod cli;
mod commands;
mod manifest;
mod output;
mod sources;

// std
use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

// deps
use eyre::{Result, eyre};
use rayon::prelude::*;

// ours
use crate::{
    manifest::{Entry, Manifest, Pin, Record},
    output::Output,
};

pub use cli::Cli;

/// One element or many. Always iterated, never converted.
pub(crate) enum Mult<T> {
    One(T),
    Many(Vec<T>),
}

impl<T> Mult<T> {
    pub const fn as_slice(&self) -> &[T] {
        match self {
            Self::One(e) => std::slice::from_ref(e),
            Self::Many(e) => e.as_slice(),
        }
    }
    /// sequential iterator
    pub fn iter(&self) -> std::slice::Iter<'_, T> {
        self.as_slice().iter()
    }
}

impl<T: Sync> Mult<T> {
    /// parallel iterator
    pub fn par_iter(&self) -> impl ParallelIterator<Item = &T> {
        self.as_slice().par_iter()
    }
}

impl<T> IntoIterator for Mult<T> {
    type Item = T;
    type IntoIter = std::iter::Chain<std::option::IntoIter<T>, std::vec::IntoIter<T>>;
    fn into_iter(self) -> Self::IntoIter {
        match self {
            Self::One(e) => Some(e).into_iter().chain(Vec::new()),
            Self::Many(e) => None.into_iter().chain(e),
        }
    }
}

impl<'a, T> IntoIterator for &'a Mult<T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl<T> From<T> for Mult<T> {
    fn from(value: T) -> Self {
        Self::One(value)
    }
}

impl<T> From<Vec<T>> for Mult<T> {
    fn from(value: Vec<T>) -> Self {
        Self::Many(value)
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
#[must_use]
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

/// check that an output name is valid.
/// TODO : add fixing name
/// TODO : add path equivalent
pub fn check_name(name: &str) -> Result<&str> {
    let valid = !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        && !name.starts_with('.');
    if valid {
        Ok(name)
    } else {
        Err(eyre!(
            "invalid source name {name:?} : use letters, digits, '-', '_' and '.'"
        ))
    }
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

/*
/// Check all pins, in parallel
/// return true if has updates, false otherwise
pub fn check(manifest: &Manifest, names: Vec<String>) -> Result<Vec<bool>> {
    let checks = manifest.check(name.into())?;
    TODO : filter names based by vec bool
}

/// Update multiple pins at once via parallelism
/// returns true if updates were done
pub fn update(manifest: &mut Manifest, names: Vec<String>) -> Result<bool> {
    // TODO
    Err(eyre!("not implemented"))
}
*/

/// add a new source to the state file. creates the directory and file if needed.
pub fn add(
    manifest: &mut Manifest,
    name: &str,
    mut source: Pin,
    output: impl Into<Output>,
) -> Result<()> {
    // the name becomes a file name
    *source.output_mut() = Some(output.into());
    manifest.insert(Mult::One(Entry::try_new(name, &Record::new(source))?))?;
    println!("{name}: added");
    Ok(())
}
