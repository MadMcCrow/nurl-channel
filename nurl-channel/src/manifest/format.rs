//! formats for manifest formatting

use eyre::{Result, bail};
use serde_json::Value;
use std::path::Path;

#[derive(Clone, Copy)]
pub enum Format {
    Json,
    Toml,
    Yaml,
}

impl Format {
    pub fn from_path(path: &Path) -> Result<Self> {
        match path.extension().and_then(|e| e.to_str()) {
            Some("json") => Ok(Self::Json),
            Some("toml") => Ok(Self::Toml),
            Some("yaml" | "yml") => Ok(Self::Yaml),
            other => bail!("unsupported manifest format: {other:?}"),
        }
    }

    pub fn parse(self, text: &str) -> Result<Value> {
        Ok(match self {
            Self::Json => serde_json::from_str(text)?,
            Self::Toml => toml::from_str(text)?,
            Self::Yaml => serde_yaml_ng::from_str(text)?,
        })
    }

    pub fn emit(self, value: &Value) -> Result<String> {
        Ok(match self {
            Self::Json => serde_json::to_string_pretty(value)?,
            Self::Toml => toml::to_string_pretty(value)?,
            Self::Yaml => serde_yaml_ng::to_string(value)?,
        })
    }
}
