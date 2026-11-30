//! The `batch` command (issue #2): runs many commands from one file of JSON lines in a single
//! process. Only the registration is in place; a later task fills in what the command does.

use crate::cli::Global;
use crate::error::{Code, Error, Result};
use crate::output::Output;

/// The arguments of `batch`.
#[derive(clap::Args, Debug)]
pub struct Args {
    /// A file of JSON lines, one command per line as an array of its words, such as
    /// ["link", "DEC-012", "FND-007"]; - reads standard input
    #[arg(long, value_name = "file")]
    pub from: String,
}

/// Runs `batch`. Not available yet.
pub fn run(_args: &Args, _g: &Global) -> Result<Output> {
    Err(Error::new(
        Code::NotImplemented,
        "batch is not available yet",
    ))
}
