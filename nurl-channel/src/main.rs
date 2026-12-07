//! nurl-channel : follow sources, and write the nurl fetcher file for each.

use std::process::ExitCode;
use nurl_channel::Cli;

fn main() -> ExitCode {
    match Cli::run() {
        Ok(code) => code,
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::FAILURE
        }
    }
}
