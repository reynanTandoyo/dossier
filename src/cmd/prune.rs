//! The `prune` command (D71): removes the copies of `values.md`, `glossary.md` and `map.md` that a
//! dossier made before each change, before D71 stopped making them. Nothing needs them any more.
//! The folders `history/VALUES`, `history/GLOSSARY` and `history/MAP` go, each with one journal
//! line; the snapshots of entries, journal.jsonl and approved.json stay. Files under DOSSIER are
//! not deleted by hand, so the command removes them after a person's yes: a person at a terminal,
//! or an LLM with `--said-by <person>` (D57).

use crate::cli::Global;
use crate::ctx::Ctx;
use crate::error::{Code, Error, Result};
use crate::journal;
use crate::lock;
use crate::names;
use crate::output::Output;
use crate::term;
use serde_json::json;
use std::path::Path;

/// The items whose copies are removed (D71), in the order they are reported.
const ITEMS: [&str; 3] = ["VALUES", "GLOSSARY", "MAP"];

/// The name of the command in the journal and in the lock.
const COMMAND: &str = "prune";

/// The journal event of a removed folder of copies.
const EVENT: &str = "pruned";

/// The arguments of `prune`.
#[derive(clap::Args, Debug)]
pub struct Args {
    /// The person who decided this; needed when an LLM runs the command (D57)
    #[arg(long, value_name = "PERSON")]
    pub said_by: Option<String>,
}

/// A folder of copies that was removed, or that a dry run would remove.
struct Removed {
    id: &'static str,
    snapshots: usize,
    bytes: u64,
}

/// Runs `prune`: checks who acts (names::said_by_gate, D57), and that a person is at a terminal
/// unless an LLM confirms for its person with `--said-by`. Then, under the write lock, removes
/// each existing folder of ITEMS in order and appends one `pruned` journal line per folder. A dry
/// run removes nothing. The first output lines are `<ID>: removed <n> snapshots (<size>)`, or
/// `would remove` in a dry run; the last line is `freed <size>` (`would free`). With no folder
/// there is one line, `nothing to prune`.
pub fn run(args: &Args, g: &Global) -> Result<Output> {
    let ctx = Ctx::load(g, COMMAND)?;
    let who = ctx.writer()?.clone();
    let said = names::said_by_gate(&who, args.said_by.as_deref(), COMMAND)?;
    if !said && !term::is_terminal() {
        return Err(Error::new(
            Code::NeedsTerminal,
            "this command must be run by a person at a terminal",
        ));
    }
    let _guard = lock::acquire(&ctx.state, ctx.cfg.lock_wait_seconds, &who.name, COMMAND)?;

    let mut removed = Vec::new();
    for id in ITEMS {
        let folder = ctx.state.join("history").join(id);
        if !folder.exists() {
            continue;
        }
        let (snapshots, bytes) = measure(&folder)?;
        if !g.dry_run {
            std::fs::remove_dir_all(&folder).map_err(|error| io_error(&folder, error))?;
            let record = journal::Record {
                time: crate::time::now(),
                name: who.name.clone(),
                person: who.person.clone(),
                llm: who.is_llm,
                command: COMMAND.to_string(),
                id: id.to_string(),
                event: EVENT.to_string(),
                detail: format!("{snapshots} snapshots, {bytes} bytes"),
            };
            journal::append(&ctx.state, &record)?;
        }
        removed.push(Removed {
            id,
            snapshots,
            bytes,
        });
    }

    let data_removed: Vec<serde_json::Value> = removed
        .iter()
        .map(|item| json!({"id": item.id, "snapshots": item.snapshots, "bytes": item.bytes}))
        .collect();
    let total: u64 = removed.iter().map(|item| item.bytes).sum();
    let data = json!({"removed": data_removed, "bytes": total, "dry_run": g.dry_run});
    if removed.is_empty() {
        return Ok(Output::with("nothing to prune", data));
    }

    let verb = if g.dry_run { "would remove" } else { "removed" };
    let mut lines: Vec<String> = removed
        .iter()
        .map(|item| {
            format!(
                "{}: {verb} {} snapshots ({})",
                item.id,
                item.snapshots,
                size(item.bytes)
            )
        })
        .collect();
    let freed = if g.dry_run { "would free" } else { "freed" };
    lines.push(format!("{freed} {}", size(total)));
    Ok(Output::with(lines.join("\n"), data))
}

/// The number of files directly inside `folder` and the sum of their sizes.
fn measure(folder: &Path) -> Result<(usize, u64)> {
    let entries = std::fs::read_dir(folder).map_err(|error| io_error(folder, error))?;
    let mut count = 0;
    let mut bytes = 0;
    for entry in entries {
        let path = entry.map_err(|error| io_error(folder, error))?.path();
        let metadata = std::fs::metadata(&path).map_err(|error| io_error(&path, error))?;
        if metadata.is_file() {
            count += 1;
            bytes += metadata.len();
        }
    }
    Ok((count, bytes))
}

/// A size for the people: MB with one decimal from 1 MB up (1 MB = 1024 * 1024 bytes, as
/// picture.rs counts), else KB with one decimal, such as `780.2 MB` or `12.5 KB`.
fn size(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = 1024.0 * 1024.0;
    let value = bytes as f64;
    if value >= MB {
        format!("{:.1} MB", value / MB)
    } else {
        format!("{:.1} KB", value / KB)
    }
}

/// An I/O failure on `path` as Code::Io, with the path in the message.
fn io_error(path: &Path, error: std::io::Error) -> Error {
    Error::new(Code::Io, format!("{}: {error}", path.display()))
}
