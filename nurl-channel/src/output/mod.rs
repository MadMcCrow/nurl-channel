//! trait to write to a nix expression

use std::path::PathBuf;
use crate::{ write_atomic, sources::Source};

/// wrap a text in a nix function.
fn wrap_nix_function(fetcher : String ) -> String {
    format!(
        "{{pkgs,...}} :\nwith pkgs;\n{}",
        fetcher
    )
}

use eyre::Result;

mod fetch;
use fetch::fetch_expression;

/// A type we can export.
pub trait Output {

    /// get the revision to output
    fn revision(&self) -> Result<String>;

    /// get the revision to output
    fn source(&self) -> &impl Source;

    /// get the output path
    fn filepath(&self) -> &PathBuf;

    /// given a source, produce the output
    fn write(&self) -> Result<()> {
        let text = fetch_expression(self.source(), &self.revision()?)?;
        write_atomic(&self.filepath(), &wrap_nix_function(text))
    }
}
