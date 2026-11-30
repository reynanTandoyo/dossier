//! The `prune` command (D71): removes the copies of `values.md`, `glossary.md` and `map.md` that
//! were made before each change and are no longer kept. Only the registration is in place; a
//! later task fills in what the command does.

use crate::cli::Global;
use crate::error::{Code, Error, Result};
use crate::output::Output;

/// The arguments of `prune`.
#[derive(clap::Args, Debug)]
pub struct Args {
    /// The person who decided this; needed when an LLM runs the command (D57)
    #[arg(long, value_name = "PERSON")]
    pub said_by: Option<String>,
}

/// Runs `prune`. Not available yet.
pub fn run(_args: &Args, _g: &Global) -> Result<Output> {
    Err(Error::new(
        Code::NotImplemented,
        "prune is not available yet",
    ))
}
