//! *Investigations* on the overview page (R-REPORT-2): the approved investigations grouped by their
//! state, open first, then solved, given up and any other state under *Other*.

use super::Model;
use crate::entry::{Kind, Status};
use crate::store::Item;

/// The states in the order of the groups, with the heading of each. Any other state, and none, is
/// in the last group, *Other*.
const STATES: [(&str, &str); 3] = [
    ("open", "Open"),
    ("solved", "Solved"),
    ("given up", "Given up"),
];

/// The part, or an empty string when no investigation is approved. Each state with an entry has a
/// heading with the number of its entries, then a card for each, in ID order (`super::card`).
pub fn render(model: &Model) -> String {
    let mut items: Vec<&Item> = model.items.iter().filter(|item| shown(item)).collect();
    items.sort_by_key(|item| item.entry.id());

    let mut groups: Vec<Vec<&Item>> = vec![Vec::new(); STATES.len() + 1];
    for item in items {
        let index = STATES
            .iter()
            .position(|(state, _)| *state == state_of(item))
            .unwrap_or(STATES.len());
        groups[index].push(item);
    }

    let mut body = String::new();
    for (index, group) in groups.iter().enumerate() {
        if group.is_empty() {
            continue;
        }
        let name = STATES.get(index).map_or("Other", |(_, heading)| heading);
        body.push_str(&format!("<h3>{name} ({})</h3>\n", group.len()));
        for item in group {
            body.push_str(&super::card(model, item, &[]));
        }
    }
    super::section("investigations", "Investigations", &body)
}

/// Whether the entry is an approved investigation. A draft or another status is not shown.
fn shown(item: &Item) -> bool {
    item.entry.kind() == Some(Kind::Investigation) && item.entry.status() == Some(Status::Approved)
}

/// The `state` of the investigation in lower case, trimmed, as `brief` reads it; empty when none.
fn state_of(item: &Item) -> String {
    item.entry
        .field("state")
        .unwrap_or_default()
        .trim()
        .to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::report::testkit::{item, model};

    #[test]
    fn no_investigation_gives_an_empty_string() {
        assert_eq!(render(&model(Vec::new())), "");
        let decision = vec![item(
            Kind::Decision,
            "DEC-001",
            "approved",
            "Pump seal",
            &[],
            &[],
        )];
        assert_eq!(render(&model(decision)), "");
    }

    #[test]
    fn open_solved_and_given_up_come_in_that_order_and_each_group_is_in_id_order() {
        let items = vec![
            item(
                Kind::Investigation,
                "INV-003",
                "approved",
                "Gearbox noise",
                &[("state", "given up")],
                &[],
            ),
            item(
                Kind::Investigation,
                "INV-002",
                "approved",
                "Speedline stops",
                &[("state", "solved")],
                &[],
            ),
            item(
                Kind::Investigation,
                "INV-005",
                "approved",
                "Pump hums",
                &[("state", "open")],
                &[],
            ),
            item(
                Kind::Investigation,
                "INV-001",
                "approved",
                "Seal leaks",
                &[("state", "open")],
                &[],
            ),
        ];

        let html = render(&model(items));
        let open = html.find("<h3>Open (2)</h3>").expect("an Open heading");
        let solved = html.find("<h3>Solved (1)</h3>").expect("a Solved heading");
        let given_up = html
            .find("<h3>Given up (1)</h3>")
            .expect("a Given up heading");
        assert!(open < solved && solved < given_up);
        assert!(!html.contains("<h3>Other"));
        let first = html.find("id=\"e-INV-001\"").expect("INV-001");
        let second = html.find("id=\"e-INV-005\"").expect("INV-005");
        assert!(first < second, "ID order within a group");
    }

    #[test]
    fn another_state_or_none_goes_under_other_last_and_the_state_is_read_in_any_case() {
        let items = vec![
            item(
                Kind::Investigation,
                "INV-001",
                "approved",
                "Paused work",
                &[("state", "paused")],
                &[],
            ),
            item(
                Kind::Investigation,
                "INV-002",
                "approved",
                "No state",
                &[],
                &[],
            ),
            item(
                Kind::Investigation,
                "INV-003",
                "approved",
                "Given up in capitals",
                &[("state", "Given Up")],
                &[],
            ),
        ];

        let html = render(&model(items));
        let given_up = html
            .find("<h3>Given up (1)</h3>")
            .expect("a Given up heading");
        let other = html.find("<h3>Other (2)</h3>").expect("an Other heading");
        let capitals = html.find("id=\"e-INV-003\"").expect("INV-003");
        assert!(
            given_up < capitals && capitals < other,
            "Given Up is read as given up"
        );
        assert!(html.find("id=\"e-INV-001\"").expect("INV-001") > other);
        assert!(html.find("id=\"e-INV-002\"").expect("INV-002") > other);
    }

    #[test]
    fn drafts_and_other_statuses_are_not_shown() {
        let items = vec![
            item(
                Kind::Investigation,
                "INV-001",
                "draft",
                "Draft question",
                &[("state", "open")],
                &[],
            ),
            item(
                Kind::Investigation,
                "INV-002",
                "superseded",
                "Old question",
                &[("state", "solved")],
                &[],
            ),
        ];

        assert_eq!(render(&model(items)), "");
    }

    #[test]
    fn the_problem_is_inside_pre_and_escaped() {
        let items = vec![item(
            Kind::Investigation,
            "INV-001",
            "approved",
            "Speedline stops",
            &[("state", "open")],
            &[("Problem", "The <b>speedline</b> stops & restarts")],
        )];

        let html = render(&model(items));
        assert!(html.contains(
            "<h4>Problem</h4>\n<pre>The &lt;b&gt;speedline&lt;/b&gt; stops &amp; restarts</pre>"
        ));
        assert!(!html.contains("<b>"));
    }
}
