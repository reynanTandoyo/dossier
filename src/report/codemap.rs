//! *Where the rules live in code* on the overview page (R-REPORT-2): the folders of the map of the
//! code, each with the approved entries that name code in it.

use super::{MapEntry, Model};
use crate::codeptr;
use crate::entry::Status;
use crate::store::Item;

/// The part, or an empty string when there is nothing to show (the map is empty).
pub fn render(model: &Model) -> String {
    let body: String = model
        .map
        .iter()
        .map(|folder| folder_block(model, folder))
        .collect();
    super::section("codemap", "Where the rules live in code", &body)
}

/// One folder of the map: its heading and description, then, when approved entries name code in
/// it, a list of them by ID (`super::anchor` links to their cards). Every value is escaped.
fn folder_block(model: &Model, folder: &MapEntry) -> String {
    let mut out = format!(
        "<h3><code>{}</code></h3>\n<p>{}</p>\n",
        super::escape(&folder.folder),
        super::escape(&folder.description),
    );
    let bound = bound_entries(model, &codeptr::path_of(&folder.folder));
    if !bound.is_empty() {
        out.push_str("<ul>\n");
        for item in bound {
            let id = item.entry.id();
            out.push_str(&format!(
                "<li><a href=\"#{}\">{}</a> {}</li>\n",
                super::anchor(&id),
                super::escape(&id),
                super::escape(&item.entry.title()),
            ));
        }
        out.push_str("</ul>\n");
    }
    out
}

/// The approved entries with a code pointer that lies in `folder` (a path as `codeptr::path_of`
/// gives it), in ID order. Nothing for an empty folder.
fn bound_entries<'a>(model: &'a Model, folder: &str) -> Vec<&'a Item> {
    if folder.is_empty() {
        return Vec::new();
    }
    let mut items: Vec<&Item> = model
        .items
        .iter()
        .filter(|item| item.entry.status() == Some(Status::Approved))
        .filter(|item| {
            item.entry
                .list("code")
                .iter()
                .any(|pointer| codeptr::lies_in(pointer, folder))
        })
        .collect();
    items.sort_by_key(|item| item.entry.id());
    items
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entry::Kind;
    use crate::report::testkit::{item, model};

    /// A model whose map holds `folders` as (folder, description), in that order.
    fn with_map(items: Vec<Item>, folders: &[(&str, &str)]) -> Model {
        let mut m = model(items);
        m.map = folders
            .iter()
            .map(|(folder, description)| MapEntry {
                folder: folder.to_string(),
                description: description.to_string(),
            })
            .collect();
        m
    }

    /// The text of one folder's block: from its heading to the next heading, or the end.
    fn block<'a>(html: &'a str, folder: &str) -> &'a str {
        let start = html
            .find(&format!("<h3><code>{folder}</code></h3>"))
            .expect("the folder has a heading");
        let rest = &html[start..];
        let end = rest[1..].find("<h3>").map_or(rest.len(), |at| at + 1);
        &rest[..end]
    }

    #[test]
    fn an_empty_map_gives_an_empty_string() {
        assert_eq!(render(&model(Vec::new())), "");
    }

    #[test]
    fn a_folder_without_entries_shows_only_its_description() {
        let html = render(&with_map(Vec::new(), &[("src/pump", "Pumps and seals")]));
        assert!(html.contains("<h2>Where the rules live in code</h2>"));
        assert!(html.contains("<h3><code>src/pump</code></h3>\n<p>Pumps and seals</p>"));
        assert!(!html.contains("<ul>"));
    }

    #[test]
    fn an_entry_is_listed_under_the_folder_its_code_lies_in_and_not_under_a_text_prefix() {
        let terminal = item(
            Kind::Decision,
            "DEC-001",
            "approved",
            "Terminal",
            &[("code", "src/remote/forward.rs::TERMINAL")],
            &[],
        );
        let html = render(&with_map(
            vec![terminal],
            &[("src/rem", "Short"), ("src/remote", "Remote")],
        ));
        assert!(!block(&html, "src/rem").contains("<ul>"));
        assert!(
            block(&html, "src/remote")
                .contains("<li><a href=\"#e-DEC-001\">DEC-001</a> Terminal</li>")
        );
    }

    #[test]
    fn an_entry_is_listed_once_per_folder_in_id_order() {
        let late = item(
            Kind::Decision,
            "DEC-003",
            "approved",
            "Late",
            &[("code", "src/pump/a.rs, src/pump/b.rs")],
            &[],
        );
        let early = item(
            Kind::Decision,
            "DEC-002",
            "approved",
            "Early",
            &[("code", "src/pump/seal.rs, src/valve/ball.rs")],
            &[],
        );
        let html = render(&with_map(
            vec![late, early],
            &[("src/pump", "Pumps"), ("src/valve", "Valves")],
        ));
        let pump = block(&html, "src/pump");
        assert_eq!(pump.matches("<li>").count(), 2, "one line per entry");
        let first = pump
            .find("<li><a href=\"#e-DEC-002\">")
            .expect("DEC-002 is listed under pump");
        let second = pump
            .find("<li><a href=\"#e-DEC-003\">")
            .expect("DEC-003 is listed under pump");
        assert!(first < second, "ID order");
        assert_eq!(block(&html, "src/valve").matches("<li>").count(), 1);
    }

    #[test]
    fn a_draft_is_not_listed() {
        let draft = item(
            Kind::Decision,
            "DEC-004",
            "draft",
            "Not yet",
            &[("code", "src/pump/seal.rs")],
            &[],
        );
        let html = render(&with_map(vec![draft], &[("src/pump", "Pumps")]));
        assert!(!html.contains("DEC-004"));
        assert!(!html.contains("<ul>"));
    }

    #[test]
    fn descriptions_and_titles_are_escaped() {
        let seal = item(
            Kind::Decision,
            "DEC-005",
            "approved",
            "Use <b>seals</b>",
            &[("code", "src/pump/seal.rs")],
            &[],
        );
        let html = render(&with_map(vec![seal], &[("src/pump", "<b>pumps</b>")]));
        assert!(html.contains("<p>&lt;b&gt;pumps&lt;/b&gt;</p>"));
        assert!(html.contains("DEC-005</a> Use &lt;b&gt;seals&lt;/b&gt;</li>"));
        assert!(!html.contains("<b>"));
    }

    #[test]
    fn a_pointer_with_backslashes_matches_and_a_trailing_slash_on_the_folder_is_ignored() {
        let seal = item(
            Kind::Decision,
            "DEC-006",
            "approved",
            "Backslash",
            &[("code", "src\\pump\\seal.rs::leak")],
            &[],
        );
        let html = render(&with_map(vec![seal], &[("src/pump/", "Pumps")]));
        assert!(
            block(&html, "src/pump/").contains("DEC-006</a> Backslash</li>"),
            "{html}"
        );
    }
}
