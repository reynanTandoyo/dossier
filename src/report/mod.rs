//! The overview page (docs/design.md section 26, R-REPORT-1 to R-REPORT-5, D66): one
//! self-contained HTML page for the current project, built from a `Model` that is read once.
//! Every part of the page is one module with one `render` function; `page` joins them in the
//! order of R-REPORT-2. Values of an entry are always escaped (`escape`), and the page loads
//! nothing from outside. The page is complete without a script; it carries one inline script
//! (`script.js`) for controls only: a search box, a filter by kind, expand and collapse all and
//! a light and dark button (R-REPORT-1).

mod assumptions;
mod codemap;
mod decisions;
mod digests;
mod findings;
mod header;
mod investigations;
mod knowledge;
mod model;
mod more;
mod needs;
mod recent;
mod starthere;
mod tags;
mod work;

pub use model::{Commit, MapEntry, Milestone, Model};

use crate::entry::{Kind, Status};
use crate::links::LINK_FIELDS;
use crate::store::Item;

/// The stylesheet of the page: light and dark by the system setting, no external file.
const STYLE: &str = include_str!("style.css");

/// The one inline script of the page: controls only, plain JavaScript, nothing from outside.
const SCRIPT: &str = include_str!("script.js");

/// `text` with `&`, `<`, `>`, `"` and `'` written as character references, so that the text of an
/// entry can never become markup.
pub fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

/// The anchor of the card of an entry: `e-DEC-043`. The ID is escaped.
pub fn anchor(id: &str) -> String {
    format!("e-{}", escape(id))
}

/// One part of the page: `<section id="<id>"><h2><title></h2><body></section>`, or an empty
/// string when `body` is empty, so that a part with nothing to show leaves no heading. `id` and
/// `title` are written as given: callers pass fixed words, never text of an entry.
pub fn section(id: &str, title: &str, body: &str) -> String {
    if body.trim().is_empty() {
        return String::new();
    }
    format!("<section id=\"{id}\">\n<h2>{title}</h2>\n{body}\n</section>\n")
}

/// The whole page: the doctype, a head with the title `<code> · overview` and the stylesheet, and
/// in `<main>` the header, *Needs you*, *Last 7 days* and *Decisions in force*, each left out
/// when it has nothing to show. Directly before `</body>` is the one inline `<script>` of the
/// controls (R-REPORT-1); the page is complete without it.
pub fn page(model: &Model) -> String {
    let parts = [
        header::render(model),
        needs::render(model),
        starthere::render(model),
        recent::render(model),
        work::render(model),
        decisions::render(model),
        digests::render(model),
        assumptions::render(model),
        investigations::render(model),
        findings::render(model),
        knowledge::render(model),
        codemap::render(model),
        tags::render(model),
        more::render(model),
    ];
    let body: String = parts.concat();
    format!(
        "<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
         <title>{} · overview</title>\n<style>\n{STYLE}</style>\n</head>\n<body>\n<main>\n{body}\
         <p class=\"note\">A snapshot of {}. Ask your LLM to run <code>dossier report --html</code> \
         for a new one.</p>\n</main>\n<script>\n{SCRIPT}</script>\n</body>\n</html>\n",
        escape(&model.code),
        escape(&model.generated),
    )
}

/// One entry as a card, the way every part of the page shows an entry:
/// `<details id="e-<ID>">` whose summary is the kind badge (the prefix of the ID), the ID in
/// `<code>` and the title, then a muted line with the topic, tags, code pointers, task and who
/// created it, then each section in `sections` (the names, in that order; with none given, every
/// section in the order of the file) as `<h4>` and `<pre>` (a section that is missing or empty is
/// left out with its heading), then *Links* (the entries this one names in `contradicts`,
/// `refines`, `refined-by` and `related`, in that order as `links::LINK_FIELDS` has them; an
/// entry that is approved is a link to its card, any other is plain text, an ID that no entry has
/// is `<code>`), and a folded *History*. Every value is escaped. `link` writes both sides of a
/// link, so the other entries need not be searched (R-REPORT-3, D66).
pub fn card(model: &Model, item: &Item, sections: &[&str]) -> String {
    let entry = &item.entry;
    let id = entry.id();
    let badge = Kind::of_id(&id).map_or("", Kind::prefix);
    let mut out = format!(
        "<details id=\"{}\">\n<summary><span class=\"kind\">{}</span><code>{}</code> {}</summary>\n",
        anchor(&id),
        escape(badge),
        escape(&id),
        escape(&entry.title()),
    );
    let meta = meta_line(item);
    if !meta.is_empty() {
        out.push_str(&format!("<p class=\"muted\">{meta}</p>\n"));
    }
    let shown: Vec<(String, String)> = if sections.is_empty() {
        entry.sections()
    } else {
        sections
            .iter()
            .filter_map(|name| entry.section(name).map(|body| (name.to_string(), body)))
            .collect()
    };
    for (name, body) in shown {
        if body.trim().is_empty() {
            continue;
        }
        out.push_str(&format!(
            "<h4>{}</h4>\n<pre>{}</pre>\n",
            escape(&name),
            escape(body.trim())
        ));
    }
    let links = link_lines(model, item);
    if !links.is_empty() {
        out.push_str("<h4>Links</h4>\n<ul>\n");
        for line in links {
            out.push_str(&format!("<li>{line}</li>\n"));
        }
        out.push_str("</ul>\n");
    }
    let history = entry.history();
    if !history.is_empty() {
        out.push_str(&format!(
            "<details>\n<summary>History</summary>\n<pre>{}</pre>\n</details>\n",
            escape(&history.join("\n"))
        ));
    }
    out.push_str("</details>\n");
    out
}

/// The muted line of a card: `topic: …`, `tags: …`, `code: …`, `task: …` and `created … by …`,
/// those the entry has, joined with ` · `, escaped; empty when it has none.
fn meta_line(item: &Item) -> String {
    let entry = &item.entry;
    let mut parts = Vec::new();
    for key in ["topic", "tags", "code", "task"] {
        let value = entry.field(key).unwrap_or_default();
        if !value.trim().is_empty() {
            parts.push(format!("{key}: {}", escape(value.trim())));
        }
    }
    if let Some(created) = entry.field("created") {
        let author = entry.field("author").unwrap_or_default();
        let day = crate::time::date(&created).to_string();
        parts.push(if author.is_empty() {
            format!("created {}", escape(&day))
        } else {
            format!("created {} by {}", escape(&day), escape(&author))
        });
    }
    parts.join(" · ")
}

/// The lines of the *Links* list of a card, in the order of `LINK_FIELDS`.
fn link_lines(model: &Model, item: &Item) -> Vec<String> {
    let mut lines = Vec::new();
    for (field, label) in LINK_FIELDS {
        for other in item.entry.list(field) {
            let target = model
                .items
                .iter()
                .find(|candidate| candidate.entry.id().eq_ignore_ascii_case(&other));
            let text = match target {
                Some(found) if found.entry.status() == Some(Status::Approved) => format!(
                    "<a href=\"#{}\">{}</a> {}",
                    anchor(&found.entry.id()),
                    escape(&found.entry.id()),
                    escape(&found.entry.title()),
                ),
                Some(found) => format!(
                    "<code>{}</code> {}",
                    escape(&found.entry.id()),
                    escape(&found.entry.title()),
                ),
                None => format!("<code>{}</code>", escape(&other)),
            };
            lines.push(format!("{label}: {text}"));
        }
    }
    lines
}
/// Helpers for the unit tests of the parts of the page.
#[cfg(test)]
pub(crate) mod testkit {
    use super::Model;
    use crate::entry::new::{Draft, render};
    use crate::entry::{Entry, Kind};
    use crate::store::Item;
    use std::collections::HashSet;
    use std::path::PathBuf;

    /// An entry written by `render` and read back with `Entry::parse`, as the store reads it:
    /// `status` and `created` (2026-11-20T10:00:00+01:00 unless `fields` gives one) come first, then
    /// `fields`; `sections` are the bodies, by name.
    #[allow(dead_code)] // used by the tests of the parts of the page, which are added with them
    pub fn item(
        kind: Kind,
        id: &str,
        status: &str,
        title: &str,
        fields: &[(&str, &str)],
        sections: &[(&str, &str)],
    ) -> Item {
        let mut all = vec![("status".to_string(), status.to_string())];
        if !fields.iter().any(|(key, _)| *key == "created") {
            all.push((
                "created".to_string(),
                "2026-11-20T10:00:00+01:00".to_string(),
            ));
        }
        all.extend(fields.iter().map(|(k, v)| (k.to_string(), v.to_string())));
        let draft = Draft {
            kind,
            id: id.to_string(),
            title: title.to_string(),
            fields: all,
            sections: sections
                .iter()
                .map(|(name, body)| (name.to_string(), body.to_string()))
                .collect(),
        };
        let text = render(&draft);
        let entry = Entry::parse(&text).expect("a rendered entry parses");
        Item {
            path: PathBuf::from(format!("{id}.md")),
            raw: text.into_bytes(),
            entry,
        }
    }

    /// A model of project P-001 at 2026-11-29T10:00:00+01:00 holding `items`, with nothing
    /// changed after approval, no journal and no warning.
    pub fn model(items: Vec<Item>) -> Model {
        Model {
            code: "P-001".to_string(),
            generated: "2026-11-29T10:00:00+01:00".to_string(),
            today: "2026-11-29".to_string(),
            items,
            changed: HashSet::new(),
            journal: Vec::new(),
            warnings: Vec::new(),
            map: Vec::new(),
            milestones: Vec::new(),
            commits: std::collections::HashMap::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::testkit::model;
    use super::*;
    use crate::entry::Kind;

    #[test]
    fn escape_writes_the_five_characters_as_references() {
        assert_eq!(escape("<b>&\"'"), "&lt;b&gt;&amp;&quot;&#39;");
        assert_eq!(escape("plain · text"), "plain · text");
    }

    #[test]
    fn a_section_without_a_body_is_left_out() {
        assert_eq!(section("x", "Title", "  \n"), "");
        assert!(section("x", "Title", "<p>a</p>").contains("<h2>Title</h2>"));
    }

    #[test]
    fn the_page_is_one_file_that_loads_nothing_from_outside() {
        let page = page(&model(Vec::new()));
        assert!(page.starts_with("<!doctype html>"));
        assert!(page.contains("<title>P-001 · overview</title>"));
        assert!(page.contains("A snapshot of 2026-11-29T10:00:00+01:00"));
        for forbidden in ["http", "src=", "<link", "@import", "url("] {
            assert!(!page.contains(forbidden), "{forbidden} in the page");
        }
        assert_eq!(page.matches("<script").count(), 1, "one script");
        assert!(page.contains("<script>\n(function"));
        assert!(page.contains("</script>\n</body>"));
    }

    #[test]
    fn the_script_builds_no_markup_and_reaches_nothing_outside() {
        for forbidden in [
            "eval(",
            "Function(",
            "innerHTML",
            "outerHTML",
            "document.write",
            "fetch(",
            "XMLHttpRequest",
            "import ",
            "http",
        ] {
            assert!(!SCRIPT.contains(forbidden), "{forbidden} in the script");
        }
        // Every use of the storage sits inside a `try` block: after the last `try {` before it
        // there is no `catch`.
        let mut seen = 0;
        for (at, _) in SCRIPT.match_indices("localStorage") {
            seen += 1;
            let before = &SCRIPT[..at];
            let open = before.rfind("try {").expect("a try before the storage");
            assert!(!before[open..].contains("catch"), "storage outside a try");
        }
        assert!(seen > 0, "the script keeps the theme");
    }

    #[test]
    fn a_card_shows_the_title_the_sections_and_the_history() {
        let decision = testkit::item(
            Kind::Decision,
            "DEC-001",
            "approved",
            "Use <b>pumps</b>",
            &[("topic", "rig"), ("tags", "pump, seal"), ("author", "anna")],
            &[
                ("Decision", "Pumps & seals"),
                ("Reason", "It leaks otherwise"),
            ],
        );
        let m = model(vec![decision]);
        let html = card(&m, &m.items[0], &["Decision", "Reason", "Rejected"]);
        assert!(html.starts_with("<details id=\"e-DEC-001\">"));
        assert!(html.contains(
            "<span class=\"kind\">DEC</span><code>DEC-001</code> Use &lt;b&gt;pumps&lt;/b&gt;"
        ));
        assert!(html.contains("topic: rig · tags: pump, seal"));
        assert!(html.contains("created 2026-11-20 by anna"));
        assert!(html.contains("<h4>Decision</h4>\n<pre>Pumps &amp; seals</pre>"));
        assert!(html.contains("<h4>Reason</h4>"));
        assert!(
            !html.contains("Rejected"),
            "a missing section has no heading"
        );
        assert!(!html.contains("<b>"));
    }

    #[test]
    fn a_card_without_a_list_of_sections_shows_every_section() {
        let finding = testkit::item(
            Kind::Finding,
            "FND-001",
            "approved",
            "Seals leak",
            &[],
            &[("Observation", "It leaked"), ("Evidence", "Photo 3")],
        );
        let m = model(vec![finding]);
        let html = card(&m, &m.items[0], &[]);
        assert!(html.contains("<h4>Observation</h4>"));
        assert!(html.contains("<h4>Evidence</h4>"));
    }

    #[test]
    fn the_links_of_a_card_point_to_approved_entries_and_name_the_type() {
        let a = testkit::item(
            Kind::Decision,
            "DEC-001",
            "approved",
            "First",
            &[("contradicts", "DEC-002"), ("related", "DEC-003, DEC-009")],
            &[("Decision", "x"), ("Reason", "y")],
        );
        let b = testkit::item(Kind::Decision, "DEC-002", "approved", "Second", &[], &[]);
        let c = testkit::item(Kind::Decision, "DEC-003", "superseded", "Third", &[], &[]);
        let m = model(vec![a, b, c]);
        let html = card(&m, &m.items[0], &["Decision"]);
        let contradicts = html
            .find("contradicts: <a href=\"#e-DEC-002\">DEC-002</a> Second")
            .expect("a link to the approved entry");
        let linked = html
            .find("linked: <code>DEC-003</code> Third")
            .expect("a superseded entry is text");
        assert!(contradicts < linked, "contradicts comes first");
        assert!(html.contains("linked: <code>DEC-009</code>"));
    }

    #[test]
    fn a_card_folds_the_history() {
        let entry = testkit::item(
            Kind::Finding,
            "FND-001",
            "approved",
            "T",
            &[
                ("history", "2026-11-20T10:00:00+01:00 anna: created"),
                ("history", "2026-11-21T09:00:00+01:00 anna: approved"),
            ],
            &[],
        );
        let m = model(vec![entry]);
        let html = card(&m, &m.items[0], &[]);
        assert!(html.contains("<summary>History</summary>"));
        assert!(html.contains(
            "2026-11-20T10:00:00+01:00 anna: created\n2026-11-21T09:00:00+01:00 anna: approved"
        ));
        let bare = testkit::item(Kind::Finding, "FND-002", "approved", "T", &[], &[]);
        let m = model(vec![bare]);
        assert!(!card(&m, &m.items[0], &[]).contains("History"));
    }

    #[test]
    fn the_code_of_the_project_is_escaped_in_the_title() {
        let mut m = model(Vec::new());
        m.code = "<i>x".to_string();
        assert!(page(&m).contains("<title>&lt;i&gt;x · overview</title>"));
    }
}
