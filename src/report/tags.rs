//! *Tags* on the overview page (R-REPORT-2, D67): the tags that the approved entries carry, each
//! with the number of entries that carry it, the most used first. At most 60 are listed; the rest
//! are counted in a line after the list.

use super::{Model, escape, section};
use crate::entry::Status;
use std::collections::{BTreeMap, BTreeSet};

/// The most tags the part lists.
const LISTED: usize = 60;

/// The part, or an empty string when there is nothing to show (no approved entry has a tag).
pub fn render(model: &Model) -> String {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for item in &model.items {
        if item.entry.status() != Some(Status::Approved) {
            continue;
        }
        let tags: BTreeSet<String> = item
            .entry
            .list("tags")
            .iter()
            .map(|tag| tag.to_lowercase())
            .collect();
        for tag in tags {
            *counts.entry(tag).or_insert(0) += 1;
        }
    }
    let mut tags: Vec<(String, usize)> = counts.into_iter().collect();
    tags.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

    let body = if tags.is_empty() {
        String::new()
    } else {
        let mut items = String::new();
        for (tag, count) in tags.iter().take(LISTED) {
            items.push_str(&format!(
                "<li>{} <strong>{count}</strong></li>\n",
                escape(tag)
            ));
        }
        let mut body = format!("<ul class=\"counts\">\n{items}</ul>");
        if tags.len() > LISTED {
            body.push_str(&format!(
                "\n<p class=\"muted\">and {} more tags</p>",
                tags.len() - LISTED
            ));
        }
        body
    };
    section("tags", "Tags", &body)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entry::Kind;
    use crate::report::testkit::{item, model};
    use crate::store::Item;

    /// A decision with the given tags and one section, in the given status.
    fn tagged(id: &str, status: &str, tags: &str) -> Item {
        item(
            Kind::Decision,
            id,
            status,
            "Title",
            &[("tags", tags)],
            &[("Decision", "x")],
        )
    }

    #[test]
    fn no_tag_gives_an_empty_string() {
        let plain = item(
            Kind::Decision,
            "DEC-001",
            "approved",
            "Title",
            &[],
            &[("Decision", "x")],
        );
        assert_eq!(render(&model(vec![plain])), "");
        let draft = tagged("DEC-002", "draft", "pump");
        assert_eq!(render(&model(vec![draft])), "");
    }

    #[test]
    fn the_most_used_tag_comes_first_and_ties_are_by_name() {
        let items = vec![
            tagged("DEC-001", "approved", "pump, seal"),
            tagged("DEC-002", "approved", "pump, gear"),
            tagged("DEC-003", "approved", "belt"),
        ];
        let html = render(&model(items));
        assert!(html.starts_with("<section id=\"tags\">\n<h2>Tags</h2>"));
        let order: Vec<usize> = [
            "<li>pump <strong>2</strong></li>",
            "<li>belt <strong>1</strong></li>",
            "<li>gear <strong>1</strong></li>",
            "<li>seal <strong>1</strong></li>",
        ]
        .iter()
        .map(|line| html.find(line).expect("a listed tag"))
        .collect();
        assert!(order.windows(2).all(|pair| pair[0] < pair[1]), "{html}");
    }

    #[test]
    fn a_tag_in_other_case_is_one_tag() {
        let items = vec![
            tagged("DEC-001", "approved", "SSH"),
            tagged("DEC-002", "approved", "ssh"),
        ];
        let html = render(&model(items));
        assert!(html.contains("<li>ssh <strong>2</strong></li>"));
        assert_eq!(html.matches("<li>").count(), 1);
    }

    #[test]
    fn a_tag_written_twice_in_one_entry_counts_once() {
        let html = render(&model(vec![tagged(
            "DEC-001",
            "approved",
            "seal, Seal, seal",
        )]));
        assert!(html.contains("<li>seal <strong>1</strong></li>"));
        assert_eq!(html.matches("<li>").count(), 1);
    }

    #[test]
    fn the_tags_of_a_draft_are_not_counted() {
        let items = vec![
            tagged("DEC-001", "approved", "pump"),
            tagged("DEC-002", "draft", "pump, gear"),
        ];
        let html = render(&model(items));
        assert!(html.contains("<li>pump <strong>1</strong></li>"));
        assert!(!html.contains("gear"));
    }

    #[test]
    fn sixty_tags_are_listed_and_the_rest_are_counted() {
        let tags: Vec<String> = (1..=65).map(|n| format!("t{n:02}")).collect();
        let html = render(&model(vec![tagged(
            "DEC-001",
            "approved",
            &tags.join(", "),
        )]));
        assert_eq!(html.matches("<li>").count(), 60);
        assert!(html.contains("<li>t60 <strong>1</strong></li>"));
        assert!(!html.contains("t61"));
        assert!(html.contains("<p class=\"muted\">and 5 more tags</p>"));
    }

    #[test]
    fn a_tag_is_escaped() {
        let html = render(&model(vec![tagged("DEC-001", "approved", "<b>")]));
        assert!(html.contains("<li>&lt;b&gt; <strong>1</strong></li>"));
        assert!(!html.contains("<b>"));
    }
}
