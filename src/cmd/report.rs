//! The `report` command (docs/design.md section 26, R-REPORT-1, D66): writes the overview page of
//! the project. Only the registration is in place; a later task fills in what the command does.

use crate::cli::Global;
use crate::error::{Code, Error, Result};
use crate::output::Output;

/// The arguments of `report`.
#[derive(clap::Args, Debug)]
pub struct Args {
    /// Writes the HTML page; required, because the page is the only report so far
    #[arg(long)]
    pub html: bool,
    /// Writes the page to this file instead of DOSSIER/.state/report/index.html
    #[arg(long, value_name = "PATH")]
    pub out: Option<std::path::PathBuf>,
    /// Opens the page afterwards with the system's program for HTML files
    #[arg(long)]
    pub open: bool,
}

/// Runs `report`. Not available yet.
pub fn run(_args: &Args, _g: &Global) -> Result<Output> {
    Err(Error::new(
        Code::NotImplemented,
        "report is not available yet",
    ))
}
