//! *Needs you* on the overview page (R-REPORT-2): drafts oldest first, proposals, open assumptions
//! with `settle-by`, lessons that owe a check, entries in force that contradict each other, and
//! entries changed after approval. A group with no entry is left out; when no group has one the
//! part says that nothing needs a person.

use super::{Model, escape, section};
use crate::entry::{Kind, Status};
use crate::links;
use crate::store::Item;
use crate::time;
use chrono::{DateTime, FixedOffset};

/// The field that names what would settle an assumption (R-CTX-17).
const SETTLE_BY: &str = "settle-by";

/// The detail of an open assumption whose `settle-by` is empty.
const NOTHING_SETTLES: &str = "names nothing that would settle it";

/// The part: its groups in the order of R-REPORT-2, or a line that nothing needs a person.
pub fn render(model: &Model) -> String {
    let mut body = String::new();
    for (heading, lines) in groups(model) {
        if lines.is_empty() {
            continue;
        }
        body.push_str(&format!("<h3>{heading}</h3>\n<ul>\n"));
        for line in lines {
            body.push_str(&format!("<li>{line}</li>\n"));
        }
        body.push_str("</ul>\n");
    }
    if body.is_empty() {
        body.push_str("<p>Nothing needs you.</p>\n");
    }
    section(
        "needs",
        "Needs you",
        &format!("<div class=\"needs\">\n{body}</div>"),
    )
}

/// The groups of the part in their order, each with the `<li>` texts of its entries.
fn groups(model: &Model) -> Vec<(&'static str, Vec<String>)> {
    let items = &model.items;

    let mut waiting: Vec<&Item> = items
        .iter()
        .filter(|item| item.entry.status() == Some(Status::Draft))
        .collect();
    waiting.sort_by_key(|item| created(item));
    let drafts: Vec<String> = waiting
        .into_iter()
        .map(|item| {
            let days = time::days_between(&created_text(item), &model.generated);
            let age = if days == 1 {
                "1 day waiting".to_string()
            } else {
                format!("{days} days waiting")
            };
            line(item, Some(&age))
        })
        .collect();

    let proposals: Vec<String> = items
        .iter()
        .filter(|item| item.entry.status() == Some(Status::Proposed))
        .map(|item| line(item, None))
        .collect();

    let assumptions: Vec<String> = items
        .iter()
        .filter(|item| {
            item.entry.kind() == Some(Kind::Assumption)
                && item.entry.status() == Some(Status::Approved)
                && item.entry.field("state").as_deref() == Some("open")
        })
        .map(|item| {
            let settle = trimmed(item, SETTLE_BY);
            let detail = if settle.is_empty() {
                NOTHING_SETTLES.to_string()
            } else {
                format!("settle by: {settle}")
            };
            line(item, Some(&detail))
        })
        .collect();

    let lessons: Vec<String> = items
        .iter()
        .filter(|item| owes_check(item))
        .map(|item| line(item, Some(&format!("check: {}", trimmed(item, "check")))))
        .collect();

    let approved: Vec<&Item> = items
        .iter()
        .filter(|item| item.entry.status() == Some(Status::Approved))
        .collect();
    let contradictions: Vec<String> = links::contradictions(&approved)
        .into_iter()
        .map(|(first, second)| {
            format!(
                "<code>{}</code> and <code>{}</code>",
                escape(&first.entry.id()),
                escape(&second.entry.id()),
            )
        })
        .collect();

    let changed: Vec<String> = items
        .iter()
        .filter(|item| model.changed.contains(&item.entry.id()))
        .map(|item| line(item, None))
        .collect();

    vec![
        ("Drafts waiting", drafts),
        ("Proposals", proposals),
        ("Open assumptions", assumptions),
        ("Lessons that owe a check", lessons),
        (
            "Entries in force that contradict each other",
            contradictions,
        ),
        ("Changed after approval", changed),
    ]
}

/// Whether an entry is an approved lesson whose check is owed: its `check` is not empty and its
/// `check-state` is not `checked` (format.md, R-CTX-19).
fn owes_check(item: &Item) -> bool {
    item.entry.kind() == Some(Kind::Lesson)
        && item.entry.status() == Some(Status::Approved)
        && !trimmed(item, "check").is_empty()
        && trimmed(item, "check-state") != "checked"
}

/// The `<li>` text of an entry: the prefix of its ID in capitals, the ID, the title and, when
/// given, the detail in muted text. Every value is escaped.
fn line(item: &Item, detail: Option<&str>) -> String {
    let id = item.entry.id();
    let kind = Kind::of_id(&id).map_or("", Kind::prefix);
    let mut text = format!(
        "<span class=\"kind\">{}</span><code>{}</code> {}",
        escape(kind),
        escape(&id),
        escape(&item.entry.title()),
    );
    if let Some(detail) = detail {
        text.push_str(&format!(" <span class=\"muted\">{}</span>", escape(detail)));
    }
    text
}

/// The value of a field, trimmed; empty when the field is missing.
fn trimmed(item: &Item, key: &str) -> String {
    item.entry.field(key).unwrap_or_default().trim().to_string()
}

/// The `created` field of an entry, trimmed; empty when it is missing.
fn created_text(item: &Item) -> String {
    trimmed(item, "created")
}

/// The time an entry was created, for the order of the drafts; `None` when it does not parse.
fn created(item: &Item) -> Option<DateTime<FixedOffset>> {
    DateTime::parse_from_rfc3339(&created_text(item)).ok()
}

#[cfg(test)]
mod tests {
    use super::super::testkit::{item, model};
    use super::*;

    /// A draft created on `created`, with an invented title.
    fn draft(id: &str, created: &str, title: &str) -> Item {
        item(
            Kind::Decision,
            id,
            "draft",
            title,
            &[("created", created)],
            &[],
        )
    }

    #[test]
    fn an_empty_model_says_that_nothing_needs_you() {
        let page = render(&model(Vec::new()));
        assert!(page.contains("<section id=\"needs\">"));
        assert!(page.contains("<h2>Needs you</h2>"));
        assert!(page.contains("<p>Nothing needs you.</p>"));
        assert!(!page.contains("<h3>"));
    }

    #[test]
    fn drafts_are_listed_oldest_first_with_their_ages() {
        let page = render(&model(vec![
            draft("DEC-002", "2026-11-25T10:00:00+01:00", "Newer draft"),
            draft("DEC-001", "2026-11-20T10:00:00+01:00", "Older draft"),
            item(
                Kind::Finding,
                "FND-001",
                "draft",
                "Day-old draft",
                &[("created", "2026-11-28T10:00:00+01:00")],
                &[],
            ),
        ]));
        assert!(page.contains("<h3>Drafts waiting</h3>"));
        let older = page
            .find("<code>DEC-001</code>")
            .expect("DEC-001 is listed");
        let newer = page
            .find("<code>DEC-002</code>")
            .expect("DEC-002 is listed");
        let day_old = page
            .find("<code>FND-001</code>")
            .expect("FND-001 is listed");
        assert!(older < newer && newer < day_old);
        assert!(page.contains("<span class=\"muted\">9 days waiting</span>"));
        assert!(page.contains("<span class=\"muted\">4 days waiting</span>"));
        assert!(page.contains("<span class=\"muted\">1 day waiting</span>"));
    }

    #[test]
    fn a_proposal_is_listed_without_detail() {
        let page = render(&model(vec![item(
            Kind::Decision,
            "DEC-005",
            "proposed",
            "Use the shared cache",
            &[],
            &[],
        )]));
        assert!(page.contains("<h3>Proposals</h3>"));
        assert!(page.contains(
            "<span class=\"kind\">DEC</span><code>DEC-005</code> Use the shared cache</li>"
        ));
        assert!(!page.contains("Nothing needs you."));
    }

    #[test]
    fn an_open_assumption_says_what_settles_it_or_that_nothing_does() {
        let page = render(&model(vec![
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
        ]));
        assert!(page.contains("<h3>Open assumptions</h3>"));
        assert!(page.contains(
            "<code>ASM-001</code> The seal holds <span class=\"muted\">settle by: A two-week soak test</span>"
        ));
        assert!(page.contains(
            "<code>ASM-002</code> The vendor answers <span class=\"muted\">names nothing that would settle it</span>"
        ));
    }

    #[test]
    fn a_lesson_that_owes_a_check_is_listed_and_a_checked_one_is_not() {
        let page = render(&model(vec![
            item(
                Kind::Lesson,
                "LES-001",
                "approved",
                "Seal lesson",
                &[
                    ("check", "Re-run the seal test in March"),
                    ("check-state", "owed"),
                ],
                &[],
            ),
            item(
                Kind::Lesson,
                "LES-002",
                "approved",
                "Pump lesson",
                &[
                    ("check", "Re-run the pump test"),
                    ("check-state", "checked"),
                ],
                &[],
            ),
            item(
                Kind::Lesson,
                "LES-003",
                "approved",
                "Unchecked lesson without a check",
                &[],
                &[],
            ),
        ]));
        assert!(page.contains("<h3>Lessons that owe a check</h3>"));
        assert!(page.contains(
            "<code>LES-001</code> Seal lesson <span class=\"muted\">check: Re-run the seal test in March</span>"
        ));
        assert!(!page.contains("LES-002"));
        assert!(!page.contains("LES-003"));
    }

    #[test]
    fn two_decisions_naming_each_other_as_contradicting_are_one_line() {
        let page = render(&model(vec![
            item(
                Kind::Decision,
                "DEC-010",
                "approved",
                "Keep the old pump",
                &[("contradicts", "DEC-011")],
                &[],
            ),
            item(
                Kind::Decision,
                "DEC-011",
                "approved",
                "Replace the pump",
                &[],
                &[],
            ),
        ]));
        assert!(page.contains("<h3>Entries in force that contradict each other</h3>"));
        assert!(page.contains("<li><code>DEC-010</code> and <code>DEC-011</code></li>"));
    }

    #[test]
    fn an_entry_changed_after_approval_is_listed() {
        let mut changed = model(vec![item(
            Kind::Decision,
            "DEC-020",
            "approved",
            "Pin the toolchain",
            &[],
            &[],
        )]);
        changed.changed.insert("DEC-020".to_string());
        let page = render(&changed);
        assert!(page.contains("<h3>Changed after approval</h3>"));
        assert!(page.contains("<code>DEC-020</code> Pin the toolchain</li>"));
    }

    #[test]
    fn a_title_with_markup_is_escaped() {
        let page = render(&model(vec![draft(
            "FND-009",
            "2026-11-20T10:00:00+01:00",
            "<script>alert(1)</script>",
        )]));
        assert!(!page.contains("<script>"));
        assert!(page.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));
    }

    #[test]
    fn a_rejected_entry_is_not_listed_anywhere() {
        let page = render(&model(vec![
            item(
                Kind::Decision,
                "DEC-030",
                "rejected",
                "Rejected idea",
                &[("rejected-reason", "Too costly")],
                &[],
            ),
            item(
                Kind::Assumption,
                "ASM-003",
                "rejected",
                "Rejected assumption",
                &[("state", "open")],
                &[],
            ),
            item(
                Kind::Lesson,
                "LES-004",
                "rejected",
                "Rejected lesson",
                &[("check", "Ask again"), ("check-state", "owed")],
                &[],
            ),
        ]));
        assert!(page.contains("<p>Nothing needs you.</p>"));
        for id in ["DEC-030", "ASM-003", "LES-004"] {
            assert!(!page.contains(id), "{id} is listed");
        }
    }

    #[test]
    fn a_confirmed_or_wrong_assumption_is_not_open() {
        let page = render(&model(vec![
            item(
                Kind::Assumption,
                "ASM-001",
                "approved",
                "Confirmed",
                &[("state", "confirmed")],
                &[],
            ),
            item(
                Kind::Assumption,
                "ASM-002",
                "approved",
                "Wrong",
                &[("state", "wrong")],
                &[],
            ),
        ]));
        assert!(page.contains("<p>Nothing needs you.</p>"));
        assert!(!page.contains("Open assumptions"));
    }
}
