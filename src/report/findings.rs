//! *Findings and dead ends* on the overview page (R-REPORT-2): the approved findings, dead ends
//! apart. Each entry is a card; a dead end with a condition to look again shows that condition
//! before its card.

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
        out.push_str(&card(model, item, &["Observation", "Evidence"]));
    }
    out
}

/// The time an entry was created; `None` when the field is missing or does not parse.
fn created(item: &Item) -> Option<DateTime<FixedOffset>> {
    let text = item.entry.field("created").unwrap_or_default();
    DateTime::parse_from_rfc3339(text.trim()).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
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
}
