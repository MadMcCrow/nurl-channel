//! nurl-channel : follow sources, and write the nurl fetcher file for each.

use nurl_channel::Cli;
use std::process::ExitCode;

fn main() -> ExitCode {
    match Cli::run() {
        Ok(code) => code,
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::FAILURE
        }
    }
}
