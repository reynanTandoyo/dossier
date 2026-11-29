//! *Where the work stands* on the overview page (R-REPORT-2): the milestones of `todo` with how far each is, and the digest of a finished one.

use super::{Milestone, Model};
use crate::entry::{Kind, Status};
use crate::store::Item;
use std::cmp::Reverse;

/// How many finished milestones the page lists, the newest first.
const FINISHED_SHOWN: usize = 15;

/// The part, or an empty string when there is nothing to show (there is no milestone). The milestones
/// that are not finished come first, newest first; the finished ones follow in a folded list.
pub fn render(model: &Model) -> String {
    let (mut open, mut finished): (Vec<&Milestone>, Vec<&Milestone>) = model
        .milestones
        .iter()
        .partition(|milestone| milestone.done < milestone.total);
    open.sort_by_key(|milestone| Reverse(number(&milestone.id)));
    finished.sort_by_key(|milestone| Reverse(number(&milestone.id)));

    let mut body = String::new();
    if !open.is_empty() {
        body.push_str("<ul>\n");
        for milestone in &open {
            body.push_str(&line(milestone, None));
        }
        body.push_str("</ul>\n");
    }
    if !finished.is_empty() {
        body.push_str(&format!(
            "<details>\n<summary>Finished milestones ({})</summary>\n<ul>\n",
            finished.len()
        ));
        for milestone in finished.iter().take(FINISHED_SHOWN) {
            body.push_str(&line(milestone, approved_digest(model, &milestone.id)));
        }
        body.push_str("</ul>\n</details>\n");
    }
    super::section("work", "Where the work stands", &body)
}

/// One milestone as an item of a list: its ID in `<code>`, its title, how many of its tasks are done,
/// and a link to `digest` when there is one.
fn line(milestone: &Milestone, digest: Option<&Item>) -> String {
    let link = digest
        .map(|item| {
            format!(
                " · <a href=\"#{}\">digest</a>",
                super::anchor(&item.entry.id())
            )
        })
        .unwrap_or_default();
    format!(
        "<li><code>{}</code> {} <span class=\"muted\">{} of {} done</span>{link}</li>\n",
        super::escape(&milestone.id),
        super::escape(&milestone.title),
        milestone.done,
        milestone.total,
    )
}

/// The first approved digest whose `milestone` field names `milestone`, if there is one.
fn approved_digest<'a>(model: &'a Model, milestone: &str) -> Option<&'a Item> {
    model.items.iter().find(|item| {
        item.entry.kind() == Some(Kind::Digest)
            && item.entry.status() == Some(Status::Approved)
            && item
                .entry
                .field("milestone")
                .is_some_and(|named| named.trim() == milestone)
    })
}

/// The number of a task ID, such as 665 for `T-665`; 0 when the ID has none.
fn number(id: &str) -> u64 {
    id.rsplit('-')
        .next()
        .and_then(|digits| digits.parse::<u64>().ok())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::report::testkit::{item, model};

    fn milestone(id: &str, title: &str, done: usize, total: usize) -> Milestone {
        Milestone {
            id: id.to_string(),
            title: title.to_string(),
            done,
            total,
        }
    }

    /// The list item of `id`, from its `<code>` up to its `</li>`.
    fn line_of<'a>(html: &'a str, id: &str) -> &'a str {
        let start = html
            .find(&format!("<code>{id}</code>"))
            .expect("a list item of the milestone");
        let end = html[start..]
            .find("</li>")
            .map_or(html.len(), |end| start + end);
        &html[start..end]
    }

    #[test]
    fn no_milestone_gives_an_empty_string() {
        assert_eq!(render(&model(Vec::new())), "");
    }

    #[test]
    fn an_open_milestone_is_listed_before_a_finished_one_with_its_count() {
        let mut m = model(Vec::new());
        m.milestones = vec![
            milestone("T-010", "Old and done", 5, 5),
            milestone("T-020", "Still going", 2, 5),
        ];
        let html = render(&m);
        assert!(html.starts_with("<section id=\"work\">\n<h2>Where the work stands</h2>"));
        assert!(html.find("<code>T-020</code>") < html.find("<code>T-010</code>"));
        assert!(line_of(&html, "T-020").contains("<span class=\"muted\">2 of 5 done</span>"));
        assert!(html.contains("<summary>Finished milestones (1)</summary>"));
    }

    #[test]
    fn open_milestones_are_listed_newest_first() {
        let mut m = model(Vec::new());
        m.milestones = vec![
            milestone("T-010", "Ten", 1, 3),
            milestone("T-030", "Thirty", 0, 2),
            milestone("T-020", "Twenty", 1, 4),
        ];
        let html = render(&m);
        let thirty = html.find("<code>T-030</code>");
        let twenty = html.find("<code>T-020</code>");
        let ten = html.find("<code>T-010</code>");
        assert!(thirty < twenty && twenty < ten);
        assert!(
            !html.contains("Finished milestones"),
            "no finished milestone, no folded list"
        );
    }

    #[test]
    fn a_finished_milestone_links_to_its_approved_digest_only() {
        let mut m = model(vec![
            item(
                Kind::Digest,
                "DIG-001",
                "approved",
                "Summed up",
                &[("milestone", "T-100")],
                &[("Summary", "Done.")],
            ),
            item(
                Kind::Digest,
                "DIG-002",
                "draft",
                "Not yet",
                &[("milestone", "T-090")],
                &[("Summary", "Draft.")],
            ),
        ]);
        m.milestones = vec![
            milestone("T-100", "With digest", 4, 4),
            milestone("T-090", "Draft digest", 3, 3),
            milestone("T-080", "No digest", 2, 2),
        ];
        let html = render(&m);
        assert!(line_of(&html, "T-100").contains("<a href=\"#e-DIG-001\">digest</a>"));
        assert!(
            !line_of(&html, "T-090").contains("digest</a>"),
            "a draft digest gives no link"
        );
        assert!(!line_of(&html, "T-080").contains("digest</a>"));
    }

    #[test]
    fn at_most_fifteen_finished_milestones_are_listed_the_newest_first() {
        let mut m = model(Vec::new());
        m.milestones = (1..=17)
            .map(|n| milestone(&format!("T-{n:03}"), "Finished", 1, 1))
            .collect();
        let html = render(&m);
        assert!(html.contains("<summary>Finished milestones (17)</summary>"));
        assert_eq!(html.matches("<li>").count(), 15);
        assert!(html.contains("<code>T-017</code>"));
        assert!(html.contains("<code>T-003</code>"));
        assert!(!html.contains("<code>T-002</code>"));
    }

    #[test]
    fn a_title_with_markup_is_escaped() {
        let mut m = model(Vec::new());
        m.milestones = vec![milestone("T-001", "Pumps <b>first</b>", 0, 1)];
        let html = render(&m);
        assert!(html.contains("Pumps &lt;b&gt;first&lt;/b&gt;"));
        assert!(!html.contains("<b>"));
    }
}
