//! Runs the built program for the `Topics:` line of `brief` and the topics after the ID of a
//! decision (R-TOPIC-5, R-TOPIC-1), and the news line (R-READ-11).
//! Each test runs in its own temporary project folder with the clock fixed; the names and texts
//! are invented.

mod common;
#[path = "support/brief.rs"]
mod support;

use common::Project;
use support::{
    NOW, brief, brief_now, learn_in_team, mark_seen, tag_project, with_team, write_digest,
};

#[test]
fn the_news_line_appears_after_an_approval_and_not_before() {
    let project = Project::new();
    mark_seen(&project, "2026-11-21T09:00:00+01:00");

    let before = brief_now(&project, "2026-11-21T09:30:00+01:00");
    assert!(!before.contains("dossier status --since last"), "{before}");

    project
        .run_at(
            "anna",
            "2026-11-21T10:00:00+01:00",
            &[
                "found",
                "The mass flow oscillates again.",
                "--title",
                "Oscillation again",
            ],
        )
        .success();
    let after = brief_now(&project, "2026-11-21T11:00:00+01:00");
    assert_eq!(
        after.lines().last(),
        Some("1 new entry since 2026-11-21: dossier status --since last"),
        "{after}"
    );

    // The person's run of `status --since last` moves the marker, and the news is then old.
    mark_seen(&project, "2026-11-21T11:30:00+01:00");
    let again = brief_now(&project, "2026-11-21T12:00:00+01:00");
    assert!(!again.contains("dossier status --since last"), "{again}");
}

#[test]
fn an_approval_in_the_team_counts_as_news_and_a_draft_does_not() {
    let project = Project::new();
    let team = with_team(&project);
    mark_seen(&project, "2026-11-21T09:00:00+01:00");
    learn_in_team(
        &project,
        &team,
        "anna",
        "2026-11-21T10:00:00+01:00",
        "The team's statement.",
        "Team lesson",
        "axial compressor",
    )
    .success();
    learn_in_team(
        &project,
        &team,
        "anna - claude",
        "2026-11-21T10:15:00+01:00",
        "A team draft.",
        "Team draft",
        "axial compressor",
    )
    .success();
    project
        .run_at(
            "anna",
            "2026-11-21T10:30:00+01:00",
            &[
                "found",
                "A finding of the project.",
                "--title",
                "Project finding",
            ],
        )
        .success();

    let text = brief_now(&project, "2026-11-21T11:00:00+01:00");

    assert_eq!(
        text.lines().last(),
        Some("2 new entries since 2026-11-21: dossier status --since last"),
        "{text}"
    );
}

#[test]
fn without_a_marker_there_is_no_news_line() {
    let project = Project::new();
    project
        .run_at(
            "anna",
            "2026-11-21T10:00:00+01:00",
            &[
                "found",
                "A finding of the project.",
                "--title",
                "Project finding",
            ],
        )
        .success();

    let text = brief_now(&project, "2026-11-21T11:00:00+01:00");

    assert!(!text.contains("dossier status --since last"), "{text}");
}

/// The line of the brief that names the topics of the invented project, after the tags line.
const TOPICS_LINE: &str = "Topics: pumps (2), rig (0) · dossier list --topic <name>";

/// Writes an approved decision numbered `number`, as the file `decide` writes it, with the field
/// `topic` when `topic` is given and the field `task` when `task` is given.
fn write_decision_about(project: &Project, number: usize, topic: Option<&str>, task: Option<&str>) {
    let id = format!("DEC-{number:03}");
    let mut fields = String::new();
    if let Some(task) = task {
        fields.push_str(&format!("- task: {task}\n"));
    }
    if let Some(topic) = topic {
        fields.push_str(&format!("- topic: {topic}\n"));
    }
    let text = format!(
        "<!-- dossier-format: 1 -->\n\
         # {id} · Decision {number}\n\
         \n\
         - kind: decision\n\
         - status: approved\n\
         - created: {NOW}\n\
         - author: anna\n\
         - approved: {NOW} by anna\n\
         - valid-from: {NOW}\n\
         {fields}\
         - history: {NOW} anna: created\n\
         - history: {NOW} anna: approved\n\
         \n\
         ## Decision\n\
         \n\
         Decision number {number} of the invented project.\n\
         \n\
         ## Reason\n\
         \n\
         Reason number {number} of the invented project.\n"
    );
    project.write(
        &format!("DOSSIER/decisions/{id}-decision-{number}.md"),
        &text,
    );
}

/// A project with the topics pumps and rig, two decisions naming pumps and one naming no topic.
fn project_with_topics() -> Project {
    let project = Project::new();
    project.run("anna", &["topics", "add", "pumps"]).success();
    project.run("anna", &["topics", "add", "rig"]).success();
    write_decision_about(&project, 1, Some("pumps"), None);
    write_decision_about(&project, 2, Some("pumps"), None);
    write_decision_about(&project, 3, None, None);
    project
}

#[test]
fn the_topics_line_comes_after_the_tags_line_with_the_decisions_of_each_topic() {
    let project = project_with_topics();
    tag_project(&project);
    let text = brief(&project, &[], None);
    let lines: Vec<&str> = text.lines().collect();
    let tags = lines
        .iter()
        .position(|line| line.starts_with("tags: "))
        .unwrap_or_else(|| panic!("no tags line in {text}"));
    assert_eq!(lines[tags + 1], TOPICS_LINE, "{text}");
}

#[test]
fn without_tags_the_topics_line_comes_after_the_project_line() {
    let project = project_with_topics();
    let text = brief(&project, &[], None);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines[0], "Project P-001", "{text}");
    assert_eq!(lines[1], TOPICS_LINE, "{text}");
}

#[test]
fn a_project_without_topics_has_no_topics_line_and_no_topics_in_the_data() {
    let project = Project::new();
    write_decision_about(&project, 1, Some("pumps"), None);
    let text = brief(&project, &[], None);
    assert!(!text.contains("Topics:"), "{text}");
    let json_text = brief(&project, &["--json"], None);
    let envelope: serde_json::Value =
        serde_json::from_str(json_text.trim()).expect("one JSON line");
    assert_eq!(
        envelope["data"]["topics"],
        serde_json::json!([]),
        "{json_text}"
    );
}

#[test]
fn the_json_data_gives_each_topic_with_its_decisions_in_force() {
    let project = project_with_topics();
    let text = brief(&project, &["--json"], None);
    let envelope: serde_json::Value = serde_json::from_str(text.trim()).expect("one JSON line");
    assert_eq!(
        envelope["data"]["topics"],
        serde_json::json!([
            {"name": "pumps", "decisions": 2},
            {"name": "rig", "decisions": 0}
        ]),
        "{text}"
    );
}

#[test]
fn a_decision_a_digest_sums_up_still_counts_for_its_topic() {
    let project = project_with_topics();
    write_decision_about(&project, 4, Some("pumps"), Some("T-001"));
    write_digest(
        &project,
        "DIG-001",
        "approved",
        "M1",
        "T-001",
        "Summary of the invented milestone.",
    );
    let text = brief(&project, &[], None);
    // DEC-001 and DEC-002 name pumps too: DEC-004, summed up by the digest, is counted as well.
    assert!(
        text.lines()
            .any(|line| line == "Topics: pumps (3), rig (0) · dossier list --topic <name>"),
        "{text}"
    );
    assert!(!text.contains("DEC-004"), "{text}");
}

#[test]
fn a_decision_names_its_topics_in_brackets_after_its_id_and_one_without_topic_keeps_its_line() {
    let project = Project::new();
    write_decision_about(&project, 1, Some("pumps, rig"), None);
    write_decision_about(&project, 2, None, None);
    let text = brief(&project, &[], None);
    assert!(
        text.lines()
            .any(|line| line == "DEC-001 · [pumps, rig] Decision 1 (anna, 2026-11-20)"),
        "{text}"
    );
    assert!(
        text.lines()
            .any(|line| line == "DEC-002 · Decision 2 (anna, 2026-11-20)"),
        "{text}"
    );
    assert!(!text.contains("DEC-002 · ["), "{text}");
}

#[test]
fn the_shortened_decision_line_names_its_topics_too() {
    let project = Project::new();
    for number in 1..=30 {
        write_decision_about(
            &project,
            number,
            (number == 30).then_some("pumps, rig"),
            None,
        );
    }

    let text = brief(&project, &["--budget", "10"], None);

    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 10, "{text}");
    assert!(
        lines.contains(&"DEC-030 · [pumps, rig] Decision 30 (anna, 2026-11-20)"),
        "{text}"
    );
    // DEC-030 is shortened to its line: its reason is not printed.
    assert!(
        !text.contains("  Reason number 30 of the invented project."),
        "{text}"
    );
}
