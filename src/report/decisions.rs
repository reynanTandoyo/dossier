//! *Decisions in force* on the overview page (R-REPORT-2): the approved decisions grouped by
//! topic, each with its decision and its reason, and for what was ruled out the condition to look
//! again (R-RULED-1).

use super::Model;
use crate::entry::{Kind, Status};
use crate::ruled;
use crate::store::Item;
use std::collections::BTreeMap;

/// The part, or an empty string when no decision is in force and nothing is ruled out.
pub fn render(model: &Model) -> String {
    let mut groups: BTreeMap<(String, String), Vec<&Item>> = BTreeMap::new();
    let mut unfiled: Vec<&Item> = Vec::new();
    let mut ruled_out: Vec<&Item> = Vec::new();
    for item in &model.items {
        if ruled::is_ruled_out(item) {
            ruled_out.push(item);
        }
        if item.entry.kind() != Some(Kind::Decision)
            || item.entry.status() != Some(Status::Approved)
        {
            continue;
        }
        match item.entry.list("topic").into_iter().next() {
            Some(topic) => groups
                .entry((topic.to_lowercase(), topic))
                .or_default()
                .push(item),
            None => unfiled.push(item),
        }
    }

    let mut body = String::new();
    for ((_, topic), items) in &groups {
        body.push_str(&group(model, topic, items));
    }
    if !unfiled.is_empty() {
        body.push_str(&group(model, "No topic", &unfiled));
    }
    if !ruled_out.is_empty() {
        body.push_str(&ruled_out_list(&ruled_out));
    }
    super::section("decisions", "Decisions in force", &body)
}

/// The heading of one topic, and a card for each decision of it.
fn group(model: &Model, topic: &str, items: &[&Item]) -> String {
    let mut out = format!("<h3>{}</h3>\n", super::escape(topic));
    for item in items {
        out.push_str(&card(model, item));
    }
    out
}

/// The card of one decision, the same card as every other entry (`super::card`): its decision and
/// reason, its links and its history. A standing decision gets the standing mark on a line of its
/// own in front of the card.
fn card(model: &Model, item: &Item) -> String {
    let mut out = String::new();
    if item
        .entry
        .field("standing")
        .is_some_and(|value| value.eq_ignore_ascii_case("yes"))
    {
        out.push_str("<p><span class=\"kind\">standing</span></p>\n");
    }
    out.push_str(&super::card(
        model,
        item,
        &["Decision", "Reason", "Rejected"],
    ));
    out
}

/// The *Ruled out* list: each entry with the condition to look again, or with no condition
/// recorded (R-RULED-1).
fn ruled_out_list(items: &[&Item]) -> String {
    let mut out = String::from("<h3>Ruled out</h3>\n<ul>\n");
    for item in items {
        let entry = &item.entry;
        let text = if ruled::condition(entry).is_some() {
            ruled::titled(entry)
        } else {
            format!("{} — no condition recorded", entry.title().trim())
        };
        out.push_str(&format!(
            "<li><code>{}</code> {}</li>\n",
            super::escape(&entry.id()),
            super::escape(&text)
        ));
    }
    out.push_str("</ul>\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::report::testkit::{item, model};

    #[test]
    fn no_decision_in_force_gives_an_empty_string() {
        assert_eq!(render(&model(Vec::new())), "");
        let proposed = vec![item(
            Kind::Decision,
            "DEC-001",
            "proposed",
            "Pump seal",
            &[],
            &[],
        )];
        assert_eq!(render(&model(proposed)), "");
    }

    #[test]
    fn decisions_are_grouped_by_topic_in_alphabetical_order_and_no_topic_comes_last() {
        let items = vec![
            item(
                Kind::Decision,
                "DEC-001",
                "approved",
                "Pump seal",
                &[("topic", "Pumps")],
                &[],
            ),
            item(Kind::Decision, "DEC-002", "approved", "Gear oil", &[], &[]),
            item(
                Kind::Decision,
                "DEC-003",
                "approved",
                "Gear ratio",
                &[("topic", "Gearbox")],
                &[],
            ),
            item(
                Kind::Decision,
                "DEC-004",
                "approved",
                "Pump speed",
                &[("topic", "Pumps")],
                &[],
            ),
        ];

        let html = render(&model(items));
        let gearbox = html.find("<h3>Gearbox</h3>").expect("a Gearbox heading");
        let pumps = html.find("<h3>Pumps</h3>").expect("a Pumps heading");
        let unfiled = html.find("<h3>No topic</h3>").expect("a No topic heading");
        assert!(gearbox < pumps && pumps < unfiled);
        assert_eq!(html.matches("<h3>Pumps</h3>").count(), 1);
        assert!(html.find("id=\"e-DEC-001\"") < html.find("id=\"e-DEC-004\""));
        assert!(html.find("id=\"e-DEC-002\"") > Some(unfiled));
    }

    #[test]
    fn drafts_and_superseded_decisions_are_not_shown() {
        let items = vec![
            item(Kind::Decision, "DEC-001", "draft", "Draft idea", &[], &[]),
            item(
                Kind::Decision,
                "DEC-002",
                "superseded",
                "Old rule",
                &[],
                &[],
            ),
        ];

        assert_eq!(render(&model(items)), "");
    }

    #[test]
    fn the_decision_and_the_reason_are_inside_pre_and_a_missing_reason_is_left_out() {
        let items = vec![
            item(
                Kind::Decision,
                "DEC-001",
                "approved",
                "Pump seal",
                &[],
                &[
                    ("Decision", "Use the seal"),
                    ("Reason", "It holds\nunder load"),
                ],
            ),
            item(
                Kind::Decision,
                "DEC-002",
                "approved",
                "Pump housing",
                &[],
                &[("Decision", "Keep the housing")],
            ),
        ];

        let html = render(&model(items));
        assert!(html.contains("<h4>Decision</h4>\n<pre>Use the seal</pre>"));
        assert!(html.contains("<h4>Reason</h4>\n<pre>It holds\nunder load</pre>"));
        assert!(html.contains("<h4>Decision</h4>\n<pre>Keep the housing</pre>"));
        assert_eq!(html.matches("<h4>Reason</h4>").count(), 1);
    }

    #[test]
    fn titles_and_reasons_are_escaped() {
        let items = vec![item(
            Kind::Decision,
            "DEC-001",
            "approved",
            "<script>alert(1)</script>",
            &[],
            &[
                ("Decision", "Keep <b>bold</b>"),
                ("Reason", "<script>x</script>"),
            ],
        )];

        let html = render(&model(items));
        assert!(!html.contains("<script>"));
        assert!(!html.contains("<b>"));
        assert!(html.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));
        assert!(html.contains("<pre>&lt;script&gt;x&lt;/script&gt;</pre>"));
    }

    #[test]
    fn a_ruled_out_entry_shows_its_condition_or_that_none_is_recorded() {
        let items = vec![
            item(
                Kind::Decision,
                "DEC-001",
                "declined",
                "Pump seal",
                &[("revisit-if", "The supplier ships a seal")],
                &[],
            ),
            item(
                Kind::Decision,
                "DEC-002",
                "declined",
                "Pump housing",
                &[],
                &[],
            ),
            item(
                Kind::Finding,
                "FND-001",
                "approved",
                "Seal wear",
                &[("outcome", "dead end")],
                &[],
            ),
        ];

        let html = render(&model(items));
        assert!(html.contains("<h3>Ruled out</h3>"));
        assert!(html.contains(
            "<li><code>DEC-001</code> Pump seal — revisit if: The supplier ships a seal</li>"
        ));
        assert!(
            html.contains("<li><code>DEC-002</code> Pump housing — no condition recorded</li>")
        );
        assert!(html.contains("<li><code>FND-001</code> Seal wear — no condition recorded</li>"));
    }

    #[test]
    fn a_standing_decision_shows_the_standing_mark_before_its_card() {
        let items = vec![item(
            Kind::Decision,
            "DEC-001",
            "approved",
            "Use metric units",
            &[("standing", "yes")],
            &[],
        )];

        let html = render(&model(items));
        assert!(
            html.contains(
                "<p><span class=\"kind\">standing</span></p>\n<details id=\"e-DEC-001\">"
            )
        );
        assert!(html.contains(
            "<summary><span class=\"kind\">DEC</span><code>DEC-001</code> Use metric units</summary>"
        ));
    }

    #[test]
    fn a_decision_that_names_an_approved_decision_links_to_its_card() {
        let items = vec![
            item(
                Kind::Decision,
                "DEC-001",
                "approved",
                "Pump seal",
                &[("related", "DEC-002")],
                &[("Decision", "Use the seal")],
            ),
            item(
                Kind::Decision,
                "DEC-002",
                "approved",
                "Pump housing",
                &[],
                &[("Decision", "Keep the housing")],
            ),
        ];

        let html = render(&model(items));
        assert!(html.contains("<li>linked: <a href=\"#e-DEC-002\">DEC-002</a> Pump housing</li>"));
    }

    #[test]
    fn the_card_has_the_anchor_of_its_entry() {
        let items = vec![item(
            Kind::Decision,
            "DEC-001",
            "approved",
            "Pump seal",
            &[],
            &[],
        )];

        assert!(render(&model(items)).contains("<details id=\"e-DEC-001\">"));
    }
}
