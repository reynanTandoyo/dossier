//! *More* on the overview page (R-REPORT-2): the entries no longer in force (superseded, retired
//! or rejected), as titles only, in ID order.

use super::Model;
use crate::entry::{Kind, Status};
use crate::store::Item;

/// The part, or an empty string when no entry was superseded, retired or rejected.
pub fn render(model: &Model) -> String {
    let mut lines: Vec<(String, String)> = model.items.iter().filter_map(line).collect();
    if lines.is_empty() {
        return String::new();
    }
    lines.sort_by(|a, b| a.0.cmp(&b.0));
    let mut list = String::new();
    for (_, text) in &lines {
        list.push_str(&format!("<li>{text}</li>\n"));
    }
    let body = format!(
        "<details>\n<summary>Entries no longer in force ({})</summary>\n<ul>\n{list}</ul>\n</details>",
        lines.len()
    );
    super::section("more", "More", &body)
}

/// The ID and the line of an entry that is no longer in force; `None` for any other entry.
fn line(item: &Item) -> Option<(String, String)> {
    let entry = &item.entry;
    let what = match entry.status()? {
        Status::Superseded => {
            match entry
                .field("superseded-by")
                .map(|by| by.trim().to_string())
                .filter(|by| !by.is_empty())
            {
                Some(by) => format!("superseded by {}", super::escape(&by)),
                None => "superseded".to_string(),
            }
        }
        Status::Retired => "retired".to_string(),
        Status::Rejected => "rejected".to_string(),
        _ => return None,
    };
    let id = entry.id();
    let prefix = Kind::of_id(&id).map_or("", Kind::prefix);
    let text = format!(
        "<span class=\"kind\">{}</span><code>{}</code> {} <span class=\"muted\">{what}</span>",
        super::escape(prefix),
        super::escape(&id),
        super::escape(&entry.title()),
    );
    Some((id, text))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::report::testkit::{item, model};

    #[test]
    fn no_such_entry_gives_an_empty_string() {
        assert_eq!(render(&model(Vec::new())), "");
        let approved = vec![item(
            Kind::Decision,
            "DEC-001",
            "approved",
            "Pump seal",
            &[],
            &[],
        )];
        assert_eq!(render(&model(approved)), "");
    }

    #[test]
    fn a_superseded_entry_names_the_entry_that_replaced_it() {
        let items = vec![item(
            Kind::Decision,
            "DEC-008",
            "superseded",
            "Old seal",
            &[("superseded-by", "DEC-009")],
            &[],
        )];
        let html = render(&model(items));
        assert!(html.contains("superseded by DEC-009"));
        assert!(html.contains(
            "<li><span class=\"kind\">DEC</span><code>DEC-008</code> Old seal <span class=\"muted\">superseded by DEC-009</span></li>"
        ));
    }

    #[test]
    fn a_superseded_entry_without_a_successor_says_superseded() {
        let items = vec![item(
            Kind::Decision,
            "DEC-008",
            "superseded",
            "Old seal",
            &[],
            &[],
        )];
        let html = render(&model(items));
        assert!(html.contains("<span class=\"muted\">superseded</span></li>"));
    }

    #[test]
    fn a_retired_and_a_rejected_entry_say_so() {
        let items = vec![
            item(Kind::Finding, "FND-001", "retired", "Old check", &[], &[]),
            item(Kind::Decision, "DEC-002", "rejected", "Gear oil", &[], &[]),
        ];
        let html = render(&model(items));
        assert!(
            html.contains("<code>FND-001</code> Old check <span class=\"muted\">retired</span>")
        );
        assert!(
            html.contains("<code>DEC-002</code> Gear oil <span class=\"muted\">rejected</span>")
        );
    }

    #[test]
    fn only_superseded_retired_and_rejected_entries_are_listed() {
        let items = vec![
            item(Kind::Decision, "DEC-001", "approved", "Pump seal", &[], &[]),
            item(Kind::Decision, "DEC-002", "draft", "Draft idea", &[], &[]),
            item(
                Kind::Decision,
                "DEC-003",
                "declined",
                "Declined idea",
                &[],
                &[],
            ),
            item(Kind::Decision, "DEC-004", "rejected", "Gear oil", &[], &[]),
        ];
        let html = render(&model(items));
        assert!(html.contains("<code>DEC-004</code>"));
        assert!(!html.contains("DEC-001"));
        assert!(!html.contains("DEC-002"));
        assert!(!html.contains("DEC-003"));
    }

    #[test]
    fn the_part_is_a_section_with_a_folded_list_and_the_right_count() {
        let items = vec![
            item(
                Kind::Decision,
                "DEC-008",
                "superseded",
                "Old seal",
                &[("superseded-by", "DEC-009")],
                &[],
            ),
            item(Kind::Finding, "FND-001", "retired", "Old check", &[], &[]),
            item(Kind::Decision, "DEC-002", "rejected", "Gear oil", &[], &[]),
        ];
        let html = render(&model(items));
        assert!(html.starts_with("<section id=\"more\">\n<h2>More</h2>\n"));
        assert!(
            html.contains("<details>\n<summary>Entries no longer in force (3)</summary>\n<ul>\n")
        );
        assert!(html.ends_with("</ul>\n</details>\n</section>\n"));
    }

    #[test]
    fn the_entries_are_in_id_order() {
        let items = vec![
            item(Kind::Finding, "FND-001", "retired", "Old check", &[], &[]),
            item(Kind::Decision, "DEC-010", "rejected", "Later", &[], &[]),
            item(
                Kind::Decision,
                "DEC-009",
                "superseded",
                "Earlier",
                &[("superseded-by", "DEC-010")],
                &[],
            ),
        ];
        let html = render(&model(items));
        let first = html
            .find("<code>DEC-009</code>")
            .expect("DEC-009 is listed");
        let second = html
            .find("<code>DEC-010</code>")
            .expect("DEC-010 is listed");
        let third = html
            .find("<code>FND-001</code>")
            .expect("FND-001 is listed");
        assert!(first < second && second < third);
    }

    #[test]
    fn titles_and_successors_are_escaped() {
        let items = vec![item(
            Kind::Decision,
            "DEC-003",
            "rejected",
            "Use <b>pumps</b>",
            &[],
            &[],
        )];
        let html = render(&model(items));
        assert!(html.contains("Use &lt;b&gt;pumps&lt;/b&gt;"));
        assert!(!html.contains("<b>"));

        let items = vec![item(
            Kind::Decision,
            "DEC-004",
            "superseded",
            "Old",
            &[("superseded-by", "<i>DEC-005</i>")],
            &[],
        )];
        let html = render(&model(items));
        assert!(html.contains("superseded by &lt;i&gt;DEC-005&lt;/i&gt;"));
        assert!(!html.contains("<i>"));
    }
}
