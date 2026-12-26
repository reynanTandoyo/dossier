//! Which entries rule something out, and the line shown for each (R-RULED-2, D59). `decide` and
//! `search` show these lines through this one module, so that both show the same.

use crate::codeptr;
use crate::entry::{Entry, Kind, Status};
use crate::select::{self, Index, Query};
use crate::store::Item;

/// The most ruled-out entries that decide shows.
pub const RULED_LIMIT: usize = 3;
/// The field that holds the condition (format.md §38).
pub const REVISIT_IF: &str = "revisit-if";

/// Whether the entry rules something out on its own: a decision with status declined, or an
/// approved finding whose outcome is `dead end`.
pub fn is_ruled_out(item: &Item) -> bool {
    let entry = &item.entry;
    match entry.kind() {
        Some(Kind::Decision) => entry.status() == Some(Status::Declined),
        Some(Kind::Finding) => {
            entry.status() == Some(Status::Approved)
                && entry
                    .field("outcome")
                    .is_some_and(|outcome| outcome.trim() == "dead end")
        }
        _ => false,
    }
}

/// The trimmed revisit-if field of the entry; None when it is missing or empty.
pub fn condition(entry: &Entry) -> Option<String> {
    entry
        .field(REVISIT_IF)
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

/// The title, with ` — revisit if: <condition>` after it when the entry has a condition.
pub fn titled(entry: &Entry) -> String {
    let title = entry.title();
    let title = title.trim();
    match condition(entry) {
        Some(condition) => format!("{title} — revisit if: {condition}"),
        None => title.to_string(),
    }
}

/// What a ruled-out entry must fit: the words and tags, the tasks, and the code pointers or paths.
pub struct Asked<'a> {
    pub query: &'a Query,
    pub tasks: &'a [String],
    pub code: &'a [String],
}

/// Why the entry fits (R-RULED-4), without brackets; None when it does not. The first that holds
/// counts: the same code, the same task, a similar text, the same topic, another same tag.
pub fn fits(item: &Item, asked: &Asked, index: &Index) -> Option<String> {
    let entry = &item.entry;
    if let Some(why) = named(entry, asked) {
        return Some(why);
    }
    if select::alike(item, asked.query, index) {
        return Some("similar text".to_string());
    }
    let tags = select::folded(&asked.query.tags);
    let shared = |key: &str| {
        entry
            .list(key)
            .into_iter()
            .find(|value| tags.contains(&value.to_lowercase()))
    };
    if let Some(topic) = shared("topic") {
        return Some(format!("same topic: {topic}"));
    }
    ["machine", "analysis", "software", "tags"]
        .into_iter()
        .find_map(shared)
        .map(|tag| format!("same tag: {tag}"))
}

/// The reason of an entry that points to the same code or names the same task.
fn named(entry: &Entry, asked: &Asked) -> Option<String> {
    let code = entry.list("code").into_iter().find(|pointer| {
        asked.code.iter().any(|code| {
            let path = codeptr::path_of(code);
            codeptr::covers(pointer, &path) || codeptr::lies_in(pointer, &path)
        })
    });
    if let Some(pointer) = code {
        return Some(format!("same code: {pointer}"));
    }
    entry
        .list("task")
        .into_iter()
        .find(|task| {
            asked
                .tasks
                .iter()
                .any(|asked| asked.trim().eq_ignore_ascii_case(task))
        })
        .map(|task| format!("same task: {task}"))
}

/// The entries that fit, each with its reason: those with the same code or task first, then by
/// their points (select::best_first); at most `limit`.
pub fn fitting<'a>(
    items: &[&'a Item],
    asked: &Asked,
    index: &Index,
    limit: usize,
) -> Vec<(&'a Item, String)> {
    let mut found: Vec<(bool, (u32, &'a Item), String)> = items
        .iter()
        .filter_map(|item| {
            let why = fits(item, asked, index)?;
            let points = select::points(item, asked.query, index);
            Some((named(&item.entry, asked).is_some(), (points, *item), why))
        })
        .collect();
    found.sort_by(|left, right| {
        right
            .0
            .cmp(&left.0)
            .then_with(|| select::best_first(&left.1, &right.1))
    });
    found
        .into_iter()
        .take(limit)
        .map(|(_, (_, item), why)| (item, why))
        .collect()
}

/// The lines of `fitting`: `ruled out: <ID> <title> — revisit if: <condition> (<reason>)`, or with
/// ` — no condition recorded` in place of the condition. `items` holds only ruled-out entries.
pub fn lines(items: &[&Item], asked: &Asked, index: &Index, limit: usize) -> Vec<String> {
    fitting(items, asked, index, limit)
        .into_iter()
        .map(|(item, why)| {
            let entry = &item.entry;
            let shown = match condition(entry) {
                Some(_) => titled(entry),
                None => format!("{} — no condition recorded", entry.title().trim()),
            };
            format!("ruled out: {} {shown} ({why})", entry.id())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entry::new::{Draft, render};
    use std::path::PathBuf;

    /// An item as `store::all` gives it: the text `render` makes for these fields, read back.
    fn item(kind: Kind, id: &str, title: &str, fields: &[(&str, &str)]) -> Item {
        let draft = Draft {
            kind,
            id: id.to_string(),
            title: title.to_string(),
            fields: fields
                .iter()
                .map(|(key, value)| (key.to_string(), value.to_string()))
                .collect(),
            sections: Vec::new(),
        };
        let text = render(&draft);
        Item {
            path: PathBuf::from(format!("{id}-invented.md")),
            raw: text.as_bytes().to_vec(),
            entry: Entry::parse(&text).expect("a rendered entry parses"),
        }
    }

    fn query(words: &[&str]) -> Query {
        Query {
            tags: Vec::new(),
            words: words.iter().map(|word| word.to_string()).collect(),
        }
    }

    #[test]
    fn a_declined_decision_and_an_approved_dead_end_finding_are_ruled_out() {
        let declined = item(
            Kind::Decision,
            "DEC-001",
            "Pump seal",
            &[("status", "declined")],
        );
        let dead_end = item(
            Kind::Finding,
            "FND-001",
            "Seal wear",
            &[("status", "approved"), ("outcome", "dead end")],
        );

        assert!(is_ruled_out(&declined));
        assert!(is_ruled_out(&dead_end));
    }

    #[test]
    fn other_decisions_and_findings_are_not_ruled_out() {
        let not_ruled = [
            item(
                Kind::Decision,
                "DEC-002",
                "Approved",
                &[("status", "approved")],
            ),
            item(
                Kind::Decision,
                "DEC-003",
                "Proposed",
                &[("status", "proposed")],
            ),
            item(
                Kind::Finding,
                "FND-002",
                "No outcome",
                &[("status", "approved")],
            ),
            item(
                Kind::Finding,
                "FND-003",
                "Draft dead end",
                &[("status", "draft"), ("outcome", "dead end")],
            ),
        ];

        for entry in &not_ruled {
            assert!(
                !is_ruled_out(entry),
                "{} is not ruled out",
                entry.entry.id()
            );
        }
    }

    #[test]
    fn condition_is_trimmed_and_none_when_empty_or_missing() {
        let padded = item(
            Kind::Decision,
            "DEC-001",
            "Pump seal",
            &[
                ("status", "declined"),
                ("revisit-if", "  The supplier ships a seal  "),
            ],
        );
        let blank = item(
            Kind::Decision,
            "DEC-002",
            "Pump housing",
            &[("status", "declined"), ("revisit-if", "   ")],
        );
        let missing = item(
            Kind::Decision,
            "DEC-003",
            "Pump housing",
            &[("status", "declined")],
        );

        assert_eq!(
            condition(&padded.entry).as_deref(),
            Some("The supplier ships a seal")
        );
        assert_eq!(condition(&blank.entry), None);
        assert_eq!(condition(&missing.entry), None);
    }

    #[test]
    fn titled_adds_the_condition_only_when_there_is_one() {
        let with = item(
            Kind::Decision,
            "DEC-001",
            "Pump seal",
            &[
                ("status", "declined"),
                ("revisit-if", "The supplier ships a seal"),
            ],
        );
        let without = item(
            Kind::Decision,
            "DEC-002",
            "Pump housing",
            &[("status", "declined")],
        );

        assert_eq!(
            titled(&with.entry),
            "Pump seal — revisit if: The supplier ships a seal"
        );
        assert_eq!(titled(&without.entry), "Pump housing");
    }

    /// The lines for a query of words alone, with the index of `items`.
    fn lines_for(items: &[Item], query: &Query, limit: usize) -> Vec<String> {
        let items: Vec<&Item> = items.iter().collect();
        let asked = Asked {
            query,
            tasks: &[],
            code: &[],
        };
        lines(&items, &asked, &select::index_for(&items, query), limit)
    }

    #[test]
    fn lines_gives_the_best_match_first_at_most_the_limit_in_both_forms() {
        let items = [
            item(
                Kind::Decision,
                "DEC-003",
                "Pump housing",
                &[("status", "declined")],
            ),
            item(
                Kind::Decision,
                "DEC-001",
                "Pump seal",
                &[
                    ("status", "declined"),
                    ("revisit-if", "The supplier ships a seal for the new pump"),
                ],
            ),
            item(
                Kind::Decision,
                "DEC-004",
                "Gearbox oil",
                &[
                    ("status", "declined"),
                    ("revisit-if", "The oil is recalled"),
                ],
            ),
        ];
        let words = query(&["pump", "seal"]);

        assert_eq!(
            lines_for(&items, &words, RULED_LIMIT),
            vec![
                "ruled out: DEC-001 Pump seal — revisit if: The supplier ships a seal for the new pump (similar text)",
                "ruled out: DEC-003 Pump housing — no condition recorded (similar text)",
            ]
        );
        assert_eq!(
            lines_for(&items, &words, 1),
            vec![
                "ruled out: DEC-001 Pump seal — revisit if: The supplier ships a seal for the new pump (similar text)",
            ]
        );
    }

    /// A dead end with these fields besides its outcome.
    fn dead_end(id: &str, title: &str, fields: &[(&str, &str)]) -> Item {
        let mut all = vec![("status", "approved"), ("outcome", "dead end")];
        all.extend_from_slice(fields);
        item(Kind::Finding, id, title, &all)
    }

    /// The reason of `entry` for these words, tags, tasks and code, in an index of `entry` alone.
    fn reason(
        entry: &Item,
        words: &[&str],
        tags: &[&str],
        tasks: &[&str],
        code: &[&str],
    ) -> Option<String> {
        let owned =
            |list: &[&str]| -> Vec<String> { list.iter().map(|text| text.to_string()).collect() };
        let query = Query {
            tags: owned(tags),
            words: owned(words),
        };
        let (tasks, code) = (owned(tasks), owned(code));
        let asked = Asked {
            query: &query,
            tasks: &tasks,
            code: &code,
        };
        fits(entry, &asked, &select::index_for(&[entry], &query))
    }

    #[test]
    fn each_reason_is_given_and_the_first_that_holds_counts() {
        let entry = dead_end(
            "FND-001",
            "Pump seal",
            &[
                ("code", "src/pump/seal.rs::leak"),
                ("task", "T-7"),
                ("topic", "seals"),
                ("machine", "Mixer"),
            ],
        );
        let words = ["pump", "seal"];
        let why = |words: &[&str], tags: &[&str], tasks: &[&str], code: &[&str]| {
            reason(&entry, words, tags, tasks, code)
        };

        let tags = ["Seals", "mixer"];
        assert_eq!(
            why(&words, &tags, &["t-7"], &["src/pump"]).as_deref(),
            Some("same code: src/pump/seal.rs::leak")
        );
        assert_eq!(
            why(&[], &[], &[], &["src\\pump\\seal.rs::other"]).as_deref(),
            Some("same code: src/pump/seal.rs::leak")
        );
        assert_eq!(
            why(&words, &tags, &["t-7"], &["src/other"]).as_deref(),
            Some("same task: T-7")
        );
        assert_eq!(
            why(&words, &tags, &["T-70"], &[]).as_deref(),
            Some("similar text")
        );
        assert_eq!(
            why(&["gearbox"], &tags, &[], &[]).as_deref(),
            Some("same topic: seals")
        );
        assert_eq!(
            why(&["gearbox"], &["mixer"], &[], &[]).as_deref(),
            Some("same tag: Mixer")
        );
        assert_eq!(why(&["gearbox"], &["other"], &["T-8"], &["docs"]), None);
        assert_eq!(why(&[], &[], &[], &[]), None);
    }

    #[test]
    fn one_accidental_word_in_a_long_text_does_not_fit() {
        let entry = dead_end("FND-001", "Writing files in parallel", &[]);
        let long = [
            "airports", "frequent", "weather", "written", "first", "arrivals", "board", "storm",
        ];
        assert_eq!(reason(&entry, &long, &[], &[], &[]), None);
        assert_eq!(
            reason(&entry, &["writing", "files", "airports"], &[], &[], &[]).as_deref(),
            Some("similar text")
        );
        // One word of a title counts five points in the ranking; here it is still one word.
        let one = ["parallel", "airports", "weather", "board"];
        assert_eq!(reason(&entry, &one, &[], &[], &[]), None);
        // A long text that holds half of the title of a short entry finds it.
        let mut both = long.to_vec();
        both.extend(["files", "parallel"]);
        assert_eq!(
            reason(&entry, &both, &[], &[], &[]).as_deref(),
            Some("similar text")
        );
    }

    #[test]
    fn the_same_code_or_task_comes_first_and_the_limit_holds() {
        let items = [
            dead_end("FND-001", "Pump seal wear", &[]),
            dead_end("FND-002", "Gearbox", &[("task", "T-7")]),
            dead_end("FND-003", "Pump seal", &[("topic", "seals")]),
            dead_end("FND-004", "Unrelated", &[]),
        ];
        let items: Vec<&Item> = items.iter().collect();
        let query = Query {
            tags: vec!["seals".to_string()],
            words: vec!["pump".to_string(), "seal".to_string()],
        };
        let tasks = ["T-7".to_string()];
        let asked = Asked {
            query: &query,
            tasks: &tasks,
            code: &[],
        };
        let index = select::index_for(&items, &query);
        let ids = |limit: usize| -> Vec<String> {
            fitting(&items, &asked, &index, limit)
                .into_iter()
                .map(|(item, _)| item.entry.id())
                .collect()
        };
        assert_eq!(ids(9), ["FND-002", "FND-003", "FND-001"]);
        assert_eq!(ids(1), ["FND-002"]);
    }

    #[test]
    fn a_query_with_no_words_and_no_tags_gives_no_lines() {
        let items = [item(
            Kind::Decision,
            "DEC-001",
            "Pump seal",
            &[("status", "declined")],
        )];

        assert!(lines_for(&items, &query(&[]), RULED_LIMIT).is_empty());
    }
}
