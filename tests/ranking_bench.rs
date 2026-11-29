//! A benchmark of the ranking of `search`: how well does it find entries in this repository's own
//! DOSSIER folder? It exists so that a change of the ranking can be judged before and after
//! (D67). It is run on purpose, with
//! `cargo test --test ranking_bench -- --ignored --nocapture`, and asserts nothing about the
//! numbers. It prints:
//!
//! - `b@10`: for every pair of an approved entry A and an approved entry B named in the `related`
//!   field of A, whether B is among the first 10 entries ranked for the query of A (the query
//!   that `search --similar` makes: the tags and the words of the title of A).
//! - `c@1` and `c@3`: for every query of `tests/fixtures/ranking-queries.txt` (some words and the
//!   ID of the entry that should be found), whether that entry is first or among the first three.

use dossier::entry::Status;
use dossier::select::{self, Index, Query};
use dossier::store::{self, Item};
use std::path::Path;

/// The fields whose values `search --similar` reads as tags.
const TAG_FIELDS: [&str; 5] = ["machine", "analysis", "software", "tags", "topic"];

/// The queries of the benchmark: words, then ` => `, then the ID that should be found.
const QUERIES: &str = include_str!("fixtures/ranking-queries.txt");

/// The separator between the words and the ID of a line of the fixture.
const ARROW: &str = " => ";

/// The queries of the fixture as (words, ID), without empty and comment lines. A line without the
/// separator gives the whole line as words and an empty ID.
fn queries() -> Vec<(&'static str, &'static str)> {
    QUERIES
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| line.split_once(ARROW).unwrap_or((line, "")))
        .map(|(words, id)| (words.trim(), id.trim()))
        .collect()
}

/// A copy of `item`.
fn copy_of(item: &Item) -> Item {
    Item {
        path: item.path.clone(),
        raw: item.raw.clone(),
        entry: item.entry.clone(),
    }
}

/// The approved entries of the DOSSIER folder of this repository.
fn approved() -> Vec<Item> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("DOSSIER");
    let (items, _warnings) = store::all(&folder);
    items
        .into_iter()
        .filter(|item| item.entry.status() == Some(Status::Approved))
        .collect()
}

/// The position (from 1) of the entry `id` in the ranking of `items` for `query`, if it is there.
fn rank_of(items: &[Item], query: &Query, index: &Index, id: &str) -> Option<usize> {
    select::ranked_in(items, query, index)
        .iter()
        .position(|(_, item)| item.entry.id() == id)
        .map(|position| position + 1)
}

#[test]
#[ignore]
fn ranking_benchmark() {
    let approved = approved();
    let index = Index::of(&approved);
    println!("approved entries: {}", approved.len());

    // The related pairs: is B among the first 10 for the query of A?
    let mut pairs = 0;
    let mut related_hits = 0;
    for a in &approved {
        let a_id = a.entry.id();
        let query = Query {
            tags: TAG_FIELDS
                .iter()
                .flat_map(|key| a.entry.list(key))
                .collect(),
            words: select::words(&a.entry.title()),
        };
        let others: Vec<Item> = approved
            .iter()
            .filter(|item| item.entry.id() != a_id)
            .map(copy_of)
            .collect();
        for b_id in a.entry.list("related") {
            if !others.iter().any(|item| item.entry.id() == b_id) {
                continue;
            }
            pairs += 1;
            if rank_of(&others, &query, &index, &b_id).is_some_and(|rank| rank <= 10) {
                related_hits += 1;
            }
        }
    }
    println!("b@10 {related_hits}/{pairs}");

    // The fixture queries: is the entry first, or among the first three?
    let queries = queries();
    let mut at_1 = 0;
    let mut at_3 = 0;
    let mut missed = Vec::new();
    for (words, id) in &queries {
        let query = Query {
            tags: Vec::new(),
            words: select::words(words),
        };
        let rank = rank_of(&approved, &query, &index, id);
        if rank == Some(1) {
            at_1 += 1;
        }
        if rank.is_some_and(|rank| rank <= 3) {
            at_3 += 1;
        } else {
            let shown = rank.map_or("not found".to_string(), |rank| format!("rank {rank}"));
            missed.push(format!("miss: {words} => {id} ({shown})"));
        }
    }
    println!("c@1 {at_1}/{}", queries.len());
    println!("c@3 {at_3}/{}", queries.len());
    for line in missed {
        println!("{line}");
    }
}

#[test]
fn fixture_lines_are_well_formed() {
    let queries = queries();
    assert!(queries.len() >= 10, "only {} queries", queries.len());
    for (words, id) in queries {
        assert!(!words.is_empty(), "no words before the arrow");
        let (letters, digits) = id.split_once('-').unwrap_or(("", ""));
        assert!(
            !letters.is_empty()
                && letters.chars().all(|c| c.is_ascii_alphabetic())
                && !digits.is_empty()
                && digits.chars().all(|c| c.is_ascii_digit()),
            "not an ID like DEC-012: {id:?} after {words:?}"
        );
    }
}
