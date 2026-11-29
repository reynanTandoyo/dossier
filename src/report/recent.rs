//! *Last 7 days* on the overview page (R-REPORT-2): the events of the journal of the last seven
//! days, newest first, grouped by date. Older events sit in a fold, the 30 newest of them.

use super::{Model, escape, section};
use crate::journal::Record;
use std::collections::BTreeMap;

/// How many older events the fold shows, the newest first.
const EARLIER: usize = 30;

/// The part, or an empty string when the journal is empty.
pub fn render(model: &Model) -> String {
    // The journal is oldest first; the page shows the newest first.
    let (recent, older): (Vec<&Record>, Vec<&Record>) = model
        .journal
        .iter()
        .rev()
        .partition(|record| is_recent(record, model));
    let mut body = groups(&recent);
    let earlier: Vec<&Record> = older.into_iter().take(EARLIER).collect();
    if !earlier.is_empty() {
        body.push_str(&format!(
            "<details>\n<summary>Earlier</summary>\n{}</details>\n",
            groups(&earlier)
        ));
    }
    section("recent", "Last 7 days", &body)
}

/// Whether the record is 0 to 6 whole days before the snapshot. A record newer than the snapshot
/// counts as 0 days old, so it is never left out.
fn is_recent(record: &Record, model: &Model) -> bool {
    let age = crate::time::days_between(&record.time, &model.generated).max(0);
    age <= 6
}

/// The records, given newest first, grouped by date with the dates newest first. Each date is a
/// heading and a list; the records of a date keep the order they were given in.
fn groups(records: &[&Record]) -> String {
    let mut by_date: BTreeMap<&str, Vec<&Record>> = BTreeMap::new();
    for &record in records {
        by_date
            .entry(crate::time::date(&record.time))
            .or_default()
            .push(record);
    }
    let mut out = String::new();
    for (day, list) in by_date.iter().rev() {
        out.push_str(&format!("<h3>{}</h3>\n<ul>\n", escape(day)));
        for record in list {
            out.push_str(&line(record));
        }
        out.push_str("</ul>\n");
    }
    out
}

/// One event as a list item: the clock (characters 11 to 16 of the time stamp), who, what, the ID
/// when there is one and the detail when there is one. Every value is escaped.
fn line(record: &Record) -> String {
    let clock: String = record.time.chars().skip(11).take(5).collect();
    let who = if record.llm {
        format!("{} via {}", record.person, record.name)
    } else {
        record.person.clone()
    };
    let id = if record.id.is_empty() {
        String::new()
    } else {
        format!(" <code>{}</code>", escape(&record.id))
    };
    let detail = if record.detail.is_empty() {
        String::new()
    } else {
        format!(" {}", escape(&record.detail))
    };
    format!(
        "<li><span class=\"muted\">{}</span> {} {}{}{}</li>\n",
        escape(&clock),
        escape(&who),
        escape(&record.event),
        id,
        detail
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::report::testkit::model;

    fn record(time: &str, id: &str, detail: &str) -> Record {
        Record {
            time: time.into(),
            name: "anna".into(),
            person: "anna".into(),
            llm: false,
            command: "found".into(),
            id: id.into(),
            event: "created".into(),
            detail: detail.into(),
        }
    }

    #[test]
    fn no_record_gives_an_empty_string() {
        assert_eq!(render(&model(Vec::new())), "");
    }

    #[test]
    fn records_of_two_days_are_grouped_under_two_dates_newest_first() {
        let mut m = model(Vec::new());
        m.journal = vec![
            record("2026-11-27T21:46:22+01:00", "FND-001", ""),
            record("2026-11-28T08:15:00+01:00", "FND-002", ""),
            record("2026-11-28T17:05:00+01:00", "FND-003", ""),
        ];
        let html = render(&m);
        let day_28 = html
            .find("<h3>2026-11-28</h3>")
            .expect("a heading for the 28th");
        let day_27 = html
            .find("<h3>2026-11-27</h3>")
            .expect("a heading for the 27th");
        let newest = html.find("FND-003").expect("the newest record");
        let older = html.find("FND-002").expect("the older record of the 28th");
        let oldest = html.find("FND-001").expect("the record of the 27th");
        assert!(day_28 < newest && newest < older && older < day_27 && day_27 < oldest);
        assert!(html.contains(
            "<li><span class=\"muted\">21:46</span> anna created <code>FND-001</code></li>"
        ));
    }

    #[test]
    fn an_llm_record_shows_the_person_via_the_llm() {
        let mut m = model(Vec::new());
        m.journal = vec![Record {
            llm: true,
            name: "anna-claude".into(),
            ..record("2026-11-28T09:00:00+01:00", "LES-004", "")
        }];
        assert!(render(&m).contains(
            "<li><span class=\"muted\">09:00</span> anna via anna-claude created <code>LES-004</code></li>"
        ));
    }

    #[test]
    fn a_record_without_an_id_shows_no_code_part() {
        let mut m = model(Vec::new());
        m.journal = vec![record("2026-11-28T09:00:00+01:00", "", "waiting")];
        let html = render(&m);
        assert!(html.contains("<li><span class=\"muted\">09:00</span> anna created waiting</li>"));
        assert!(!html.contains("<code>"));
    }

    #[test]
    fn a_record_of_eight_days_is_in_the_fold_and_one_of_three_days_is_not() {
        let mut m = model(Vec::new());
        m.journal = vec![
            record("2026-11-21T10:00:00+01:00", "OLD-001", ""),
            record("2026-11-26T09:00:00+01:00", "NEW-001", ""),
        ];
        let html = render(&m);
        let (recent, earlier) = html.split_once("<details>").expect("a fold");
        assert!(recent.contains("NEW-001") && !recent.contains("OLD-001"));
        assert!(earlier.contains("OLD-001") && !earlier.contains("NEW-001"));
    }

    #[test]
    fn the_fold_holds_at_most_the_30_newest_older_records() {
        let mut m = model(Vec::new());
        m.journal = (0..40)
            .map(|i| {
                record(
                    &format!("2026-11-20T10:{i:02}:00+01:00"),
                    &format!("OLD-{i:03}"),
                    "",
                )
            })
            .collect();
        let html = render(&m);
        let (_, earlier) = html.split_once("<details>").expect("a fold");
        assert_eq!(earlier.matches("<li>").count(), 30);
        assert!(earlier.contains("OLD-039"));
        assert!(!earlier.contains("OLD-009"));
    }

    #[test]
    fn a_detail_with_markup_is_escaped() {
        let mut m = model(Vec::new());
        m.journal = vec![record(
            "2026-11-28T09:00:00+01:00",
            "FND-009",
            "<b>bold</b> & more",
        )];
        let html = render(&m);
        assert!(html.contains("&lt;b&gt;bold&lt;/b&gt; &amp; more"));
        assert!(!html.contains("<b>"));
    }
}
