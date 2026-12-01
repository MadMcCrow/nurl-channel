use eyre::{Result, WrapErr, bail, eyre};
use serde_json::{Value, json};

/// current schema version
pub(super) const SCHEMA_VERSION: u32 = 1;

type Migration = fn(&mut Value) -> Result<()>;

/// MIGRATIONS[n] upgrades version n to n+1
const MIGRATIONS: &[Migration] = &[
    |_| Ok(()), // 0 -> 1 : layout unchanged, only adds the version
];

/// upgrade `raw` to SCHEMA_VERSION. returns true if it changed
pub(super) fn migrate(raw: &mut Value) -> Result<bool> {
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
