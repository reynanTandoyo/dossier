//! Runs the built program for `brief` of one project: the decisions in full, the other approved
//! entries by title, the marks, the line limit, the remote line, review dates, and what a worker
//! session gets.
//! Each test runs in its own temporary project folder with the clock fixed; the names and texts
//! are invented.

mod common;
#[path = "support/brief.rs"]
mod support;

use common::Project;
use std::fs;
use support::{NOW, SSH, brief, brief_now, project_with_entries};

#[test]
fn the_brief_gives_decisions_in_full_and_the_other_approved_entries_by_title() {
    let project = project_with_entries();

    let text = brief(&project, &[], None);

    assert_eq!(
        text.lines().collect::<Vec<&str>>(),
        vec![
            "Project P-001",
            "## Decisions in force",
            "DEC-001 · Transient speedline points (anna, 2026-11-20)",
            "  Run the last speedline points transient.",
            "  Steady runs stall before the transient run does.",
            "## Open assumptions",
            "ASM-001 · Uniform inlet profile",
            "## Findings",
            "FND-001 · Steady run stalls at low flow",
            "## Lessons",
            "LES-001 · Mixing-plane stall margin",
            "1 draft is waiting: dossier drafts",
        ]
    );
}

#[test]
fn a_draft_and_a_superseded_decision_are_never_printed() {
    let project = Project::new();
    project
        .run(
            "anna",
            &[
                "decide",
                "Run the first speedline plan.",
                "--reason",
                "It was the first plan.",
                "--title",
                "First plan",
            ],
        )
        .success();
    project
        .run(
            "anna",
            &[
                "decide",
                "Run the second speedline plan.",
                "--reason",
                "It replaces the first plan.",
                "--title",
                "Second plan",
            ],
        )
        .success();
    project
        .run("anna", &["supersede", "DEC-001", "--by", "DEC-002"])
        .success();
    project
        .run(
            "ben-codex",
            &[
                "learn",
                "An unapproved statement.",
                "--valid-for",
                "Nothing yet.",
                "--evidence",
                "Nothing yet.",
                "--confidence",
                "guess",
                "--title",
                "Unapproved lesson title",
            ],
        )
        .success();
    project
        .run(
            "anna-claude",
            &[
                "learn",
                "Another unapproved statement.",
                "--valid-for",
                "Nothing yet.",
                "--evidence",
                "Nothing yet.",
                "--confidence",
                "guess",
                "--title",
                "Second unapproved lesson",
            ],
        )
        .success();

    let text = brief(&project, &[], None);

    assert!(
        text.contains("DEC-002 · Second plan (anna, 2026-11-20)"),
        "{text}"
    );
    assert!(!text.contains("First plan"), "{text}");
    assert!(!text.contains("Run the first speedline plan."), "{text}");
    assert!(!text.contains("Unapproved lesson title"), "{text}");
    assert!(!text.contains("Second unapproved lesson"), "{text}");
    assert!(
        text.contains("2 drafts are waiting: dossier drafts"),
        "{text}"
    );
}

#[test]
fn with_70_decisions_the_brief_has_at_most_60_lines_and_ends_with_the_left_out_line() {
    let project = Project::new();
    for number in 1..=70 {
        let decision = format!("Decision number {number} of the invented project.");
        let reason = format!("Reason number {number} of the invented project.");
        let title = format!("Decision {number}");
        project
            .run(
                "anna",
                &[
                    "decide",
                    decision.as_str(),
                    "--reason",
                    reason.as_str(),
                    "--title",
                    title.as_str(),
                ],
            )
            .success();
    }

    let text = brief(&project, &[], None);

    let lines: Vec<&str> = text.lines().collect();
    assert!(lines.len() <= 60, "{} lines:\n{text}", lines.len());
    assert_eq!(
        lines.last(),
        Some(&"13 entries left out: dossier list"),
        "{text}"
    );
    // All 70 are shortened to their title lines (72 lines). 13 must go: 1 project line, 1
    // heading, 57 decisions and the left-out line make 60. The newest 57 are kept.
    assert!(
        text.contains("DEC-070 · Decision 70 (anna, 2026-11-20)"),
        "{text}"
    );
    assert!(
        text.contains("DEC-014 · Decision 14 (anna, 2026-11-20)"),
        "{text}"
    );
    assert!(!text.contains("DEC-013 ·"), "{text}");
    assert!(!text.contains("Reason number 70"), "{text}");
}

#[test]
fn two_runs_give_identical_output() {
    let project = project_with_entries();

    let first = brief(&project, &[], None);
    let second = brief(&project, &[], None);

    assert_eq!(first, second);
}

#[test]
fn an_approved_lesson_changed_by_hand_is_marked() {
    let project = Project::new();
    project
        .run(
            "anna",
            &[
                "learn",
                "Steady runs overpredict the stall margin.",
                "--valid-for",
                "Transonic front stages.",
                "--evidence",
                "Speedline comparison, section 4.2.",
                "--confidence",
                "simulated",
                "--title",
                "Stall margin lesson",
            ],
        )
        .success();
    project
        .run(
            "anna",
            &[
                "learn",
                "Steady runs converge at low mass flow.",
                "--valid-for",
                "Subsonic rear stages.",
                "--evidence",
                "Speedline comparison, section 5.",
                "--confidence",
                "experience",
                "--title",
                "Unchanged lesson",
            ],
        )
        .success();
    let path = project.entry_file("LES-001");
    let text = fs::read_to_string(&path).expect("the lesson file");
    fs::write(&path, text.replace("overpredict", "underpredict")).expect("change it by hand");

    let text = brief(&project, &[], None);

    assert!(
        text.lines()
            .any(|line| line == "LES-001 · Stall margin lesson [changed after approval]"),
        "{text}"
    );
    assert!(
        text.lines()
            .any(|line| line == "LES-002 · Unchanged lesson"),
        "{text}"
    );
}

#[test]
fn a_dead_end_finding_is_marked() {
    let project = Project::new();
    project
        .run(
            "anna",
            &[
                "found",
                "Halving the time step kept the oscillation.",
                "--dead-end",
                "--title",
                "Smaller time step",
            ],
        )
        .success();

    let text = brief(&project, &[], None);

    assert!(
        text.lines()
            .any(|line| line == "FND-001 · Smaller time step (dead end)"),
        "{text}"
    );
}

#[test]
fn in_remote_mode_the_first_line_names_the_project_and_the_server_folder() {
    let project = project_with_entries();

    let text = brief(&project, &[], Some(SSH));

    let expected = format!(
        "Project P-001 on the server in {}",
        project.root().display()
    );
    assert_eq!(text.lines().next(), Some(expected.as_str()), "{text}");
    assert!(!text.lines().any(|line| line == "Project P-001"), "{text}");
    assert!(
        text.contains("DEC-001 · Transient speedline points"),
        "{text}"
    );
}

/// Sets the `review` date of entry `id` as anna at the fixed clock, a person's change.
fn set_review(project: &Project, id: &str, review: &str) {
    let field = format!("review={review}");
    project
        .run("anna", &["set", id, "--field", field.as_str()])
        .success();
}

#[test]
fn entries_the_brief_prints_are_marked_when_their_review_date_has_passed() {
    let project = project_with_entries();
    for id in ["DEC-001", "ASM-001", "FND-001", "LES-001"] {
        set_review(&project, id, "2026-11-19");
    }

    let text = brief_now(&project, NOW);

    let lines: Vec<&str> = text.lines().collect();
    for line in [
        "DEC-001 · Transient speedline points (anna, 2026-11-20) [due for review]",
        "ASM-001 · Uniform inlet profile [due for review]",
        "FND-001 · Steady run stalls at low flow [due for review]",
        "LES-001 · Mixing-plane stall margin [due for review]",
    ] {
        assert!(lines.contains(&line), "{line} is missing: {text}");
    }
}

#[test]
fn a_review_date_of_today_or_later_gives_no_due_mark() {
    let project = project_with_entries();
    set_review(&project, "DEC-001", "2026-11-20");
    set_review(&project, "LES-001", "2026-12-01");

    let text = brief_now(&project, NOW);

    assert!(!text.contains("[due for review]"), "{text}");
    assert!(
        text.lines()
            .any(|line| line == "LES-001 · Mixing-plane stall margin"),
        "{text}"
    );
}

#[test]
fn a_lesson_changed_by_hand_and_past_its_review_date_has_the_due_mark_before_the_changed_mark() {
    let project = Project::new();
    project
        .run(
            "anna",
            &[
                "learn",
                "Steady runs overpredict the stall margin.",
                "--valid-for",
                "Transonic front stages.",
                "--evidence",
                "Speedline comparison, section 4.2.",
                "--confidence",
                "simulated",
                "--title",
                "Stall margin lesson",
            ],
        )
        .success();
    set_review(&project, "LES-001", "2026-11-19");
    let path = project.entry_file("LES-001");
    let text = fs::read_to_string(&path).expect("the lesson file");
    fs::write(&path, text.replace("overpredict", "underpredict")).expect("change it by hand");

    let text = brief_now(&project, NOW);

    assert!(
        text.lines().any(|line| line
            == "LES-001 · Stall margin lesson [due for review] [changed after approval]"),
        "{text}"
    );
}

/// The one line a worker session gets instead of the project brief, as brief.rs writes it.
const WORKER_LINE: &str = "dossier: worker session. The entries for your task are printed after todo claim; the project brief is left out.";

/// Runs `brief` with `extra` arguments as anna at the fixed clock, with DOSSIER_ROLE set to `role`
/// when it is given, and returns the standard output. The variable SSH_CONNECTION is removed.
fn brief_in_role(project: &Project, role: Option<&str>, extra: &[&str]) -> String {
    let mut command = project.command("anna", NOW);
    command.env_remove("SSH_CONNECTION");
    if let Some(role) = role {
        command.env("DOSSIER_ROLE", role);
    }
    let output = command
        .arg("brief")
        .args(extra)
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    String::from_utf8(output).expect("the standard output is UTF-8")
}

#[test]
fn a_worker_session_gets_one_line_in_place_of_the_brief() {
    let project = project_with_entries();

    assert_eq!(
        brief_in_role(&project, Some("worker"), &[]),
        format!("{WORKER_LINE}\n")
    );
    assert_eq!(
        brief_in_role(&project, Some(" Worker "), &[]),
        format!("{WORKER_LINE}\n")
    );
}

#[test]
fn a_planner_session_and_a_session_without_the_variable_get_the_brief() {
    let project = project_with_entries();

    let planner = brief_in_role(&project, Some("planner"), &[]);
    assert!(planner.contains("## Decisions in force"), "{planner}");
    let unmarked = brief_in_role(&project, None, &[]);
    assert!(unmarked.contains("## Decisions in force"), "{unmarked}");
}

#[test]
fn a_worker_session_with_full_gets_the_brief() {
    let project = project_with_entries();

    let text = brief_in_role(&project, Some("worker"), &["--full"]);

    assert!(text.contains("## Decisions in force"), "{text}");
    assert!(!text.contains(WORKER_LINE), "{text}");
}

#[test]
fn a_worker_session_with_on_gets_the_brief_of_that_day() {
    let project = project_with_entries();

    let text = brief_in_role(&project, Some("worker"), &["--on", "2026-11-20"]);

    assert!(text.contains("## Decisions in force"), "{text}");
    assert!(!text.contains(WORKER_LINE), "{text}");
}

#[test]
fn the_json_data_of_a_worker_session_names_the_role() {
    let project = project_with_entries();

    let text = brief_in_role(&project, Some("worker"), &["--json"]);
    let envelope: serde_json::Value = serde_json::from_str(text.trim()).expect("one JSON line");

    assert_eq!(envelope["data"]["role"], "worker", "{text}");
}
