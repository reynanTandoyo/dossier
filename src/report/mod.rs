//! The overview page (docs/design.md section 26, R-REPORT-1 to R-REPORT-5, D66): one
//! self-contained HTML page for the current project, built from a `Model` that is read once.
//! Every part of the page is one module with one `render` function; `page` joins them in the
//! order of R-REPORT-2. Values of an entry are always escaped (`escape`), and the page loads
//! nothing from outside.

mod decisions;
mod header;
mod model;
mod needs;
mod recent;

pub use model::Model;

/// The stylesheet of the page: light and dark by the system setting, no external file.
const STYLE: &str = include_str!("style.css");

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
/// when it has nothing to show.
pub fn page(model: &Model) -> String {
    let parts = [
        header::render(model),
        needs::render(model),
        recent::render(model),
        decisions::render(model),
    ];
    let body: String = parts.concat();
    format!(
        "<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
         <title>{} · overview</title>\n<style>\n{STYLE}</style>\n</head>\n<body>\n<main>\n{body}\
         <p class=\"note\">A snapshot of {}. Ask your LLM to run <code>dossier report --html</code> \
         for a new one.</p>\n</main>\n</body>\n</html>\n",
        escape(&model.code),
        escape(&model.generated),
    )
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
        }
    }
}

#[cfg(test)]
mod tests {
    use super::testkit::model;
    use super::*;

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
        for forbidden in ["http", "src=", "<link", "<script", "@import", "url("] {
            assert!(!page.contains(forbidden), "{forbidden} in the page");
        }
    }

    #[test]
    fn the_code_of_the_project_is_escaped_in_the_title() {
        let mut m = model(Vec::new());
        m.code = "<i>x".to_string();
        assert!(page(&m).contains("<title>&lt;i&gt;x · overview</title>"));
    }
}
