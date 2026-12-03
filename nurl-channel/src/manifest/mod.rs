//! Store the sources and the currently applied version in a json file

mod content;
mod entry;
mod format;
mod pin;
mod schema;


use std::{
    fs,
    path::PathBuf,
};
use eyre::{Result, WrapErr, eyre};

use crate::{timestamp, write_atomic};

use content::Content;
pub use entry::Entry;
use format::Format;
pub use pin::Pin;

/// default name of the manifest file
const MANIFEST_FILE: &str = "sources.json";

/// fix a manifest file path
fn file_path(in_path: impl Into<PathBuf>) -> PathBuf {
    let path = in_path.into();
    if path.is_dir() {
        path.join(MANIFEST_FILE)
    } else {
        path
    }
}

/// write the file
fn save_content(content: &Content, path: &PathBuf) -> Result<()> {
    let text = content.export(&Format::from_path(path).unwrap_or(Format::Json))?;
    write_atomic(path, &text).wrap_err_with(|| format!("writing {}", path.display()))
}

/// a representation of a file that contains Sources
pub struct Manifest {
    /// Where it is
    pub path: PathBuf,
    /// what it contains
    content: Content,
}
impl Manifest {
    // create new manifest
    pub fn new(in_path: impl Into<PathBuf>) -> Result<Self> {
        let path = file_path(in_path);
        fs::File::create_new(&path)?;
        Ok(Self {
            path: path,
            content: Content::new(),
        })
    }

    pub fn load_or_new(in_path: impl Into<PathBuf>) -> Result<Self> {
        let pb = file_path(in_path);
        match Self::load(&pb) {
            Ok(x) => Ok(x), // pass
            Err(_) => Self::new(&pb),
        }
    }

    /// read from file, fails if file does not exist
    pub fn load(in_path: impl Into<PathBuf>) -> Result<Self> {
        let pb = file_path(in_path);
        if !pb.exists() {
            return Err(eyre!("path {} is not valid", pb.display()));
        }
        let format = Format::from_path(&pb)?;
        let text = fs::read_to_string(&pb)?;
        // let dir = pb.parent().map(Path::to_path_buf).unwrap_or_default();
        let (content, migrated) = Content::import(&text, &format)?;
        if migrated {
            // if we wanted to keep the old file without migrating it :
            // let mut bak = pb.as_os_str().to_owned();
            // bak.push(".bak");
            // fs::copy(&pb, PathBuf::from(bak))?;
            save_content(&content, &pb)?;
        }
        Ok(Self { path: pb, content })
    }

    /// the files we write to
    pub fn outputs(&self) -> Vec<PathBuf> {
        self.content.outputs()
    }

    /// shortcut
    pub fn find(&self, name: &str) -> Result<Entry> {
        self.content.find(name)
    }

    /// newly fetched pin
    pub fn update(&mut self, name: &str, revision: Option<String>) -> Result<Entry> {
        {
            let mut entry = self.content.find(name)?;
            entry.update(&revision, revision.is_some())?;
            self.content.set(name, &entry)?;
        }
        save_content(&self.content, &self.path)?;
        self.content
            .find(name)
            .wrap_err("updating failed : cannot retrieve {name}")
    }

    /// make sure it has been notified
    pub fn notified(&mut self, name: &str) -> Result<()> {
        {
            let mut entry = self.content.find(name)?.clone();
            entry.last_notified = timestamp();
            self.content.set(name, &entry)?;
        }
        save_content(&self.content, &self.path)?;
        Ok(())
    }

    /// add a new source. fails if the name is taken or the source cannot be fetched
    /// the manifest is only saved once the output has been written
    pub fn add(&mut self, name: &str, entry: impl Into<Entry>) -> Result<()> {
        let entry: Entry = entry.into();
        self.content.insert(name, &entry)?;
        if let Err(error) = entry.write() {
            // roll back the in-memory insert, nothing was saved yet
            self.content.remove(name)?;
            return Err(error);
        }
        save_content(&self.content, &self.path)
    }

    /// remove a source. fails if the name doesn't exist. return previous result
    pub fn remove(&mut self, name: &str) -> Result<()> {
        self.content.remove(name)?;
        save_content(&self.content, &self.path)?;
        Ok(())
    }

    /// get the list of entry names
    pub fn names(&self) -> Vec<&str> {
        self.content.keys()
    }
}
