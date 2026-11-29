//! *How we work* on the overview page (R-REPORT-2): the approved lessons (with their checks),
//! how-tos and tools, each group with its count. Every entry is a card (`super::card`).

use super::Model;
use crate::entry::{Kind, Status};
use crate::store::Item;

/// The sections a lesson card shows, in that order. A how-to or a tool shows every section.
const LESSON_SECTIONS: [&str; 3] = ["Statement", "Valid for", "Evidence"];

/// The part, or an empty string when there is no approved lesson, how-to or tool.
pub fn render(model: &Model) -> String {
    let body = [
        group(model, Kind::Lesson, "Lessons", &LESSON_SECTIONS, check_line),
        group(model, Kind::Howto, "How-tos", &[], no_line),
        group(model, Kind::Tool, "Tools", &[], location_line),
    ]
    .concat();
    super::section("knowledge", "How we work", &body)
}

/// The heading of one kind, with the number of its entries, and a card for each approved entry of
/// that kind. The model is in ID order (`store::all`), and the cards keep that order. `line` is
/// written in front of each card. An empty string when no entry of the kind is approved.
fn group(
    model: &Model,
    kind: Kind,
    heading: &str,
    sections: &[&str],
    line: fn(&Item) -> String,
) -> String {
    let items: Vec<&Item> = model
        .items
        .iter()
        .filter(|item| item.entry.kind() == Some(kind))
        .filter(|item| item.entry.status() == Some(Status::Approved))
        .collect();
    if items.is_empty() {
        return String::new();
    }
    let mut out = format!("<h3>{heading} ({})</h3>\n", items.len());
    for item in items {
        out.push_str(&line(item));
        out.push_str(&super::card(model, item, sections));
    }
    out
}

/// The value of a field of the entry, trimmed, when it is not empty.
fn field(item: &Item, key: &str) -> Option<String> {
    item.entry
        .field(key)
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

/// The muted line in front of a lesson that has a check: `check: <check> (<check-state>)`. A lesson
/// with no `check-state` counts as owed. Empty for a lesson with no check.
fn check_line(item: &Item) -> String {
    let Some(check) = field(item, "check") else {
        return String::new();
    };
    let state = field(item, "check-state").unwrap_or_else(|| "owed".to_string());
    format!(
        "<p class=\"muted\">check: {} ({})</p>\n",
        super::escape(&check),
        super::escape(&state)
    )
}

/// The muted line in front of a tool that has a location: `location: <location>`. Empty otherwise.
fn location_line(item: &Item) -> String {
    field(item, "location").map_or_else(String::new, |location| {
        format!(
            "<p class=\"muted\">location: {}</p>\n",
            super::escape(&location)
        )
    })
}

/// No line in front of the card (how-tos).
fn no_line(_item: &Item) -> String {
    String::new()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::report::testkit::{item, model};

    #[test]
    fn no_approved_lesson_how_to_or_tool_gives_an_empty_string() {
        assert_eq!(render(&model(Vec::new())), "");
        let unapproved = vec![
            item(Kind::Lesson, "LES-001", "draft", "Draft lesson", &[], &[]),
            item(
                Kind::Howto,
                "HOW-001",
                "proposed",
                "Proposed how-to",
                &[],
                &[],
            ),
            item(Kind::Tool, "TOOL-001", "draft", "Draft tool", &[], &[]),
        ];
        assert_eq!(render(&model(unapproved)), "");
    }

    #[test]
    fn a_lesson_shows_its_check_and_its_check_state_before_its_card() {
        let owed = item(
            Kind::Lesson,
            "LES-001",
            "approved",
            "Torque the bolt",
            &[("check", "tests/x.rs::y")],
            &[("Statement", "Torque to 20 Nm")],
        );
        let checked = item(
            Kind::Lesson,
            "LES-002",
            "approved",
            "Prime the pump",
            &[("check", "tests/z.rs::w"), ("check-state", "checked")],
            &[],
        );
        let bare = item(Kind::Lesson, "LES-003", "approved", "Cool first", &[], &[]);
        let html = render(&model(vec![owed, checked, bare]));
        assert!(html.contains(
            "<p class=\"muted\">check: tests/x.rs::y (owed)</p>\n<details id=\"e-LES-001\">"
        ));
        assert!(html.contains("<p class=\"muted\">check: tests/z.rs::w (checked)</p>"));
        assert_eq!(html.matches("<p class=\"muted\">check: ").count(), 2);
        assert!(html.contains("<h4>Statement</h4>\n<pre>Torque to 20 Nm</pre>"));
    }

    #[test]
    fn the_groups_come_in_order_with_their_counts_and_an_empty_group_is_left_out() {
        let items = vec![
            item(
                Kind::Tool,
                "TOOL-001",
                "approved",
                "Flow meter",
                &[("location", "tools/flow.md")],
                &[],
            ),
            item(
                Kind::Howto,
                "HOW-001",
                "approved",
                "Clean the filter",
                &[],
                &[("Purpose", "Keep flow")],
            ),
            item(
                Kind::Howto,
                "HOW-002",
                "approved",
                "Calibrate the scale",
                &[],
                &[],
            ),
            item(
                Kind::Tool,
                "TOOL-002",
                "approved",
                "Scale software",
                &[],
                &[],
            ),
        ];
        let html = render(&model(items));
        assert!(html.starts_with("<section id=\"knowledge\">\n<h2>How we work</h2>\n"));
        assert!(!html.contains("<h3>Lessons"));
        let how_tos = html
            .find("<h3>How-tos (2)</h3>")
            .expect("a How-tos heading");
        let tools = html.find("<h3>Tools (2)</h3>").expect("a Tools heading");
        assert!(how_tos < tools);
        assert!(html.find("id=\"e-HOW-001\"") < html.find("id=\"e-HOW-002\""));
        assert!(html.find("id=\"e-HOW-002\"") < Some(tools));
        assert!(html.contains("<h4>Purpose</h4>\n<pre>Keep flow</pre>"));
    }

    #[test]
    fn a_tool_shows_its_location_and_one_without_a_location_shows_none() {
        let items = vec![
            item(
                Kind::Tool,
                "TOOL-001",
                "approved",
                "Flow meter",
                &[("location", "tools/flow.md")],
                &[],
            ),
            item(
                Kind::Tool,
                "TOOL-002",
                "approved",
                "Scale software",
                &[],
                &[],
            ),
        ];
        let html = render(&model(items));
        assert!(html.contains(
            "<p class=\"muted\">location: tools/flow.md</p>\n<details id=\"e-TOOL-001\">"
        ));
        assert_eq!(html.matches("<p class=\"muted\">location: ").count(), 1);
    }

    #[test]
    fn a_draft_is_not_shown_and_an_approved_entry_is() {
        let items = vec![
            item(
                Kind::Lesson,
                "LES-001",
                "approved",
                "Approved lesson",
                &[],
                &[],
            ),
            item(Kind::Lesson, "LES-002", "draft", "Draft lesson", &[], &[]),
        ];
        let html = render(&model(items));
        assert!(html.contains("<h3>Lessons (1)</h3>"));
        assert!(html.contains("id=\"e-LES-001\""));
        assert!(!html.contains("LES-002"));
        assert!(!html.contains("Draft lesson"));
    }

    #[test]
    fn check_location_and_titles_are_escaped() {
        let lesson = item(
            Kind::Lesson,
            "LES-001",
            "approved",
            "<script>alert(1)</script>",
            &[("check", "<b>x</b>"), ("check-state", "<i>y</i>")],
            &[],
        );
        let tool = item(
            Kind::Tool,
            "TOOL-001",
            "approved",
            "Tool",
            &[("location", "<script>z</script>")],
            &[],
        );
        let html = render(&model(vec![lesson, tool]));
        assert!(!html.contains("<script>"));
        assert!(!html.contains("<b>"));
        assert!(!html.contains("<i>"));
        assert!(html.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));
        assert!(html.contains("check: &lt;b&gt;x&lt;/b&gt; (&lt;i&gt;y&lt;/i&gt;)"));
        assert!(html.contains("location: &lt;script&gt;z&lt;/script&gt;"));
    }
}
