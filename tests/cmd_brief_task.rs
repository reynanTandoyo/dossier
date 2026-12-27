//! Runs the built program for `brief --task` through a stand-in for todo: the task, its recorded
//! and its related entries, and the JSON items.
//! Each test runs in its own temporary project folder with the clock fixed; the names and texts
//! are invented.

mod common;
#[path = "support/brief.rs"]
mod support;

use common::Project;
use predicates::str::contains;
use support::{NOW, SSH, brief};

#[test]
fn brief_task_needs_todo_and_says_so() {
    let project = Project::new();

    project
        .command("anna", NOW)
        .env_remove("SSH_CONNECTION")
        .args(["brief", "--task", "T-132"])
        .assert()
        .failure()
        .code(5)
        .stderr(contains("brief --task needs todo"));
}

#[test]
fn brief_task_prints_the_task_from_todo_and_its_recorded_decision() {
    let project = Project::new();
    project
        .run(
            "anna",
            &[
                "decide",
                "Run the first speedline plan.",
                "--reason",
                "It was the first plan.",
                "--task",
                "T-132",
                "--title",
                "Speedline plan",
            ],
        )
        .success();
    let data = serde_json::json!({"id": "T-132", "title": "Speedline check", "status": "open"});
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
        &format!("#!/bin/sh\nprintf '%s\\n' '{envelope}'\n"),
    );

    let text = brief(&project, &["--task", "T-132"], None);
    assert_eq!(
        text.lines().next(),
        Some("Task T-132 · Speedline check"),
        "{text}"
    );
    assert!(
        text.contains("DEC-001 · decision · Speedline plan"),
        "{text}"
    );

    let text = brief(&project, &["--task", "T-132"], Some(SSH));
    let expected = format!(
        "Project P-001 on the server in {}",
        project.root().display()
    );
    assert_eq!(text.lines().next(), Some(expected.as_str()), "{text}");
    assert_eq!(
        text.lines().nth(1),
        Some("Task T-132 · Speedline check"),
        "{text}"
    );
}

#[test]
fn brief_task_json_names_each_chosen_entry_with_its_reason() {
    let project = Project::new();
    // FND-001 is linked to the task; LES-001 shares the word "speedline" with its title.
    project
        .run(
            "anna",
            &[
                "found",
                "The steady run stalled at the lowest mass flow.",
                "--task",
                "T-001",
                "--title",
                "Steady run stalls at low flow",
            ],
        )
        .success();
    project
        .run(
            "anna",
            &[
                "learn",
                "Speedline runs overpredict the stall margin.",
                "--valid-for",
                "Transonic front stages.",
                "--evidence",
                "An invented speedline study.",
                "--confidence",
                "simulated",
                "--title",
                "Speedline stall margin",
            ],
        )
        .success();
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
        &format!("#!/bin/sh\nprintf '%s\\n' '{envelope}'\n"),
    );

    let text = brief(&project, &["--task", "T-001", "--json"], None);
    let reply: serde_json::Value = serde_json::from_str(text.trim()).expect("one JSON line");
    assert_eq!(
        reply["data"]["items"],
        serde_json::json!([
            {"id": "FND-001", "reason": "linked"},
            {"id": "LES-001", "reason": "word match"}
        ]),
        "{text}"
    );

    // The text output is as before: the entries are printed by their lines, with no reasons.
    let plain = brief(&project, &["--task", "T-001"], None);
    assert!(
        plain.contains("FND-001 · finding · Steady run stalls at low flow"),
        "{plain}"
    );
    assert!(
        plain.contains("LES-001 · lesson · Speedline stall margin"),
        "{plain}"
    );
    assert!(!plain.contains("reason"), "{plain}");
}

/// A project with a finding linked to T-001, a dead end and a lesson that share the word
/// "speedline" with the task's title, and the todo stand-in that gives T-001 (invented).
fn project_with_a_linked_dead_end_and_a_related_lesson() -> Project {
    let project = Project::new();
    project
        .run(
            "anna",
            &[
                "found",
                "The steady run stalled at the lowest mass flow.",
                "--task",
                "T-001",
                "--title",
                "Steady run stalls at low flow",
            ],
        )
        .success();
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
                "learn",
                "Speedline runs overpredict the stall margin.",
                "--valid-for",
                "Transonic front stages.",
                "--evidence",
                "An invented speedline study.",
                "--confidence",
                "simulated",
                "--title",
                "Speedline stall margin",
            ],
        )
        .success();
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
        &format!("#!/bin/sh\nprintf '%s\\n' '{envelope}'\n"),
    );
    project
}

#[test]
fn brief_task_json_items_are_the_entries_printed_in_their_order_with_their_reasons() {
    let project = project_with_a_linked_dead_end_and_a_related_lesson();

    let text = brief(&project, &["--task", "T-001"], None);
    let text_lines: Vec<&str> = text.lines().collect();
    let json_text = brief(&project, &["--task", "T-001", "--json"], None);
    let reply: serde_json::Value = serde_json::from_str(json_text.trim()).expect("one JSON line");

    // The data's lines are the printed lines.
    assert_eq!(
        reply["data"]["lines"],
        serde_json::json!(text_lines),
        "{text}"
    );
    // Each item is printed, and the items come in the order of their lines.
    let summaries = [
        "FND-001 · finding · Steady run stalls at low flow",
        "FND-002 · finding · Speedline time step (similar text)",
        "LES-001 · lesson · Speedline stall margin",
    ];
    let places: Vec<usize> = summaries
        .iter()
        .map(|summary| {
            text_lines
                .iter()
                .position(|line| line == summary)
                .expect("the summary line is printed")
        })
        .collect();
    assert!(places.windows(2).all(|pair| pair[0] < pair[1]), "{text}");
    assert_eq!(
        reply["data"]["items"],
        serde_json::json!([
            {"id": "FND-001", "reason": "linked"},
            {"id": "FND-002", "reason": "word match"},
            {"id": "LES-001", "reason": "word match"}
        ]),
        "{json_text}"
    );
}

#[test]
fn brief_task_related_is_chosen_by_stems_and_a_common_word_relates_nothing() {
    let project = Project::new();
    project
        .run(
            "anna",
            &["found", "The valve was opened.", "--title", "Rig and valve"],
        )
        .success();
    project
        .run(
            "anna",
            &[
                "found",
                "The bearings were measured.",
                "--title",
                "Bearings checked after the run",
            ],
        )
        .success();
    let data = serde_json::json!({
        "id": "T-150",
        "title": "Pump seal and bearing check",
        "status": "open"
    });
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
        &format!("#!/bin/sh\nprintf '%s\\n' '{envelope}'\n"),
    );

    let text = brief(&project, &["--task", "T-150"], None);
    assert!(
        text.contains("FND-002 · finding · Bearings checked after the run"),
        "{text}"
    );
    assert!(!text.contains("Rig and valve"), "{text}");

    let json_text = brief(&project, &["--task", "T-150", "--json"], None);
    let reply: serde_json::Value = serde_json::from_str(json_text.trim()).expect("one JSON line");
    assert_eq!(
        reply["data"]["items"],
        serde_json::json!([{"id": "FND-002", "reason": "word match"}]),
        "{json_text}"
    );
}

#[test]
fn a_dead_end_that_shares_only_a_word_common_in_the_dossier_is_not_listed() {
    let project = Project::new();
    // The word "path" is in the decision's title, in the ten findings and in the dead end, so
    // it is common in this dossier. The decision alone holds "topic", "check" and "update".
    project
        .run(
            "anna",
            &[
                "decide",
                "Output files go under the path of the run.",
                "--reason",
                "Each run keeps its own folder.",
                "--title",
                "Update path for the topic check",
            ],
        )
        .success();
    for number in 1..=10 {
        project
            .run(
                "anna",
                &[
                    "found",
                    "The path of the output file was measured.",
                    "--title",
                    &format!("Rig run {number}"),
                ],
            )
            .success();
    }
    project
        .run(
            "anna",
            &[
                "found",
                "The path to the shared folder broke the parallel runs.",
                "--dead-end",
                "--title",
                "Shared build folder breaks parallel test runs",
            ],
        )
        .success();
    let data = serde_json::json!({
        "id": "T-160",
        "title": "Topic check on the update path of learn",
        "status": "open"
    });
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
        &format!("#!/bin/sh\nprintf '%s\\n' '{envelope}'\n"),
    );

    let text = brief(&project, &["--task", "T-160"], None);
    assert!(!text.contains("## Dead ends"), "{text}");
    assert!(
        !text.contains("Shared build folder breaks parallel test runs"),
        "{text}"
    );
}

#[test]
fn a_budget_that_cuts_a_related_lesson_takes_it_out_of_the_items_too() {
    let project = project_with_a_linked_dead_end_and_a_related_lesson();

    // Ten lines in all: with a budget of 8 the lesson's summary line is cut.
    let text = brief(&project, &["--task", "T-001", "--budget", "8"], None);
    assert!(!text.contains("LES-001"), "{text}");
    assert!(
        text.lines()
            .last()
            .is_some_and(|line| line.ends_with("more left out")),
        "{text}"
    );

    let json_text = brief(
        &project,
        &["--task", "T-001", "--budget", "8", "--json"],
        None,
    );
    let reply: serde_json::Value = serde_json::from_str(json_text.trim()).expect("one JSON line");
    assert_eq!(
        reply["data"]["items"],
        serde_json::json!([
            {"id": "FND-001", "reason": "linked"},
            {"id": "FND-002", "reason": "word match"}
        ]),
        "{json_text}"
    );
}
