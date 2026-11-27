//! call nurl for a Source

use clap::Parser;
use nurl::cli::Opts;
use eyre::Result;
use crate::sources::Source;

/// run nurl as a library
fn fetcher_expression(args: &[String]) -> Result<String> {
    // create a chain from arguments
    let argv = std::iter::once("nurl".to_owned()).chain(args.iter().cloned());
    nurl::nurl(Opts::try_parse_from(argv)?)
}

/// wrap a text in a nix function.
fn wrap_nix_function(fetcher : String ) -> String {
    format!(
        "{{pkgs,...}} :\nwith pkgs;\n{{\n{}\n}}",
        fetcher
    )
}

/// given a source, produce the output
pub fn source_output(source : &impl Source, rev : &String) -> Result<String> {
    let expression = fetcher_expression(&source.nurl_args(rev))?;
    Ok(wrap_nix_function(expression))
}
