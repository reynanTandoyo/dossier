//! *Assumptions* on the overview page (R-REPORT-2): the approved assumptions grouped by their state,
//! each open one with what would settle it (`settle-by`, R-CTX-17).

use super::{Model, card, escape, section};
use crate::entry::{Kind, Status};
use crate::store::Item;

/// The field that names what would settle an assumption (R-CTX-17).
const SETTLE_BY: &str = "settle-by";

/// The detail of an open assumption whose `settle-by` is empty.
const NOTHING_SETTLES: &str = "names nothing that would settle it";

/// The sections of the card of an assumption, in this order.
const SECTIONS: [&str; 4] = ["Assumption", "Reason", "Affects", "Confirmation"];

/// The states with their headings, in the order of the part. Any other state, or none, is *Other*.
const STATES: [(&str, &str); 3] = [
    ("open", "Open"),
    ("confirmed", "Confirmed"),
    ("wrong", "Wrong"),
];

/// The part, or an empty string when no assumption is approved.
pub fn render(model: &Model) -> String {
    let mut approved: Vec<&Item> = model
        .items
        .iter()
        .filter(|item| {
            item.entry.kind() == Some(Kind::Assumption)
                && item.entry.status() == Some(Status::Approved)
        })
        .collect();
    approved.sort_by_key(|item| item.entry.id());

    let mut body = String::new();
    for (state, heading) in STATES {
        let group: Vec<&Item> = approved
            .iter()
            .copied()
            .filter(|item| state_of(item) == state)
            .collect();
        body.push_str(&group_html(heading, &group, model));
    }
    let other: Vec<&Item> = approved
        .iter()
        .copied()
        .filter(|item| !STATES.iter().any(|(state, _)| state_of(item) == *state))
        .collect();
    body.push_str(&group_html("Other", &other, model));
    section("assumptions", "Assumptions", &body)
}

/// The state of an entry: its `state` field, trimmed; empty when it is missing.
fn state_of(item: &Item) -> String {
    item.entry
        .field("state")
        .unwrap_or_default()
        .trim()
        .to_string()
}

/// The heading of one state with its count, and the card of each assumption of it; an open one
/// has its settle line in front of its card. Empty when the group has no assumption.
fn group_html(heading: &str, items: &[&Item], model: &Model) -> String {
    if items.is_empty() {
        return String::new();
    }
    let mut out = format!("<h3>{heading} ({})</h3>\n", items.len());
    for item in items {
        if state_of(item) == "open" {
            out.push_str(&settle_line(item));
        }
        out.push_str(&card(model, item, &SECTIONS));
    }
    out
}

/// The muted line in front of an open assumption: what would settle it, or that nothing does.
fn settle_line(item: &Item) -> String {
    let settle = item
        .entry
        .field(SETTLE_BY)
        .unwrap_or_default()
        .trim()
        .to_string();
    let text = if settle.is_empty() {
        NOTHING_SETTLES.to_string()
    } else {
        format!("settle by: {}", escape(&settle))
    };
    format!("<p class=\"muted\">{text}</p>\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::report::testkit::{item, model};

    #[test]
    fn no_assumption_gives_an_empty_string() {
        assert_eq!(render(&model(Vec::new())), "");
        let not_approved = vec![
            item(
                Kind::Assumption,
                "ASM-001",
                "proposed",
                "Idea",
                &[("state", "open")],
                &[],
            ),
            item(
                Kind::Assumption,
                "ASM-002",
                "rejected",
                "Old",
                &[("state", "wrong")],
                &[],
            ),
            item(Kind::Decision, "DEC-001", "approved", "Pump seal", &[], &[]),
        ];
        assert_eq!(render(&model(not_approved)), "");
    }

    #[test]
    fn states_come_in_the_order_open_confirmed_wrong_with_their_counts() {
        let items = vec![
            item(
                Kind::Assumption,
                "ASM-003",
                "approved",
                "Seal holds",
                &[("state", "wrong")],
                &[],
            ),
            item(
                Kind::Assumption,
                "ASM-001",
                "approved",
                "Vendor answers",
                &[("state", "open")],
                &[],
            ),
            item(
                Kind::Assumption,
                "ASM-004",
                "approved",
                "Gear fits",
                &[("state", "open")],
                &[],
            ),
            item(
                Kind::Assumption,
                "ASM-002",
                "approved",
                "Oil is cheap",
                &[("state", "confirmed")],
                &[],
            ),
        ];

        let html = render(&model(items));
        assert!(html.starts_with("<section id=\"assumptions\">"));
        let open = html.find("<h3>Open (2)</h3>").expect("an Open heading");
        let confirmed = html
            .find("<h3>Confirmed (1)</h3>")
            .expect("a Confirmed heading");
        let wrong = html.find("<h3>Wrong (1)</h3>").expect("a Wrong heading");
        assert!(open < confirmed && confirmed < wrong);
        assert!(!html.contains("Other"));
        assert!(html.find("id=\"e-ASM-001\"") < html.find("id=\"e-ASM-004\""));
    }

    #[test]
    fn a_state_that_is_none_of_them_goes_under_other_last() {
        let items = vec![
            item(
                Kind::Assumption,
                "ASM-001",
                "approved",
                "Gave up",
                &[("state", "given up")],
                &[],
            ),
            item(
                Kind::Assumption,
                "ASM-002",
                "approved",
                "No state",
                &[],
                &[],
            ),
            item(
                Kind::Assumption,
                "ASM-003",
                "approved",
                "Wrong one",
                &[("state", "wrong")],
                &[],
            ),
        ];

        let html = render(&model(items));
        let wrong = html.find("<h3>Wrong (1)</h3>").expect("a Wrong heading");
        let other = html.find("<h3>Other (2)</h3>").expect("an Other heading");
        assert!(wrong < other);
        assert!(html.find("id=\"e-ASM-001\"") > Some(other));
        assert!(html.find("id=\"e-ASM-002\"") > Some(other));
    }

    #[test]
    fn an_open_assumption_says_what_settles_it_or_that_nothing_does() {
        let items = vec![
            item(
                Kind::Assumption,
                "ASM-001",
                "approved",
                "The seal holds",
                &[("state", "open"), ("settle-by", "A two-week soak test")],
                &[],
            ),
            item(
                Kind::Assumption,
                "ASM-002",
                "approved",
                "The vendor answers",
                &[("state", "open")],
                &[],
            ),
            item(
                Kind::Assumption,
                "ASM-003",
                "approved",
                "Oil is cheap",
                &[("state", "confirmed"), ("settle-by", "A price list")],
                &[],
            ),
        ];

        let html = render(&model(items));
        let soak = html
            .find("<p class=\"muted\">settle by: A two-week soak test</p>")
            .expect("the settle-by line");
        assert!(soak < html.find("<details id=\"e-ASM-001\">").expect("its card"));
        let nothing = html
            .find("<p class=\"muted\">names nothing that would settle it</p>")
            .expect("the line that names nothing");
        assert!(nothing < html.find("<details id=\"e-ASM-002\">").expect("its card"));
        assert_eq!(html.matches("settle by:").count(), 1);
        assert!(!html.contains("A price list"));
    }

    #[test]
    fn a_rejected_assumption_is_not_shown() {
        let items = vec![
            item(
                Kind::Assumption,
                "ASM-001",
                "rejected",
                "Never approved",
                &[("state", "open")],
                &[],
            ),
            item(
                Kind::Assumption,
                "ASM-002",
                "approved",
                "Shown",
                &[("state", "wrong")],
                &[],
            ),
        ];

        let html = render(&model(items));
        assert!(!html.contains("e-ASM-001"));
        assert!(!html.contains("Never approved"));
        assert!(html.contains("<h3>Wrong (1)</h3>"));
        assert!(!html.contains("<h3>Open"));
    }

    #[test]
    fn the_text_of_an_assumption_is_escaped() {
        let items = vec![item(
            Kind::Assumption,
            "ASM-001",
            "approved",
            "Seal <b>holds</b>",
            &[("state", "open"), ("settle-by", "Test <b>x</b>")],
            &[("Assumption", "Leaks <i>sometimes</i>")],
        )];

        let html = render(&model(items));
        assert!(!html.contains("<b>"));
        assert!(!html.contains("<i>"));
        assert!(html.contains("<p class=\"muted\">settle by: Test &lt;b&gt;x&lt;/b&gt;</p>"));
        assert!(html.contains("Seal &lt;b&gt;holds&lt;/b&gt;"));
        assert!(html.contains("<pre>Leaks &lt;i&gt;sometimes&lt;/i&gt;</pre>"));
    }
}
