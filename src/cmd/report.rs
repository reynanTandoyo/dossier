//! The `report` command (docs/design.md section 26, R-REPORT-1, R-REPORT-4, R-REPORT-5, D66):
//! writes the overview page of the project to `DOSSIER/.state/report/index.html`, or to `--out`,
//! and prints its path. The command reads the dossier through `Model::load` and writes nothing but
//! the page (and the `.gitignore` next to the default page); it takes no lock and writes no
//! journal line (R-REPORT-5).

use crate::cli::Global;
use crate::ctx::Ctx;
use crate::error::{Code, Error, Result};
use crate::output::Output;
use crate::report::{self, Model};
use serde_json::json;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// The warning for a page written with `--out` into a git work tree that does not ignore it
/// (R-REPORT-4).
const NOT_FOR_COMMIT: &str =
    "the page holds the entries of this project and is not meant to be committed";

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

/// Runs `report` (R-REPORT-1): without `--html` it is Code::Usage `report needs --html`. Otherwise
/// it builds the page from the project dossier and writes it to `--out`, or to
/// `DOSSIER/.state/report/index.html` with a `.gitignore` holding `*` next to it when that file is
/// missing. With `--dry-run` nothing is written and the text is `would write <path>`. A page given
/// with `--out` inside a git work tree that does not ignore it adds the warning of R-REPORT-4.
/// With `--open` the system's program for HTML files is started; a failure to start it is a
/// warning. The text is the path, the data is `{"path", "bytes"}`, and the warnings of the model
/// are passed on.
pub fn run(args: &Args, g: &Global) -> Result<Output> {
    if !args.html {
        return Err(Error::new(Code::Usage, "report needs --html"));
    }
    let ctx = Ctx::load(g, "report")?;
    let model = Model::load(&ctx)?;
    let page = report::page(&model);
    let default_folder = ctx.state.join("report");
    let target = match &args.out {
        Some(path) => path.clone(),
        None => default_folder.join("index.html"),
    };
    let shown = target.display().to_string();
    let data = json!({"path": shown, "bytes": page.len()});
    let mut warnings = model.warnings;

    if ctx.dry_run {
        return Ok(with_warnings(
            Output::with(format!("would write {shown}"), data),
            warnings,
        ));
    }

    if let Some(folder) = target
        .parent()
        .filter(|folder| !folder.as_os_str().is_empty())
    {
        std::fs::create_dir_all(folder).map_err(|error| io_error(folder, &error))?;
    }
    if args.out.is_none() {
        let ignore = default_folder.join(".gitignore");
        if !ignore.exists() {
            std::fs::write(&ignore, "*\n").map_err(|error| io_error(&ignore, &error))?;
        }
    }
    std::fs::write(&target, &page).map_err(|error| io_error(&target, &error))?;

    if args.out.is_some() && not_ignored(&target) {
        warnings.push(NOT_FOR_COMMIT.to_string());
    }
    if args.open
        && let Err(error) = open(&target)
    {
        warnings.push(format!("could not open {shown}: {error}"));
    }
    Ok(with_warnings(Output::with(shown, data), warnings))
}

/// `output` with each of `warnings` added.
fn with_warnings(output: Output, warnings: Vec<String>) -> Output {
    warnings
        .into_iter()
        .fold(output, |output, warning| output.warn(warning))
}

/// A write error as Code::Io naming the path.
fn io_error(path: &Path, error: &std::io::Error) -> Error {
    Error::new(Code::Io, format!("{}: {error}", path.display()))
}

/// Whether `path` lies in a git work tree that does not ignore it: `git check-ignore -q` run in
/// the folder of the file exits with 1. Any other result, or no git, is false.
fn not_ignored(path: &Path) -> bool {
    let absolute: PathBuf = match std::env::current_dir() {
        Ok(cwd) => cwd.join(path),
        Err(_) => return false,
    };
    let Some(folder) = absolute.parent() else {
        return false;
    };
    Command::new("git")
        .arg("-C")
        .arg(folder)
        .args(["check-ignore", "-q"])
        .arg(&absolute)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.code() == Some(1))
}

/// Starts the system's program for HTML files on `path` without waiting for it.
fn open(path: &Path) -> std::io::Result<()> {
    let mut command = if cfg!(windows) {
        let mut command = Command::new("cmd");
        command.args(["/C", "start", ""]).arg(path);
        command
    } else if cfg!(target_os = "macos") {
        let mut command = Command::new("open");
        command.arg(path);
        command
    } else {
        let mut command = Command::new("xdg-open");
        command.arg(path);
        command
    };
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(|_| ())
}
