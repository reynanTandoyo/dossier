//! The `sweep` command (docs/design.md section 25.6, R-SWEEP-1, R-SWEEP-2, D63, D65, D7): lists
//! the pairs of approved decisions, findings, lessons and how-tos in force that look alike and
//! that no link names yet, then the rules for judging them. A pair marked `distinct` (D65) counts
//! as named. The pairs come from the rule of
//! `search --similar` (select.rs), so no model is needed to list them (D7); a person judges each
//! pair (D5, D57). The command takes no lock and writes nothing (D63), so it does not use tx::write.

use crate::cli::Global;
use crate::ctx::Ctx;
use crate::entry::{Entry, Kind, Status};
use crate::error::Result;
use crate::output::Output;
use crate::select::{self, Query};
use crate::store::{self, Item};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::ops::Range;

/// The tag fields of an entry, as `search --similar` reads them (R-READ-9).
const TAG_FIELDS: [&str; 5] = ["machine", "analysis", "software", "tags", "topic"];

/// The fields that name another entry. A pair where either entry names the other in one of them
/// is not listed (R-SWEEP-1); `distinct` is one of them (D65).
const NAMING_FIELDS: [&str; 7] = [
    "related",
    "refines",
    "refined-by",
    "contradicts",
    "distinct",
    "supersedes",
    "superseded-by",
];

/// From this many candidates on, the pairs are scored on several threads.
const PARALLEL_FROM: usize = 200;

/// The line printed when no pair looks alike (R-SWEEP-1).
const NONE: &str = "no entries in force look alike";

/// The rules printed after the pairs (R-SWEEP-2).
const RULES: &str = "\
Judge each pair with your person; change nothing without their yes:
- Read both: dossier show <ID>.
- They say the same: the newer replaces the older (dossier supersede <old> --by <new>).
- One no longer holds: dossier retire <ID> --reason \"<why>\".
- Both hold but pull against each other: dossier link <A> <B> --as contradicts, and ask which one holds.
- One narrows the other: dossier link <narrower> <wider> --as refines.
- They are only about the same thing: dossier link <A> <B>.
- They only look alike and are not about the same thing: dossier link <A> <B> --as distinct.
- The same lesson under other conditions (Valid for) is not a duplicate.
- Advice that depends on its context is not a contradiction.";

/// The arguments of `sweep`.
#[derive(clap::Args, Debug)]
pub struct Args {
    /// The most pairs to list
    #[arg(long, default_value_t = 20)]
    pub limit: usize,
}

/// Runs `sweep` (R-SWEEP-1): lists at most `args.limit` pairs of approved decisions, findings,
/// lessons and how-tos that look alike and name neither the other (a `distinct` mark counts, D65),
/// the highest score first, then the rules for judging them (R-SWEEP-2). The reads of the store
/// become warnings of the output.
pub fn run(args: &Args, g: &Global) -> Result<Output> {
    let ctx = Ctx::load(g, "sweep")?;
    let (items, warnings) = store::all(&ctx.dossier);
    let candidates: Vec<Item> = items.into_iter().filter(is_candidate).collect();
    let index = select::Index::of(&candidates);
    let prepared = select::prepare(&candidates);
    let ids: Vec<String> = candidates
        .iter()
        .map(|item| item.entry.id().to_ascii_lowercase())
        .collect();
    let naming: Vec<HashSet<String>> = candidates
        .iter()
        .map(|item| named_ids(&item.entry))
        .collect();
    // Whether the candidate at `first` names the candidate at `second`.
    let names = |first: usize, second: usize| match (naming.get(first), ids.get(second)) {
        (Some(named), Some(id)) => named.contains(id),
        _ => false,
    };

    // The positions of the candidates that hold each stem (title, section or tag) and each tag.
    let mut by_stem: HashMap<&str, Vec<usize>> = HashMap::new();
    let mut by_tag: HashMap<&str, Vec<usize>> = HashMap::new();
    for (at, held) in prepared.iter().enumerate() {
        let stems: HashSet<&String> = held
            .title
            .iter()
            .chain(&held.sections)
            .chain(&held.tag_stems)
            .collect();
        for stem in stems {
            by_stem.entry(stem.as_str()).or_default().push(at);
        }
        for tag in &held.tags {
            by_tag.entry(tag.as_str()).or_default().push(at);
        }
    }

    // Each pair once, keyed by the positions of its two entries in `candidates`, with the higher
    // of the two scores found from either side. Only the entries that share a stem or a tag with
    // the candidate are scored; the others have no points. The candidates are scored in parts on
    // several threads, and the parts are put together keeping the higher score of a pair.
    let score_part = |part: std::ops::Range<usize>| -> BTreeMap<(usize, usize), u32> {
        let mut scores: BTreeMap<(usize, usize), u32> = BTreeMap::new();
        for candidate_at in part {
            let Some(candidate) = candidates.get(candidate_at) else {
                continue;
            };
            let query = Query {
                tags: TAG_FIELDS
                    .iter()
                    .flat_map(|key| candidate.entry.list(key))
                    .collect(),
                words: select::words(&candidate.entry.title()),
            };
            let query_tags = select::folded(&query.tags);
            let mut sharing: BTreeSet<usize> = BTreeSet::new();
            let query_stems = select::query_stems(&query);
            for stem in &query_stems {
                sharing.extend(by_stem.get(stem.as_str()).into_iter().flatten());
            }
            for tag in &query_tags {
                sharing.extend(by_tag.get(tag.as_str()).into_iter().flatten());
            }
            let threshold = select::needed(&query, &index);
            for other_at in sharing {
                let Some(held) = prepared.get(other_at) else {
                    continue;
                };
                if other_at == candidate_at {
                    continue;
                }
                let score = select::score_prepared(held, &query_stems, &query_tags, &index);
                if score == 0 || !(held.carries(&query_tags) || score >= threshold) {
                    continue;
                }
                if names(candidate_at, other_at) || names(other_at, candidate_at) {
                    continue;
                }
                let pair = (candidate_at.min(other_at), candidate_at.max(other_at));
                scores
                    .entry(pair)
                    .and_modify(|kept| *kept = (*kept).max(score))
                    .or_insert(score);
            }
        }
        scores
    };
    let scores = score_in_parts(candidates.len(), &score_part);

    let sort_ids: Vec<String> = candidates.iter().map(|item| item.entry.id()).collect();
    let mut ordered: Vec<(u32, usize, usize)> = scores
        .into_iter()
        .map(|((first, second), score)| (score, first, second))
        .collect();
    ordered.sort_by(|left, right| {
        right
            .0
            .cmp(&left.0)
            .then_with(|| sort_ids.get(left.1).cmp(&sort_ids.get(right.1)))
            .then_with(|| sort_ids.get(left.2).cmp(&sort_ids.get(right.2)))
    });
    let pairs: Vec<(u32, &Item, &Item)> = ordered
        .into_iter()
        .filter_map(|(score, first, second)| {
            Some((score, candidates.get(first)?, candidates.get(second)?))
        })
        .take(args.limit)
        .collect();

    let text = text_of(&pairs);
    let data = json!({
        "pairs": Value::Array(pairs.iter().map(|(score, first, second)| json!({
            "a": entry_data(first),
            "b": entry_data(second),
            "score": score,
        })).collect()),
    });
    Ok(warnings
        .into_iter()
        .fold(Output::with(text, data), |out, warning| out.warn(warning)))
}

/// The pair scores of `part` run on consecutive ranges of `0..total`, on one thread per core when
/// there are many candidates, put together keeping the higher score of a pair. A thread that fails
/// is run again on this one, so the result is always that of one thread over everything.
fn score_in_parts<F>(total: usize, part: &F) -> BTreeMap<(usize, usize), u32>
where
    F: Fn(Range<usize>) -> BTreeMap<(usize, usize), u32> + Sync,
{
    let threads = std::thread::available_parallelism().map_or(1, |count| count.get());
    if threads < 2 || total < PARALLEL_FROM {
        return part(0..total);
    }
    let size = total.div_ceil(threads.min(16));
    let ranges: Vec<Range<usize>> = (0..total)
        .step_by(size)
        .map(|start| start..(start + size).min(total))
        .collect();
    let parts: Vec<BTreeMap<(usize, usize), u32>> = std::thread::scope(|scope| {
        let handles: Vec<_> = ranges
            .iter()
            .map(|range| {
                let range = range.clone();
                scope.spawn(move || part(range))
            })
            .collect();
        handles
            .into_iter()
            .zip(&ranges)
            .map(|(handle, range)| handle.join().unwrap_or_else(|_| part(range.clone())))
            .collect()
    });
    let mut scores: BTreeMap<(usize, usize), u32> = BTreeMap::new();
    for part in parts {
        for (pair, score) in part {
            scores
                .entry(pair)
                .and_modify(|kept| *kept = (*kept).max(score))
                .or_insert(score);
        }
    }
    scores
}

/// Whether an entry is approved and of a kind that `sweep` compares: a decision, finding, lesson
/// or howto. Drafts and the other kinds are left out.
fn is_candidate(item: &Item) -> bool {
    item.entry.status() == Some(Status::Approved)
        && matches!(
            item.entry.kind(),
            Some(Kind::Decision | Kind::Finding | Kind::Lesson | Kind::Howto)
        )
}

/// The IDs an entry names in NAMING_FIELDS, in lower case (ASCII), so that the naming of a pair is
/// found without reading the entries again.
fn named_ids(entry: &Entry) -> HashSet<String> {
    NAMING_FIELDS
        .iter()
        .flat_map(|key| entry.list(key))
        .map(|wanted| wanted.to_ascii_lowercase())
        .collect()
}

/// The text of the result: the count line, a blank line, two lines and a blank line per pair, then
/// RULES; or NONE when there is no pair.
fn text_of(pairs: &[(u32, &Item, &Item)]) -> String {
    if pairs.is_empty() {
        return NONE.to_string();
    }
    let count = if pairs.len() == 1 {
        "1 pair of entries in force looks alike:".to_string()
    } else {
        format!("{} pairs of entries in force look alike:", pairs.len())
    };
    let mut text = format!("{count}\n\n");
    for (_, first, second) in pairs {
        text.push_str(&format!("{}\n{}\n\n", line_of(first), line_of(second)));
    }
    text.push_str(RULES);
    text
}

/// The line of an entry in the list: `<ID> · <kind> · <title>`.
fn line_of(item: &Item) -> String {
    format!(
        "{} · {} · {}",
        item.entry.id(),
        kind_name(item),
        item.entry.title()
    )
}

/// The kind of an entry as its name, empty when it has no kind.
fn kind_name(item: &Item) -> &'static str {
    item.entry.kind().map_or("", Kind::name)
}

/// The JSON data of one entry of a pair: its ID, kind and title.
fn entry_data(item: &Item) -> Value {
    json!({
        "id": item.entry.id(),
        "kind": kind_name(item),
        "title": item.entry.title(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The scores of the candidates of `part`: pair (n, n + 1) with a score of its own, and the
    /// pair (0, n) seen from two sides with two scores, so that the higher one has to win.
    fn scores_of(part: Range<usize>) -> BTreeMap<(usize, usize), u32> {
        let mut scores = BTreeMap::new();
        for n in part {
            scores.insert((n, n + 1), (n % 13) as u32);
            let low = if n % 2 == 0 { 1 } else { 9 };
            scores
                .entry((0, n + 2))
                .and_modify(|kept: &mut u32| *kept = (*kept).max(low))
                .or_insert(low);
        }
        scores
    }

    #[test]
    fn scoring_in_parts_gives_what_one_thread_over_everything_gives() {
        for total in [0, 1, 199, 200, 1000, 1537] {
            assert_eq!(
                score_in_parts(total, &scores_of),
                scores_of(0..total),
                "{total}"
            );
        }
    }
}
