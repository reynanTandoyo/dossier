//! *Digests* on the overview page (R-REPORT-2): the approved digests of closed milestones, newest
//! first, each as a card with its summary.

use super::Model;
use crate::entry::{Kind, Status};
use crate::store::Item;
use chrono::{DateTime, FixedOffset};
use std::cmp::Reverse;

/// The part, or an empty string when no digest is approved. Newest first by `created`, then by ID.
pub fn render(model: &Model) -> String {
    let mut digests: Vec<&Item> = model
        .items
        .iter()
        .filter(|item| {
            item.entry.kind() == Some(Kind::Digest) && item.entry.status() == Some(Status::Approved)
        })
        .collect();
    digests.sort_by_key(|item| (Reverse(created(item)), item.entry.id()));
    let body: String = digests
        .iter()
        .map(|item| super::card(model, item, &["Summary"]))
        .collect();
    super::section("digests", "Digests", &body)
}

/// The time an entry was created; `None` when the field is missing or does not parse, so such an
/// entry comes last.
fn created(item: &Item) -> Option<DateTime<FixedOffset>> {
    let text = item.entry.field("created").unwrap_or_default();
    DateTime::parse_from_rfc3339(text.trim()).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::report::testkit::{item, model};

    #[test]
    fn no_digest_gives_an_empty_string() {
        assert_eq!(render(&model(Vec::new())), "");
    }

    #[test]
    fn approved_digests_are_listed_newest_first_with_their_summary() {
        let items = vec![
            item(
                Kind::Digest,
                "DIG-001",
                "approved",
                "Milestone one",
                &[
                    ("created", "2026-11-20T10:00:00+01:00"),
                    ("milestone", "T-010"),
                ],
                &[("Summary", "First milestone done.")],
            ),
            item(
                Kind::Digest,
                "DIG-002",
                "approved",
                "Milestone two",
                &[
                    ("created", "2026-11-25T10:00:00+01:00"),
                    ("milestone", "T-020"),
                ],
                &[("Summary", "Second milestone done.")],
            ),
        ];
        let m = model(items);
        let html = render(&m);
        assert!(html.starts_with("<section id=\"digests\">\n<h2>Digests</h2>"));
        let newer = html.find("id=\"e-DIG-002\"").expect("the newer digest");
        let older = html.find("id=\"e-DIG-001\"").expect("the older digest");
        assert!(newer < older, "the newest comes first");
        assert!(html.contains("<h4>Summary</h4>\n<pre>Second milestone done.</pre>"));
        assert!(html.contains("<h4>Summary</h4>\n<pre>First milestone done.</pre>"));
    }

    #[test]
    fn drafts_and_superseded_digests_are_not_shown() {
        let items = vec![
            item(
                Kind::Digest,
                "DIG-001",
                "draft",
                "Not yet approved",
                &[],
                &[("Summary", "Draft text.")],
            ),
            item(
                Kind::Digest,
                "DIG-002",
                "superseded",
                "Replaced",
                &[],
                &[("Summary", "Old text.")],
            ),
            item(
                Kind::Digest,
                "DIG-003",
                "approved",
                "Current",
                &[],
                &[("Summary", "Current text.")],
            ),
        ];
        let html = render(&model(items));
        assert!(html.contains("id=\"e-DIG-003\""));
        assert!(!html.contains("DIG-001"), "a draft is not shown");
        assert!(
            !html.contains("DIG-002"),
            "a superseded digest is not shown"
        );
        assert!(!html.contains("Draft text.") && !html.contains("Old text."));
    }

    #[test]
    fn a_summary_with_markup_is_escaped() {
        let items = vec![item(
            Kind::Digest,
            "DIG-001",
            "approved",
            "Escaped",
            &[],
            &[("Summary", "<script>alert(1)</script>")],
        )];
        let html = render(&model(items));
        assert!(html.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));
        assert!(!html.contains("<script>"));
    }
}
