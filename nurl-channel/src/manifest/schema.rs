//! import and export based on schema
use std::{
    collections::BTreeMap,
    ops::{Deref, DerefMut},
};

use eyre::{Result, WrapErr, bail, eyre};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::manifest::{Pin, Record};
use crate::output::Output;

use super::format::Content;

/// current schema version
pub(super) const SCHEMA_VERSION: u32 = 1;

type Migration = fn(&mut Value) -> Result<()>;

/// MIGRATIONS[n] upgrades version n to n+1
const MIGRATIONS: &[Migration] = &[
    |_| Ok(()), // 0 -> 1 : layout unchanged, only adds the version
];

/// the hand-writable part of a Record
/// (written in file)
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Spec {
    #[serde(flatten)]
    source: Pin,
    /// defaults to `<name>.nix` next to the manifest
    #[serde(skip_serializing_if = "Option::is_none")]
    output: Option<Output>,
}

/// the generated part of a Record
/// (written in file)
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct State {
    fetched: Option<String>,
    last_updated: u64,
    last_notified: u64,
}

/// What actually gets written in the file
#[derive(Debug, Serialize, Deserialize)]
struct Raw {
    #[serde(default)]
    schema: u32,
    #[serde(default)]
    sources: BTreeMap<String, Spec>,
    #[serde(default)]
    status: BTreeMap<String, State>,
}

#[derive(Clone)]
pub(super) struct Map {
    pub(super) inner: BTreeMap<String, Record>,
    pub(super) schema: u32,
}
impl Deref for Map {
    type Target = BTreeMap<String, Record>;
    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}
impl DerefMut for Map {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.inner
    }
}
impl FromIterator<(String, Record)> for Map {
    fn from_iter<I: IntoIterator<Item = (String, Record)>>(iter: I) -> Self {
        Self {
            inner: iter.into_iter().collect(),
            schema: SCHEMA_VERSION,
        }
    }
}

impl Map {
    /// upgrade `raw` to `SCHEMA_VERSION`. returns true if it changed
    fn migrate(raw: &mut Value) -> Result<bool> {
        // may want to change that
        if !raw.is_object() {
            bail!("manifest must be a JSON object");
        }
        let found = match raw.get("schema") {
            None => 0,
            Some(Value::String(s)) if s.is_empty() || s == "0." => 0,
            Some(v) => v
                .as_u64()
                .ok_or_else(|| eyre!("invalid schema field: {v}"))? as u32,
        };
        if found > SCHEMA_VERSION {
            bail!("manifest schema {found} is newer than supported ({SCHEMA_VERSION})");
        }
        for from in found..SCHEMA_VERSION {
            MIGRATIONS[from as usize](raw)
                .wrap_err_with(|| format!("migrating schema {from} -> {}", from + 1))?;
        }
        raw["schema"] = json!(SCHEMA_VERSION);
        Ok(found != SCHEMA_VERSION)
    }

    /// parse some value text into a `BTreeMap` useable by Content
    /// returns true if the content was migrated and must be saved
    pub(super) fn import(text: &Content) -> Result<(Self, bool)> {
        let mut value: Value = text.0.clone();
        let migrated = Self::migrate(&mut value)?;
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
                    .unwrap_or_else(|| Output::new_default(format!("{name}.nix")));
                // .unwrap_or_else(|| Output::new_default(dir.join(format!("{name}.nix"))));
                let rec = Record {
                    source: spec.source,
                    fetched: state.fetched,
                    last_updated: state.last_updated,
                    last_notified: state.last_notified,
                    output,
                };
                (name, rec)
            })
            .collect();
        Ok((Self { inner: map, schema }, migrated))
    }

    /// serialize
    /// build a Value (Content) that can be then formatted
    /// into different file format
    pub(super) fn export(&self) -> Result<Content> {
        let mut sources = BTreeMap::new();
        let mut status = BTreeMap::new();
        for (name, rec) in <BTreeMap<String, Record>>::iter(self) {
            sources.insert(
                name.clone(),
                Spec {
                    source: rec.source.clone(),
                    output: Some(rec.output.clone()),
                },
            );
            status.insert(
                name.clone(),
                State {
                    fetched: rec.fetched.clone(),
                    last_updated: rec.last_updated,
                    last_notified: rec.last_notified,
                },
            );
        }
        let raw = Raw {
            schema: self.schema,
            sources,
            status,
        };
        Ok(Content(serde_json::to_value(&raw)?))
    }
}
