//! main functions for operations

// see manifest::Content
// #![feature(map_try_insert)]

mod app;
mod manifest;
mod output;
mod sources;

use eyre::{Result, eyre};
use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

use crate::{
    app::{Outcome, Status},
    manifest::{Entry, Manifest, Pin},
    output::Output,
    sources::Source,
};

// re-export the app
pub use crate::app::App;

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
    let entry = manifest.find(name)?;
    let latest = entry.source.latest()?;
    let output = &entry.output;
    if entry.fetched.as_deref() == Some(latest.as_str()) && output.exists() {
        Ok(Status::UpToDate)
    } else {
        Ok(Status::UpdateAvailable)
    }
}

/// update a single pin
pub fn update_pin(manifest: &mut Manifest, name: &str) -> Result<Outcome> {
    let entry = manifest.update(name, None /* no forced revision */)?;
    let new_ref = entry
        .fetched
        .as_ref()
        .expect("failed to update entry revision");
    Ok(Outcome::Updated(new_ref.to_string()))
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
