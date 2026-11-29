//! *Findings and dead ends* on the overview page (R-REPORT-2): the approved findings, dead ends
//! apart. Each entry is a card; a dead end with a condition to look again shows that condition
//! before its card. A finding that has a commit in the model (D68) says which commit was the
//! newest at its date, and how many commits ago that was, before its card.

use super::{Model, card, escape, section};
use crate::entry::{Kind, Status};
use crate::ruled;
use crate::store::Item;
use chrono::{DateTime, FixedOffset};

/// The part, or an empty string when there is no approved finding.
pub fn render(model: &Model) -> String {
    let mut findings: Vec<&Item> = Vec::new();
    let mut dead_ends: Vec<&Item> = Vec::new();
    for item in &model.items {
        if item.entry.kind() != Some(Kind::Finding) || item.entry.status() != Some(Status::Approved)
        {
            continue;
        }
        if is_dead_end(item) {
            dead_ends.push(item);
        } else {
            findings.push(item);
        }
    }
    let mut body = group(model, "Findings", findings);
    body.push_str(&group(model, "Dead ends", dead_ends));
    section("findings", "Findings and dead ends", &body)
}

/// Whether the outcome of the entry is `dead end` (trimmed, case ignored).
fn is_dead_end(item: &Item) -> bool {
    item.entry
        .field("outcome")
        .is_some_and(|outcome| outcome.trim().eq_ignore_ascii_case("dead end"))
}

/// The heading of one group with its count, then a card for each entry, newest first. A group with
/// no entry gives an empty string.
fn group(model: &Model, heading: &str, mut items: Vec<&Item>) -> String {
    if items.is_empty() {
        return String::new();
    }
    items.sort_by(|a, b| {
        created(b)
            .cmp(&created(a))
            .then_with(|| a.entry.id().cmp(&b.entry.id()))
    });
    let mut out = format!("<h3>{heading} ({})</h3>\n", items.len());
    for item in items {
        let revisit = if is_dead_end(item) {
            ruled::condition(&item.entry)
        } else {
            None
        };
        if let Some(condition) = revisit {
            out.push_str(&format!(
                "<p class=\"muted\">revisit if: {}</p>\n",
                escape(&condition)
            ));
        }
        out.push_str(&code_then(model, item));
        out.push_str(&card(model, item, &["Observation", "Evidence"]));
    }
    out
}

/// The muted line that says which commit was the newest when the entry was written, and how far
/// the project has moved since (D68): `code then: <hash>, the current commit`, `1 commit ago` or
/// `<n> commits ago`. Empty when the model has no commit for the entry.
fn code_then(model: &Model, item: &Item) -> String {
    let Some(commit) = model.commits.get(&item.entry.id()) else {
        return String::new();
    };
    let behind = match commit.behind {
        0 => "the current commit".to_string(),
        1 => "1 commit ago".to_string(),
        n => format!("{n} commits ago"),
    };
    format!(
        "<p class=\"muted\">code then: {}, {behind}</p>\n",
        escape(&commit.hash)
    )
}

/// The time an entry was created; `None` when the field is missing or does not parse.
fn created(item: &Item) -> Option<DateTime<FixedOffset>> {
    let text = item.entry.field("created").unwrap_or_default();
    DateTime::parse_from_rfc3339(text.trim()).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::report::Commit;
    use crate::report::testkit::{item, model};

    #[test]
    fn no_finding_gives_an_empty_string() {
        assert_eq!(render(&model(Vec::new())), "");
        let others = vec![item(
            Kind::Decision,
            "DEC-001",
            "approved",
            "Pump seal",
            &[],
            &[],
        )];
        assert_eq!(render(&model(others)), "");
    }

    #[test]
    fn findings_are_listed_newest_first_with_the_count_in_the_heading() {
        let items = vec![
            item(
                Kind::Finding,
                "FND-001",
                "approved",
                "Old seal",
                &[("created", "2026-11-18T10:00:00+01:00")],
                &[("Observation", "It leaked")],
            ),
            item(
                Kind::Finding,
                "FND-003",
                "approved",
                "Same day seal",
                &[("created", "2026-11-25T10:00:00+01:00")],
                &[],
            ),
            item(
                Kind::Finding,
                "FND-002",
                "approved",
                "New seal",
                &[("created", "2026-11-25T10:00:00+01:00")],
                &[],
            ),
        ];

        let html = render(&model(items));
        assert!(html.contains("<h3>Findings (3)</h3>"));
        assert!(!html.contains("Dead ends"), "no dead end, no group");
        let new = html.find("id=\"e-FND-002\"").expect("FND-002 has a card");
        let same = html.find("id=\"e-FND-003\"").expect("FND-003 has a card");
        let old = html.find("id=\"e-FND-001\"").expect("FND-001 has a card");
        assert!(new < same, "the same day is ordered by ID");
        assert!(same < old, "the older one comes last");
        assert!(html.contains("<h4>Observation</h4>"));
    }

    #[test]
    fn a_dead_end_is_under_dead_ends_and_shows_its_revisit_if_line_only_when_it_has_one() {
        let items = vec![
            item(
                Kind::Finding,
                "FND-001",
                "approved",
                "Seal wear",
                &[
                    ("outcome", "dead end"),
                    ("revisit-if", "The supplier ships a seal"),
                ],
                &[("Observation", "It wore")],
            ),
            item(
                Kind::Finding,
                "FND-002",
                "approved",
                "Housing crack",
                &[("outcome", " Dead End "), ("revisit-if", "   ")],
                &[],
            ),
            item(
                Kind::Finding,
                "FND-003",
                "approved",
                "Cause found",
                &[("outcome", "cause found")],
                &[],
            ),
        ];

        let html = render(&model(items));
        let findings = html
            .find("<h3>Findings (1)</h3>")
            .expect("a Findings group");
        let dead_ends = html
            .find("<h3>Dead ends (2)</h3>")
            .expect("a Dead ends group");
        assert!(findings < dead_ends, "findings come first");
        assert_eq!(html.matches("revisit if:").count(), 1);
        let line = html
            .find("<p class=\"muted\">revisit if: The supplier ships a seal</p>")
            .expect("the revisit-if line of FND-001");
        assert!(dead_ends < line, "the line is in the dead ends group");
        assert!(line < html.find("id=\"e-FND-001\"").expect("FND-001 has a card"));
    }

    #[test]
    fn drafts_and_other_statuses_are_not_shown() {
        let items = vec![
            item(
                Kind::Finding,
                "FND-001",
                "draft",
                "Draft finding",
                &[],
                &[("Observation", "Not yet approved")],
            ),
            item(
                Kind::Finding,
                "FND-002",
                "draft",
                "Draft dead end",
                &[("outcome", "dead end")],
                &[],
            ),
            item(
                Kind::Finding,
                "FND-003",
                "superseded",
                "Old finding",
                &[],
                &[],
            ),
        ];

        assert_eq!(render(&model(items)), "");
    }

    #[test]
    fn titles_and_values_are_escaped() {
        let items = vec![item(
            Kind::Finding,
            "FND-001",
            "approved",
            "<script>alert(1)</script>",
            &[
                ("outcome", "dead end"),
                ("revisit-if", "<script>x</script>"),
            ],
            &[("Observation", "<script>y</script>")],
        )];

        let html = render(&model(items));
        assert!(!html.contains("<script>"));
        assert!(html.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));
        assert!(html.contains("revisit if: &lt;script&gt;x&lt;/script&gt;"));
        assert!(html.contains("<pre>&lt;script&gt;y&lt;/script&gt;</pre>"));
    }

    /// A model with one approved finding `FND-001` whose commit is `abc1234`, `behind` commits
    /// before HEAD.
    fn with_commit(behind: usize) -> Model {
        let mut m = model(vec![item(
            Kind::Finding,
            "FND-001",
            "approved",
            "Seal wear",
            &[],
            &[("Observation", "It wore")],
        )]);
        m.commits.insert(
            "FND-001".to_string(),
            Commit {
                hash: "abc1234".to_string(),
                behind,
            },
        );
        m
    }

    #[test]
    fn a_finding_says_which_commit_was_newest_at_its_date() {
        let html = render(&with_commit(12));
        assert!(html.contains("<p class=\"muted\">code then: abc1234, 12 commits ago</p>"));
        let html = render(&with_commit(1));
        assert!(html.contains("<p class=\"muted\">code then: abc1234, 1 commit ago</p>"));
        let html = render(&with_commit(0));
        assert!(html.contains("<p class=\"muted\">code then: abc1234, the current commit</p>"));
        let line = html.find("code then:").expect("the commit line");
        assert!(line < html.find("id=\"e-FND-001\"").expect("FND-001 has a card"));
    }

    #[test]
    fn a_finding_that_is_not_in_the_commit_map_shows_no_such_line() {
        let m = model(vec![item(
            Kind::Finding,
            "FND-001",
            "approved",
            "Seal wear",
            &[],
            &[("Observation", "It wore")],
        )]);
        assert!(!render(&m).contains("code then"));
    }

    #[test]
    fn a_dead_end_shows_the_commit_line_after_its_revisit_if_line() {
        let mut m = model(vec![item(
            Kind::Finding,
            "FND-001",
            "approved",
            "Seal wear",
            &[
                ("outcome", "dead end"),
                ("revisit-if", "The supplier ships a seal"),
            ],
            &[("Observation", "It wore")],
        )]);
        m.commits.insert(
            "FND-001".to_string(),
            Commit {
                hash: "abc1234".to_string(),
                behind: 3,
            },
        );
        let html = render(&m);
        let revisit = html
            .find("<p class=\"muted\">revisit if: The supplier ships a seal</p>")
            .expect("the revisit-if line");
        let code = html
            .find("<p class=\"muted\">code then: abc1234, 3 commits ago</p>")
            .expect("the commit line");
        let card = html.find("id=\"e-FND-001\"").expect("FND-001 has a card");
        assert!(
            revisit < code,
            "the commit line comes after the revisit-if line"
        );
        assert!(code < card, "and before the card");
    }
}
