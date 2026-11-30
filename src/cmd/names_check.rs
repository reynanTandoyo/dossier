//! The `names-check` command (docs/design.md section 27, R-NAMES-2, R-NAMES-3, D69): finds the
//! confidential terms of a private list file in the lines about to be committed, or with `--all`
//! in every file that git tracks, and exits with 1 when it finds one. With `--install-hook` it
//! writes a `pre-commit` hook that runs this check before every commit.
//!
//! The command works in the git work tree of the current folder. It reads and writes no entry
//! and no journal line and takes no lock; the only file it writes is the hook.

use crate::cli::Global;
use crate::error::{Code, Error, Result};
use crate::namecheck::{self, Term};
use crate::output::Output;
use serde_json::json;
use std::path::PathBuf;
use std::process::{Command, Stdio};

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

/// The text of the hook that `--install-hook` writes (R-NAMES-3).
const HOOK: &str = "#!/bin/sh\nexec dossier names-check\n";

/// The message of the error when the current folder is not in a git work tree.
const NO_WORK_TREE: &str = "names-check works in a git work tree";

/// Runs `names-check` (R-NAMES-2, R-NAMES-3): installs the hook with `--install-hook`, else
/// checks the added lines of the staged changes, or with `--all` every tracked file.
pub fn run(args: &Args, _g: &Global) -> Result<Output> {
    let top = work_tree()?;
    if args.install_hook {
        return install_hook();
    }
    let list = namecheck::list_path();
    let terms = match &list {
        Some(path) => namecheck::load(path)?,
        None => None,
    };
    let Some(terms) = terms else {
        let place = list.map_or_else(|| "unknown".to_string(), |path| path.display().to_string());
        return Ok(Output::with(
            format!("no list of confidential names at {place}: nothing was checked"),
            json!({"found": []}),
        ));
    };
    let mut found = if args.all {
        check_all(&top, &terms)?
    } else {
        check_staged(&top, &terms)?
    };
    found.sort_by(|a, b| (&a.0, a.1).cmp(&(&b.0, b.1)));
    if found.is_empty() {
        return Ok(Output::with(
            "no confidential names in the checked lines",
            json!({"found": []}),
        ));
    }
    let lines: Vec<String> = found
        .iter()
        .map(|(path, line, term)| format!("{path}:{line}: {term}"))
        .collect();
    Err(Error::new(
        Code::Refused,
        format!(
            "{}\n{} confidential names found; nothing was committed",
            lines.join("\n"),
            found.len()
        ),
    ))
}

/// A `git` command that runs in the current folder with its standard input closed.
fn git() -> Command {
    let mut command = Command::new("git");
    command.stdin(Stdio::null());
    command
}

/// The top folder of the git work tree of the current folder; Code::Usage when there is none or
/// git cannot be run.
fn work_tree() -> Result<PathBuf> {
    let not_here = || Error::new(Code::Usage, NO_WORK_TREE);
    let output = git()
        .args(["rev-parse", "--show-toplevel"])
        .output()
        .map_err(|_| not_here())?;
    if !output.status.success() {
        return Err(not_here());
    }
    let top = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if top.is_empty() {
        return Err(not_here());
    }
    Ok(PathBuf::from(top))
}

/// Writes the `pre-commit` hook into the hooks folder of git (R-NAMES-3). Code::Refused, with
/// nothing changed, when the file exists.
fn install_hook() -> Result<Output> {
    let output = git()
        .args(["rev-parse", "--git-path", "hooks"])
        .output()
        .map_err(|error| Error::new(Code::Io, format!("git rev-parse could not run: {error}")))?;
    if !output.status.success() {
        return Err(Error::new(Code::Usage, NO_WORK_TREE));
    }
    let folder = PathBuf::from(String::from_utf8_lossy(&output.stdout).trim());
    let folder = if folder.is_relative() {
        std::env::current_dir()
            .map_err(|error| Error::new(Code::Io, format!("the current folder: {error}")))?
            .join(folder)
    } else {
        folder
    };
    let path = folder.join("pre-commit");
    if path.exists() {
        return Err(Error::new(
            Code::Refused,
            format!(
                "{} exists; add the line `dossier names-check` to it",
                path.display()
            ),
        ));
    }
    let io = |error: std::io::Error| Error::new(Code::Io, format!("{}: {error}", path.display()));
    std::fs::create_dir_all(&folder).map_err(io)?;
    std::fs::write(&path, HOOK).map_err(io)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).map_err(io)?;
    }
    Ok(Output::text(format!("wrote {}", path.display())))
}

/// The finds in every tracked file that is UTF-8: (path, line, term).
fn check_all(top: &std::path::Path, terms: &[Term]) -> Result<Vec<(String, usize, String)>> {
    let output = git()
        .arg("-C")
        .arg(top)
        .args(["ls-files", "-z"])
        .output()
        .map_err(|error| Error::new(Code::Io, format!("git ls-files could not run: {error}")))?;
    if !output.status.success() {
        return Err(git_failure("git ls-files", &output));
    }
    let mut found = Vec::new();
    for name in output.stdout.split(|byte| *byte == 0) {
        if name.is_empty() {
            continue;
        }
        let Ok(path) = std::str::from_utf8(name) else {
            continue;
        };
        let Ok(bytes) = std::fs::read(top.join(path)) else {
            continue;
        };
        let Ok(text) = String::from_utf8(bytes) else {
            continue;
        };
        for (term, line) in namecheck::find(terms, path, &text) {
            found.push((path.to_string(), line, term));
        }
    }
    Ok(found)
}

/// The finds in the lines that the staged changes add: (path, line, term), with the line number
/// of the file as it will be committed.
fn check_staged(top: &std::path::Path, terms: &[Term]) -> Result<Vec<(String, usize, String)>> {
    let output = git()
        .arg("-C")
        .arg(top)
        .args([
            "-c",
            "core.quotepath=off",
            "diff",
            "--cached",
            "-U0",
            "--no-color",
            "--no-ext-diff",
        ])
        .output()
        .map_err(|error| Error::new(Code::Io, format!("git diff could not run: {error}")))?;
    if !output.status.success() {
        return Err(git_failure("git diff", &output));
    }
    let diff = String::from_utf8_lossy(&output.stdout);
    let mut found = Vec::new();
    for (path, start, text) in added_groups(&diff) {
        for (term, line) in namecheck::find(terms, &path, &text) {
            found.push((path.clone(), start + line - 1, term));
        }
    }
    Ok(found)
}

/// The groups of added lines of a `git diff -U0` text: (path, the file line of the first line,
/// the lines joined with line breaks). One group per hunk; a deleted or binary file has none.
fn added_groups(diff: &str) -> Vec<(String, usize, String)> {
    let mut groups = Vec::new();
    let mut path: Option<String> = None;
    // The lines the current hunk still has: the removed ones, the added ones.
    let mut old_left = 0usize;
    let mut new_left = 0usize;
    let mut start = 0usize;
    let mut added: Vec<&str> = Vec::new();
    let mut flush = |path: &Option<String>, start: usize, added: &mut Vec<&str>| {
        if let Some(path) = path
            && !added.is_empty()
        {
            groups.push((path.clone(), start, added.join("\n")));
        }
        added.clear();
    };
    for line in diff.lines() {
        if old_left > 0 || new_left > 0 {
            if let Some(text) = line.strip_prefix('+') {
                new_left = new_left.saturating_sub(1);
                added.push(text);
                continue;
            }
            if line.starts_with('-') {
                old_left = old_left.saturating_sub(1);
                continue;
            }
            if line.starts_with('\\') {
                continue;
            }
            // Fewer lines than the header said: the hunk is over.
            old_left = 0;
            new_left = 0;
        }
        flush(&path, start, &mut added);
        if line.starts_with("diff --git ") {
            path = None;
        } else if let Some(name) = line.strip_prefix("+++ ") {
            path = name.strip_prefix("b/").map(|name| {
                name.split('\t')
                    .next()
                    .unwrap_or(name)
                    .trim_end_matches('\r')
                    .to_string()
            });
        } else if let Some(header) = line.strip_prefix("@@ ")
            && let Some((old, new, first)) = hunk(header)
        {
            old_left = old;
            new_left = new;
            start = first;
        }
    }
    flush(&path, start, &mut added);
    groups
}

/// The parts of a hunk header after `@@ `, such as `-3,2 +4,5 @@`: the number of removed lines,
/// the number of added lines and the line number of the first added line. A missing count is 1.
fn hunk(header: &str) -> Option<(usize, usize, usize)> {
    let mut parts = header.split(' ');
    let old = parts.next()?.strip_prefix('-')?;
    let new = parts.next()?.strip_prefix('+')?;
    let count = |range: &str| -> Option<usize> {
        match range.split_once(',') {
            Some((_, count)) => count.parse().ok(),
            None => Some(1),
        }
    };
    let first = new.split(',').next()?.parse().ok()?;
    Some((count(old)?, count(new)?, first))
}

/// Code::Io for a failed git command, with git's own words.
fn git_failure(what: &str, output: &std::process::Output) -> Error {
    let detail = String::from_utf8_lossy(&output.stderr).trim().to_string();
    let detail = if detail.is_empty() {
        output.status.to_string()
    } else {
        detail
    };
    Error::new(Code::Io, format!("{what} failed: {detail}"))
}
