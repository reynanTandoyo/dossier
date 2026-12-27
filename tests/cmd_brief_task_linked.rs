//! Runs the built program for `brief --task`: the entries linked to a related decision, the
//! handover and takeover notes, and the dead ends that fit the task.
//! Each test runs in its own temporary project folder with the clock fixed; the names and texts
//! are invented.

mod common;
#[path = "support/brief.rs"]
mod support;

use common::Project;
use support::{NOW, brief};

/// A todo stand-in that gives the task T-001 the title "Speedline check" (invented).
fn task_speedline_check(project: &Project) {
    let data = serde_json::json!({"id": "T-001", "title": "Speedline check", "status": "open"});
    let envelope = serde_json::json!({
        "schema": "todo.show.v1",
        "ok": true,
        "data": data,
        "warnings": []
    })
    .to_string();
    project.write_stand_in(
        "todo",
        &format!("@echo off\r\necho {envelope}\r\n"),
        &format!("#!/bin/sh\nprintf '%s\n' '{envelope}'\n"),
    );
}

/// The index of the line `wanted` in the lines of `text`.
fn line_index(text: &str, wanted: &str) -> usize {
    text.lines()
        .position(|line| line == wanted)
        .unwrap_or_else(|| panic!("no line {wanted:?} in:\n{text}"))
}

#[test]
fn a_related_decision_is_followed_by_the_finding_it_links_to() {
    let project = Project::new();
    project
        .run(
            "anna",
            &[
                "found",
                "The steady run stalled at the lowest mass flow.",
                "--title",
                "Steady run stalls at low flow",
            ],
        )
        .success();
    project
        .run(
            "anna",
            &[
                "decide",
                "Use the speedline runs for the stall margin.",
                "--reason",
                "An invented reason.",
                "--title",
                "Speedline stall margin",
            ],
        )
        .success();
    project
        .run("anna", &["link", "DEC-001", "FND-001"])
        .success();
    task_speedline_check(&project);

    let text = brief(&project, &["--task", "T-001"], None);

    let lines: Vec<&str> = text.lines().collect();
    let decision = line_index(&text, "DEC-001 · decision · Speedline stall margin");
    assert_eq!(
        lines.get(decision + 1).copied(),
        Some("  linked: FND-001 · Steady run stalls at low flow"),
        "{text}"
    );
    // The task does not name the finding, so it is not listed under a heading of its own.
    assert!(!text.contains("FND-001 · finding"), "{text}");
}

#[test]
fn a_linked_entry_that_the_brief_already_lists_is_not_repeated() {
    let project = Project::new();
    project
        .run(
            "anna",
            &[
                "found",
                "Halving the time step kept the oscillation.",
                "--dead-end",
                "--title",
                "Speedline time step",
            ],
        )
        .success();
    project
        .run(
            "anna",
            &[
                "decide",
                "Use the speedline runs for the stall margin.",
                "--reason",
                "An invented reason.",
                "--title",
                "Speedline stall margin",
            ],
        )
        .success();
    project
        .run("anna", &["link", "DEC-001", "FND-001"])
        .success();
    task_speedline_check(&project);

    let text = brief(&project, &["--task", "T-001"], None);

    assert!(
        text.contains("FND-001 · finding · Speedline time step"),
        "{text}"
    );
    assert!(
        text.contains("DEC-001 · decision · Speedline stall margin"),
        "{text}"
    );
    assert!(!text.contains("linked: FND-001"), "{text}");
}

#[test]
fn a_linked_entry_that_is_superseded_is_not_shown_under_the_decision() {
    let project = Project::new();
    project
        .run(
            "anna",
            &[
                "decide",
                "Run the early plan.",
                "--reason",
                "It was the first plan.",
                "--title",
                "Early plan",
            ],
        )
        .success();
    project
        .run(
            "anna",
            &[
                "decide",
                "Run the speedline plan.",
                "--reason",
                "It follows the early plan.",
                "--title",
                "Speedline plan",
            ],
        )
        .success();
    project
        .run("anna", &["link", "DEC-002", "DEC-001"])
        .success();
    project
        .run(
            "anna",
            &[
                "decide",
                "Replace the early plan.",
                "--reason",
                "The early plan failed.",
                "--title",
                "Replacement plan",
            ],
        )
        .success();
    project
        .run("anna", &["supersede", "DEC-001", "--by", "DEC-003"])
        .success();
    task_speedline_check(&project);

    let text = brief(&project, &["--task", "T-001"], None);

    line_index(&text, "DEC-002 · decision · Speedline plan");
    assert!(!text.contains("linked: DEC-001"), "{text}");
    assert!(!text.contains("Early plan"), "{text}");
}

/// Writes the stand-in for todo of `project`, which shows the task T-132 with the notes `notes`.
fn stand_in_with_notes(project: &Project, notes: serde_json::Value) {
    let envelope = serde_json::json!({
        "schema": "todo.show.v1",
        "ok": true,
        "data": {"id": "T-132", "title": "Speedline check", "status": "open", "notes": notes},
        "warnings": []
    })
    .to_string();
    project.write_stand_in(
        "todo",
        &format!("@echo off\r\necho {envelope}\r\n"),
        &format!("#!/bin/sh\nprintf '%s\\n' '{envelope}'\n"),
    );
}

#[test]
fn brief_task_prints_the_last_handover_and_takeover_directly_after_its_first_line() {
    let project = Project::new();
    stand_in_with_notes(
        &project,
        serde_json::json!([
            {"date": "2026-11-19", "agent": "planner", "text": "added"},
            {"date": "2026-11-20", "agent": "anna", "text": "handover — Done: mesh; next: run 3"},
            {"date": "2026-11-21", "agent": "ben", "text": "takeover — ben took over from anna"}
        ]),
    );

    let text = brief(&project, &["--task", "T-132"], None);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(
        lines.first(),
        Some(&"Task T-132 · Speedline check"),
        "{text}"
    );
    assert_eq!(
        lines.get(1),
        Some(&"Last handover: Done: mesh; next: run 3 (anna, 2026-11-20)"),
        "{text}"
    );
    assert_eq!(
        lines.get(2),
        Some(&"Last takeover: ben took over from anna (ben, 2026-11-21)"),
        "{text}"
    );

    stand_in_with_notes(
        &project,
        serde_json::json!([
            {"date": "2026-11-19", "agent": "planner", "text": "added"},
            {"date": "2026-11-21", "agent": "ben", "text": "takeover — ben took over from anna"}
        ]),
    );
    let text = brief(&project, &["--task", "T-132"], None);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(
        lines.get(1),
        Some(&"Last takeover: ben took over from anna (ben, 2026-11-21)"),
        "{text}"
    );
    assert!(
        !text.lines().any(|line| line.starts_with("Last handover:")),
        "{text}"
    );

    stand_in_with_notes(
        &project,
        serde_json::json!([
            {"date": "2026-11-21", "text": "takeover — ben took over from anna"}
        ]),
    );
    let text = brief(&project, &["--task", "T-132"], None);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(
        lines.get(1),
        Some(&"Last takeover: ben took over from anna (2026-11-21)"),
        "{text}"
    );

    stand_in_with_notes(
        &project,
        serde_json::json!([{"date": "2026-11-19", "agent": "planner", "text": "added"}]),
    );
    let text = brief(&project, &["--task", "T-132"], None);
    assert!(
        !text
            .lines()
            .any(|line| line.starts_with("Last handover:") || line.starts_with("Last takeover:")),
        "{text}"
    );
}

#[test]
fn full_is_refused_with_task() {
    let project = Project::new();

    project
        .command("anna", NOW)
        .args(["brief", "--full", "--task", "T-001"])
        .assert()
        .failure()
        .code(2);
}

#[test]
fn a_dead_end_is_listed_only_when_it_fits_the_task_and_says_why() {
    let project = Project::new();
    for (text, option, value) in [
        (
            "The written page changes were not faster.",
            "--tags",
            "pages",
        ),
        ("A smaller time step stalled the rig.", "--task", "T-150"),
        (
            "A cache of the board lost entries.",
            "--code",
            "src/board.rs",
        ),
    ] {
        project.stdout("anna", &["found", text, "--dead-end", option, value]);
    }
    let envelope = serde_json::json!({
        "schema": "todo.show.v1",
        "ok": true,
        "data": {
            "id": "T-160",
            "title": "Airports with frequent weather changes come first",
            "status": "open",
            "files": "src",
            "milestones": [{"id": "T-150", "title": "Arrivals", "goal": "Shown"}]
        },
        "warnings": []
    })
    .to_string();
    project.write_stand_in(
        "todo",
        &format!("@echo off\r\necho {envelope}\r\n"),
        &format!("#!/bin/sh\nprintf '%s\\n' '{envelope}'\n"),
    );

    let text = brief(&project, &["--task", "T-160"], None);
    assert!(!text.contains("FND-001"), "{text}");
    assert!(
        text.lines()
            .any(|line| line.starts_with("FND-002 · ") && line.ends_with(" (same task: T-150)")),
        "{text}"
    );
    assert!(
        text.lines()
            .any(|line| line.starts_with("FND-003 · ")
                && line.ends_with(" (same code: src/board.rs)")),
        "{text}"
    );
}
