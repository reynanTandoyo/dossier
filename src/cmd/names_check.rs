//! The `names-check` command (docs/design.md section 27, R-NAMES-2, D69): finds the confidential
//! terms of a private list file in the lines about to be committed. Only the registration is in
//! place; a later task fills in what the command does.

use crate::cli::Global;
use crate::error::{Code, Error, Result};
use crate::output::Output;

/// The arguments of `names-check`.
#[derive(clap::Args, Debug)]
pub struct Args {
    /// Checks every file that git tracks, not only the lines about to be committed
    #[arg(long)]
    pub all: bool,
    /// Writes a pre-commit hook that runs this check
    #[arg(long)]
    pub install_hook: bool,
}

/// Runs `names-check`. Not available yet.
pub fn run(_args: &Args, _g: &Global) -> Result<Output> {
    Err(Error::new(
        Code::NotImplemented,
        "names-check is not available yet",
    ))
}
