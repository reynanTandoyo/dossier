//! *Start here* on the overview page (R-REPORT-2): the approved entries that most other approved
//! entries link to, through the link fields of `crate::links::LINK_FIELDS`. Each is one line with
//! the number of entries that name it; its card is further down the page.

use super::{Model, anchor, escape, section};
use crate::entry::{Kind, Status};
use crate::links::LINK_FIELDS;
use crate::store::Item;
use std::collections::{HashMap, HashSet};

/// The most entries listed in the part.
const LIMIT: usize = 10;

/// The part, or an empty string when there is nothing to show (no entry is linked to).
pub fn render(model: &Model) -> String {
    let counts = link_counts(model);
    let mut ranked: Vec<(&Item, usize)> = model
        .items
        .iter()
        .filter(|item| is_approved(item))
        .filter_map(|item| {
            let count = counts
                .get(&item.entry.id().to_ascii_lowercase())
                .copied()
                .unwrap_or(0);
            (count > 0).then_some((item, count))
        })
        .collect();
    ranked.sort_by(|a, b| {
        b.1.cmp(&a.1)
            .then_with(|| a.0.entry.id().cmp(&b.0.entry.id()))
    });
    ranked.truncate(LIMIT);
    if ranked.is_empty() {
        return String::new();
    }
    let mut list = String::from("<ul>\n");
    for (item, count) in ranked {
        let id = item.entry.id();
        let badge = Kind::of_id(&id).map_or("", Kind::prefix);
        list.push_str(&format!(
            "<li><span class=\"kind\">{}</span><a href=\"#{}\">{}</a> {} \
             <span class=\"muted\">linked from {count}</span></li>\n",
            escape(badge),
            anchor(&id),
            escape(&id),
            escape(&item.entry.title()),
        ));
    }
    list.push_str("</ul>");
    section("start-here", "Start here", &list)
}

/// Whether the entry is approved.
fn is_approved(item: &Item) -> bool {
    item.entry.status() == Some(Status::Approved)
}

/// For every approved entry, by its ID in lower case: how many other approved entries name it in
/// one of the link fields. An entry counts once however many of its fields name it, and an entry
/// that names itself is ignored.
fn link_counts(model: &Model) -> HashMap<String, usize> {
    let mut counts: HashMap<String, usize> = HashMap::new();
    for item in model.items.iter().filter(|item| is_approved(item)) {
        let own = item.entry.id().to_ascii_lowercase();
        let mut named: HashSet<String> = HashSet::new();
        for (field, _) in LINK_FIELDS {
            for wanted in item.entry.list(field) {
                let wanted = wanted.to_ascii_lowercase();
                if wanted != own {
                    named.insert(wanted);
                }
            }
        }
        for wanted in named {
            *counts.entry(wanted).or_insert(0) += 1;
        }
    }
    counts
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::report::testkit::{item, model};

    /// An approved finding with an invented title and the given fields.
    fn finding(id: &str, fields: &[(&str, &str)]) -> Item {
        item(
            Kind::Finding,
            id,
            "approved",
            "Invented finding",
            fields,
            &[],
        )
    }

    /// An approved decision that names `related` in its related field.
    fn decision(id: &str, related: &str) -> Item {
        item(
            Kind::Decision,
            id,
            "approved",
            "Invented decision",
            &[("related", related)],
            &[],
        )
    }

    /// The position of the link to an entry in the part: the entry is listed when it is found.
    fn at(html: &str, id: &str) -> usize {
        html.find(&format!("<a href=\"#{}\">", anchor(id)))
            .expect("the entry is listed")
    }

    #[test]
    fn no_link_gives_an_empty_string() {
        assert_eq!(render(&model(Vec::new())), "");
        let items = vec![finding("FND-001", &[]), decision("DEC-001", "")];
        assert_eq!(render(&model(items)), "");
    }

    #[test]
    fn the_entry_named_by_most_others_comes_first_with_its_count() {
        let items = vec![
            finding("FND-002", &[]),
            finding("FND-001", &[]),
            decision("DEC-001", "FND-001, FND-002"),
            decision("DEC-002", "FND-001"),
            decision("DEC-003", "FND-001"),
        ];
        let html = render(&model(items));
        assert!(html.contains(
            "<li><span class=\"kind\">FND</span><a href=\"#e-FND-001\">FND-001</a> \
             Invented finding <span class=\"muted\">linked from 3</span></li>"
        ));
        assert!(html.contains("linked from 1"));
        assert!(at(&html, "FND-001") < at(&html, "FND-002"));
    }

    #[test]
    fn ties_are_ordered_by_id() {
        let items = vec![
            finding("FND-005", &[]),
            finding("FND-007", &[]),
            finding("FND-002", &[]),
            decision("DEC-001", "FND-005, FND-002"),
            decision("DEC-002", "FND-005, FND-002, fnd-007"),
        ];
        let html = render(&model(items));
        assert!(html.contains("linked from 2"));
        assert!(
            at(&html, "FND-002") < at(&html, "FND-005"),
            "a tie is by ID"
        );
        assert!(
            at(&html, "FND-005") < at(&html, "FND-007"),
            "the lower count is last"
        );
    }

    #[test]
    fn at_most_ten_entries_are_listed() {
        let mut items: Vec<Item> = (1..=12)
            .map(|n| finding(&format!("FND-{n:03}"), &[]))
            .collect();
        let names: String = (1..=12)
            .map(|n| format!("FND-{n:03}"))
            .collect::<Vec<_>>()
            .join(", ");
        items.push(decision("DEC-001", names.as_str()));
        let html = render(&model(items));
        assert_eq!(html.matches("<li>").count(), 10);
        assert!(html.contains("FND-010"));
        assert!(!html.contains("FND-011"), "the eleventh is not shown");
    }

    #[test]
    fn an_entry_named_in_two_fields_counts_once() {
        let items = vec![
            finding("FND-001", &[]),
            item(
                Kind::Decision,
                "DEC-001",
                "approved",
                "Invented decision",
                &[("related", "FND-001"), ("refines", "FND-001")],
                &[],
            ),
        ];
        let html = render(&model(items));
        assert!(html.contains("linked from 1"));
        assert!(!html.contains("linked from 2"));
    }

    #[test]
    fn a_draft_is_neither_listed_nor_counted() {
        let items = vec![
            item(Kind::Finding, "FND-001", "draft", "Draft finding", &[], &[]),
            decision("DEC-001", "FND-001"),
            finding("FND-002", &[]),
            item(
                Kind::Decision,
                "DEC-002",
                "draft",
                "Draft decision",
                &[("related", "FND-002")],
                &[],
            ),
            decision("DEC-003", "FND-002"),
        ];
        let html = render(&model(items));
        assert!(!html.contains("FND-001"), "a draft is not listed");
        assert!(html.contains("linked from 1"), "only DEC-003 counts");
        assert!(!html.contains("linked from 2"));
    }

    #[test]
    fn a_link_to_an_entry_that_does_not_exist_is_ignored() {
        let items = vec![decision("DEC-001", "FND-777")];
        assert_eq!(render(&model(items)), "");
    }

    #[test]
    fn an_item_naming_itself_is_ignored() {
        let items = vec![finding("FND-001", &[("related", "FND-001, fnd-001")])];
        assert_eq!(render(&model(items)), "");
    }

    #[test]
    fn a_title_holding_markup_is_escaped() {
        let items = vec![
            item(
                Kind::Finding,
                "FND-001",
                "approved",
                "Use <b>pumps</b>",
                &[],
                &[],
            ),
            decision("DEC-001", "FND-001"),
        ];
        let html = render(&model(items));
        assert!(html.contains("Use &lt;b&gt;pumps&lt;/b&gt;"));
        assert!(!html.contains("<b>"));
    }
}
