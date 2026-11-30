//! Runs the built program for `retag`: a tag is renamed, or merged into a tag the entry already
//! has, in every entry that carries it; each changed entry gets one history line and one journal
//! line, and the others keep their bytes. Each test runs in its own temporary project folder with
//! the clock fixed by `common::Project` (2026-11-20T10:00:00+01:00).

mod common;

use common::Project;
use dossier::entry::{Entry, Status};

/// The fixed clock of `common::Project`, as it appears in history lines.
const WHEN: &str = "2026-11-20T10:00:00+01:00";

/// Invented text for a finding and a lesson used by the tests.
const EVIDENCE: &str = "Runs 12 and 13, monitor plots in results.";
const STATEMENT: &str = "Steady mixing-plane runs overpredict the stall margin.";
const VALID_FOR: &str = "An invented test rig with a tip Mach number above 1.1.";
const LESSON_EVIDENCE: &str = "An invented comparison of two speedlines, section 1.";

/// The text of the entry file with `id`.
fn text_of(project: &Project, id: &str) -> String {
    std::fs::read_to_string(project.entry_file(id)).expect("the entry file can be read")
}

/// The entry with `id`, parsed.
fn entry_of(project: &Project, id: &str) -> Entry {
    Entry::parse(&text_of(project, id)).expect("the file is an entry")
}

/// A finding written by anna, a person, with the tags given (comma-separated).
fn finding(project: &Project, observation: &str, tags: &str) {
    project.stdout(
        "anna",
        &[
            "found",
            observation,
            "--evidence",
            EVIDENCE,
            "--machine",
            "axial compressor",
            "--tags",
            tags,
        ],
    );
}

/// A lesson written by anna, a person, with the tags given: approved at once.
fn anna_learns(project: &Project, tags: &str) {
    project.stdout(
        "anna",
        &[
            "learn",
            STATEMENT,
            "--valid-for",
            VALID_FOR,
            "--evidence",
            LESSON_EVIDENCE,
            "--confidence",
            "simulated",
            "--tags",
            tags,
        ],
    );
}

#[test]
fn retag_renames_the_tag_in_every_entry_that_carries_it_and_leaves_the_others() {
    let project = Project::new();
    finding(&project, "An invented surge at 0.9 of design speed.", "rig");
    finding(
        &project,
        "An invented stall cell in the second stage.",
        "cache, Rig",
    );
    finding(&project, "An invented hot spot on the rotor tip.", "cache");
    let untouched = text_of(&project, "FND-003");

    project
        .run("anna", &["retag", "rig", "test-rig"])
        .success()
        .stdout("2 entries: tag rig renamed to test-rig\nFND-001\nFND-002\n");

    assert_eq!(entry_of(&project, "FND-001").list("tags"), ["test-rig"]);
    assert_eq!(
        entry_of(&project, "FND-002").list("tags"),
        ["cache", "test-rig"]
    );
    assert_eq!(text_of(&project, "FND-003"), untouched);

    let history = format!("- history: {WHEN} anna: changed — tags: rig to test-rig\n");
    assert_eq!(text_of(&project, "FND-001").matches(&history).count(), 1);
    assert_eq!(text_of(&project, "FND-002").matches(&history).count(), 1);

    let journal: Vec<String> = project
        .entry_journal()
        .iter()
        .filter(|record| record.event == "changed" && record.detail == "tags: rig to test-rig")
        .map(|record| record.id.clone())
        .collect();
    assert_eq!(journal, ["FND-001", "FND-002"]);
}

#[test]
fn an_entry_that_already_carries_the_new_tag_keeps_it_once() {
    let project = Project::new();
    finding(
        &project,
        "An invented drift in the inlet guide vanes.",
        "rig,test-rig",
    );

    let output = project.stdout("anna", &["retag", "rig", "test-rig"]);

    assert!(output.contains("merged into test-rig"), "{output}");
    assert_eq!(entry_of(&project, "FND-001").list("tags"), ["test-rig"]);
    let history = format!("- history: {WHEN} anna: changed — tags: rig to test-rig\n");
    assert_eq!(text_of(&project, "FND-001").matches(&history).count(), 1);
}

#[test]
fn an_llm_retagging_an_approved_lesson_keeps_it_approved_and_check_passes() {
    let project = Project::new();
    anna_learns(&project, "rig");
    assert_eq!(
        entry_of(&project, "LES-001").status(),
        Some(Status::Approved)
    );

    let output = project.stdout("anna-claude", &["retag", "rig", "test-rig"]);

    assert!(output.contains("LES-001"), "{output}");
    let entry = entry_of(&project, "LES-001");
    assert_eq!(entry.status(), Some(Status::Approved));
    assert_eq!(entry.list("tags"), ["test-rig"]);
    let text = text_of(&project, "LES-001");
    assert!(
        text.contains(&format!(
            "- history: {WHEN} anna via anna-claude: changed — tags: rig to test-rig\n"
        )),
        "{text}"
    );
    assert!(!text.contains("back to draft"), "{text}");
    project.run("anna", &["check"]).success();
}

#[test]
fn a_dry_run_changes_no_file_and_writes_no_journal_line() {
    let project = Project::new();
    finding(&project, "An invented surge at 0.9 of design speed.", "rig");
    let before = text_of(&project, "FND-001");
    let journal_lines = project.entry_journal().len();

    project
        .run("anna", &["--dry-run", "retag", "rig", "test-rig"])
        .success();

    assert_eq!(text_of(&project, "FND-001"), before);
    assert_eq!(project.entry_journal().len(), journal_lines);
}

#[test]
fn a_tag_no_entry_carries_is_reported_and_nothing_changes() {
    let project = Project::new();
    finding(&project, "An invented surge at 0.9 of design speed.", "rig");
    let before = text_of(&project, "FND-001");

    project
        .run("anna", &["retag", "Nosuch", "other"])
        .success()
        .stdout("no entry carries the tag nosuch\n");

    assert_eq!(text_of(&project, "FND-001"), before);
}

#[test]
fn an_empty_tag_the_same_tag_or_a_tag_with_a_comma_is_a_usage_error() {
    let project = Project::new();
    finding(&project, "An invented surge at 0.9 of design speed.", "rig");
    let before = text_of(&project, "FND-001");

    for args in [
        ["retag", " ", "x"],
        ["retag", "rig", "RIG"],
        ["retag", "rig", "a,b"],
    ] {
        project.run("anna", &args).code(2);
    }

    assert_eq!(text_of(&project, "FND-001"), before);
}
