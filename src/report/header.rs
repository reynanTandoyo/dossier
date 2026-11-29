//! The header of the overview page (R-REPORT-2): the project code, the time of the snapshot and
//! the counts of entries by kind and status.

use super::{Model, escape};
use crate::entry::{Kind, Status};

/// The statuses in the order the counts list them.
const STATUSES: [Status; 7] = [
    Status::Approved,
    Status::Draft,
    Status::Proposed,
    Status::Declined,
    Status::Rejected,
    Status::Superseded,
    Status::Retired,
];

/// The header: `<h1>` with the code, the snapshot time and, when any entry is counted, one list
/// item per kind.
pub fn render(model: &Model) -> String {
    let mut out = format!(
        "<header>\n<h1>{} · overview</h1>\n<p class=\"muted\">Snapshot of {}</p>\n",
        escape(&model.code),
        escape(&model.generated),
    );
    let lines = count_lines(model);
    if !lines.is_empty() {
        out.push_str("<ul class=\"counts\">\n");
        for line in lines {
            out.push_str(&format!("<li>{line}</li>\n"));
        }
        out.push_str("</ul>\n");
    }
    out.push_str("</header>\n");
    out
}

/// One line per kind that has entries, in the order of `Kind::all`, for example
/// `<strong>3</strong> decision (2 approved, 1 draft)`. An entry with no kind or no status is not
/// counted.
fn count_lines(model: &Model) -> Vec<String> {
    let mut lines = Vec::new();
    for kind in Kind::all() {
        let statuses: Vec<Status> = model
            .items
            .iter()
            .filter(|item| item.entry.kind() == Some(kind))
            .filter_map(|item| item.entry.status())
            .collect();
        if statuses.is_empty() {
            continue;
        }
        let parts: Vec<String> = STATUSES
            .iter()
            .filter_map(|status| {
                let n = statuses.iter().filter(|s| **s == *status).count();
                (n > 0).then(|| format!("{n} {}", status.name()))
            })
            .collect();
        lines.push(format!(
            "<strong>{}</strong> {} ({})",
            statuses.len(),
            kind.name(),
            parts.join(", ")
        ));
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::report::testkit::{item, model};

    #[test]
    fn an_empty_model_has_the_code_and_no_list() {
        let html = render(&model(Vec::new()));
        assert!(html.contains("<h1>P-001 · overview</h1>"));
        assert!(html.contains("Snapshot of 2026-11-29T10:00:00+01:00"));
        assert!(!html.contains("<ul"));
    }

    #[test]
    fn the_counts_list_each_kind_with_its_statuses_in_order() {
        let m = model(vec![
            item(Kind::Decision, "DEC-001", "approved", "A", &[], &[]),
            item(Kind::Decision, "DEC-002", "approved", "B", &[], &[]),
            item(Kind::Decision, "DEC-003", "draft", "C", &[], &[]),
            item(Kind::Finding, "FND-001", "approved", "D", &[], &[]),
        ]);
        let html = render(&m);
        let decision = html
            .find("<strong>3</strong> decision (2 approved, 1 draft)")
            .expect("the decisions are counted");
        let finding = html
            .find("<strong>1</strong> finding (1 approved)")
            .expect("the finding is counted");
        assert!(decision < finding);
    }

    #[test]
    fn the_code_is_escaped() {
        let mut m = model(Vec::new());
        m.code = "<b>X".to_string();
        let html = render(&m);
        assert!(html.contains("<h1>&lt;b&gt;X · overview</h1>"));
        assert!(!html.contains("<b>"));
    }

    #[test]
    fn a_kind_without_entries_is_not_listed() {
        let m = model(vec![item(
            Kind::Decision,
            "DEC-001",
            "approved",
            "A",
            &[],
            &[],
        )]);
        let html = render(&m);
        assert!(html.contains("decision (1 approved)"));
        assert!(!html.contains("finding"));
        assert!(!html.contains("assumption"));
    }
}
