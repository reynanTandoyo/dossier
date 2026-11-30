//! The `retag` command (issue #1): renames a tag in every entry that carries it, or merges it into
//! a tag the entry already has. Only the field `tags` changes: no status and no approval changes,
//! since tags are not approved content (D70). Each changed entry gets one history line and one
//! journal line, in one transaction; a dry run writes nothing.

use crate::cli::Global;
use crate::ctx::Ctx;
use crate::error::{Code, Error, Result};
use crate::output::Output;
use crate::store;
use crate::tx::{self, Change};
use serde_json::json;

/// The event of the history line and of the journal line (format.md §6).
const EVENT: &str = "changed";

/// The field that holds the tags.
const TAGS: &str = "tags";

/// The arguments of `retag`.
#[derive(clap::Args, Debug)]
pub struct Args {
    /// The tag to rename, in any case
    pub old: String,
    /// The new tag; when entries already carry it, the two tags are merged
    pub new: String,
}

/// Runs `retag`: checks the two tags, then renames `old` to `new` in every entry that carries it,
/// in one transaction. The output is `<n> entries: tag <old> renamed to <new>` (`merged into` when
/// an entry already carried `new`) with one line per changed entry ID after it, or
/// `no entry carries the tag <old>` when none does. Data: {"old", "new", "ids"}.
pub fn run(args: &Args, g: &Global) -> Result<Output> {
    let ctx = Ctx::load(g, "retag")?;
    let old = tag_name(&args.old)?;
    let new = tag_name(&args.new)?;
    if same(&old, &new) {
        return Err(Error::new(
            Code::Usage,
            format!("the new tag is the same as the old one: {old}"),
        ));
    }
    let who = ctx.writer()?.clone();

    tx::write(&ctx, |tx| {
        let (items, warnings) = store::all(&tx.ctx().dossier);
        let mut ids: Vec<String> = Vec::new();
        let mut merged = false;
        for item in &items {
            let tags = item.entry.list(TAGS);
            if !has(&tags, &old) {
                continue;
            }
            merged |= has(&tags, &new);
            let mut entry = item.entry.clone();
            entry.set_field(TAGS, &renamed(&tags, &old, &new).join(","));
            let id = entry.id();
            let detail = format!("tags: {old} to {new}");
            entry.add_history(tx.time(), &who, EVENT, &detail);
            tx.put(
                item.path.clone(),
                Some(item),
                entry.text(),
                Change {
                    id: id.clone(),
                    event: EVENT.to_string(),
                    detail,
                },
            );
            ids.push(id);
        }
        let output = if ids.is_empty() {
            Output::with(
                format!("no entry carries the tag {old}"),
                json!({"old": old, "new": new, "ids": ids}),
            )
        } else {
            let verb = if merged { "merged into" } else { "renamed to" };
            let mut lines = vec![format!("{} entries: tag {old} {verb} {new}", ids.len())];
            lines.extend(ids.iter().cloned());
            Output::with(
                lines.join("\n"),
                json!({"old": old, "new": new, "ids": ids}),
            )
        };
        // An entry that could not be read is skipped by store::all; its warning is shown here.
        Ok(warnings
            .into_iter()
            .fold(output, |output, warning| output.warn(warning)))
    })
}

/// A tag as `retag` takes it: trimmed and in lower case. Empty, or with a comma (the tags of an
/// entry are a comma-separated list), is Code::Usage.
fn tag_name(given: &str) -> Result<String> {
    let name = given.trim().to_lowercase();
    if name.is_empty() {
        return Err(Error::new(Code::Usage, "a tag cannot be empty"));
    }
    if name.contains(',') {
        return Err(Error::new(
            Code::Usage,
            format!("a tag cannot contain a comma: {name}"),
        ));
    }
    Ok(name)
}

/// Whether two tags are the same, ignoring case.
fn same(tag: &str, other: &str) -> bool {
    tag.to_lowercase() == other.to_lowercase()
}

/// Whether the tags hold `tag`, ignoring case.
fn has(tags: &[String], tag: &str) -> bool {
    tags.iter().any(|item| same(item, tag))
}

/// The tags with `old` replaced by `new` where it stands. `new` is kept once: a later `new` that
/// would be there twice is dropped, the first one stays. The other tags keep their place and text.
fn renamed(tags: &[String], old: &str, new: &str) -> Vec<String> {
    let mut list: Vec<String> = Vec::new();
    for tag in tags {
        let tag = if same(tag, old) {
            new.to_string()
        } else {
            tag.clone()
        };
        if same(&tag, new) && has(&list, new) {
            continue;
        }
        list.push(tag);
    }
    list
}
