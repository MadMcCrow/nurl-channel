//! call nurl-lib

use crate::sources::Source;
use clap::Parser;
use eyre::Result;
use nurl::cli::Opts;

/// call nurl with source and revisiob
pub fn fetch_expression(source: &impl Source, revision: &str) -> Result<String> {
    // create a chain from arguments
    let args = source.nurl_args(revision);
    let argv = std::iter::once("nurl".to_owned()).chain(args.iter().cloned());
    nurl::nurl(Opts::try_parse_from(argv)?)
}
