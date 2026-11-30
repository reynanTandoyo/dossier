//! The `retag` command (issue #1): renames a tag in every entry that carries it. Only the
//! registration is in place; a later task fills in what the command does.

use crate::cli::Global;
use crate::error::{Code, Error, Result};
use crate::output::Output;

/// The arguments of `retag`.
#[derive(clap::Args, Debug)]
pub struct Args {
    /// The tag to rename, in any case
    pub old: String,
    /// The new tag; when entries already carry it, the two tags are merged
    pub new: String,
}

/// Runs `retag`. Not available yet.
pub fn run(_args: &Args, _g: &Global) -> Result<Output> {
    Err(Error::new(
        Code::NotImplemented,
        "retag is not available yet",
    ))
}
