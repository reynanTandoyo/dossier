//! Runs the built program for the team's lessons and how-tos in `brief` whose tags match the
//! project's, and their marks (R-CTX-1, R-LIFE-6, R-LIFE-7, R-CTX-4).
//! Each test runs in its own temporary project folder with the clock fixed; the names and texts
//! are invented.

mod common;
#[path = "support/brief.rs"]
mod support;

use common::Project;
use std::fs;
use std::path::{Path, PathBuf};
use support::{NOW, Team, brief_now, in_team, learn_in_team, mark_seen, tag_project, with_team};

/// Writes an approved how-to of the team for `software` as its file (format.md §22): the `howto`
/// command is not built yet, so the test writes what the command would write.
fn write_how_to(team: &Team, id: &str, title: &str, software: &str) {
    let text = format!(
        "<!-- dossier-format: 1 -->\n\
         # {id} · {title}\n\
         \n\
         - kind: howto\n\
         - status: approved\n\
         - created: {NOW}\n\
         - author: anna\n\
         - approved: {NOW} by anna\n\
         - valid-from: {NOW}\n\
         - software: {software}\n\
         - history: {NOW} anna: created\n\
         - history: {NOW} anna: approved\n\
         \n\
         ## Purpose\n\
         \n\
         An invented purpose.\n\
         \n\
         ## Steps\n\
         \n\
         An invented step.\n"
    );
    let folder = team.dossier.join("howtos");
    fs::create_dir_all(&folder).expect("the howtos folder is created");
    let slug = title.to_lowercase().replace(' ', "-");
    fs::write(folder.join(format!("{id}-{slug}.md")), text).expect("the how-to is written");
}

/// The file of entry `id` in `folder` of a dossier: the first file whose name starts with the ID
/// and a dash. Panics when there is none.
fn entry_file_in(dossier: &Path, folder: &str, id: &str) -> PathBuf {
    let prefix = format!("{id}-");
    fs::read_dir(dossier.join(folder))
        .expect("the folder is read")
        .map(|entry| entry.expect("a folder entry").path())
        .find(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with(&prefix))
        })
        .unwrap_or_else(|| panic!("no {id} in {folder}"))
}

#[test]
fn a_team_lesson_and_how_to_with_matching_tags_are_listed_under_their_heading() {
    let project = Project::new();
    tag_project(&project);
    let team = with_team(&project);
    learn_in_team(
        &project,
        &team,
        "anna",
        NOW,
        "Steady runs overpredict the stall margin.",
        "Stall margin",
        "axial compressor",
    )
    .success();
    learn_in_team(
        &project,
        &team,
        "anna",
        NOW,
        "Pump curves drift with wear.",
        "Pump wear",
        "pump",
    )
    .success();
    learn_in_team(
        &project,
        &team,
        "anna - claude",
        NOW,
        "A draft of the team that nobody approved.",
        "Draft lesson",
        "axial compressor",
    )
    .success();
    write_how_to(&team, "HOW-001", "Restart the solver", "ExampleSolver");
    write_how_to(&team, "HOW-002", "Other solver", "OtherSolver");

    let text = brief_now(&project, NOW);

    let lines: Vec<&str> = text.lines().collect();
    assert!(lines.contains(&"## Team lessons and how-tos"), "{text}");
    assert!(lines.contains(&"team:LES-001 · Stall margin"), "{text}");
    assert!(
        lines.contains(&"team:HOW-001 · Restart the solver"),
        "{text}"
    );
    for left in ["LES-002", "LES-003", "HOW-002"] {
        assert!(!text.contains(left), "{left} must not be listed: {text}");
    }
}

#[test]
fn at_most_ten_team_lines_are_printed_and_the_rest_is_said() {
    let project = Project::new();
    tag_project(&project);
    let team = with_team(&project);
    for number in 1..=11 {
        learn_in_team(
            &project,
            &team,
            "anna",
            NOW,
            &format!("Lesson number {number} about the stall margin."),
            &format!("Lesson {number}"),
            "axial compressor",
        )
        .success();
    }

    let text = brief_now(&project, NOW);

    assert_eq!(
        text.lines()
            .filter(|line| line.starts_with("team:LES-"))
            .count(),
        10,
        "{text}"
    );
    assert!(
        text.lines()
            .any(|line| line == "1 team entry left out: dossier list --team"),
        "{text}"
    );
}

#[test]
fn a_team_lesson_changed_by_hand_after_its_approval_is_marked() {
    let project = Project::new();
    tag_project(&project);
    let team = with_team(&project);
    learn_in_team(
        &project,
        &team,
        "anna",
        NOW,
        "Steady runs overpredict the stall margin.",
        "Stall margin",
        "axial compressor",
    )
    .success();
    let path = entry_file_in(&team.dossier, "lessons", "LES-001");
    let text = fs::read_to_string(&path).expect("the lesson is read");
    fs::write(&path, format!("{text}\nA line added by hand.\n")).expect("the lesson is changed");

    let text = brief_now(&project, NOW);

    assert!(
        text.lines()
            .any(|line| line == "team:LES-001 · Stall margin [changed after approval]"),
        "{text}"
    );
}

#[test]
fn the_json_data_names_the_team_lines_and_the_news() {
    let project = Project::new();
    tag_project(&project);
    let team = with_team(&project);
    mark_seen(&project, "2026-11-21T09:00:00+01:00");
    learn_in_team(
        &project,
        &team,
        "anna",
        "2026-11-21T10:00:00+01:00",
        "Steady runs overpredict the stall margin.",
        "Stall margin",
        "axial compressor",
    )
    .success();
    let mut command = project.command("anna", "2026-11-21T11:00:00+01:00");
    command.env_remove("SSH_CONNECTION");
    let output = command
        .args(["--json", "brief"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();

    let value: serde_json::Value = serde_json::from_slice(&output).expect("the JSON parses");
    assert_eq!(
        value["data"]["team"],
        serde_json::json!(["LES-001"]),
        "{value}"
    );
    assert_eq!(
        value["data"]["news"],
        serde_json::json!({"count": 1, "since": "2026-11-21"}),
        "{value}"
    );
}

#[test]
fn on_a_day_the_team_lines_are_those_in_force_and_no_news_is_given() {
    let project = Project::new();
    tag_project(&project);
    let team = with_team(&project);
    mark_seen(&project, "2026-11-21T09:00:00+01:00");
    learn_in_team(
        &project,
        &team,
        "anna",
        NOW,
        "Steady runs overpredict the stall margin.",
        "Stall margin",
        "axial compressor",
    )
    .success();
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

    let mut command = project.command("anna", "2026-11-22T10:00:00+01:00");
    command.env_remove("SSH_CONNECTION");
    let text = String::from_utf8(
        command
            .args(["brief", "--on", "2026-11-20"])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone(),
    )
    .expect("the standard output is UTF-8");

    assert!(
        text.lines()
            .any(|line| line == "team:LES-001 · Stall margin"),
        "{text}"
    );
    assert!(!text.contains("dossier status --since last"), "{text}");
}

#[test]
fn a_team_that_cannot_be_reached_leaves_the_brief_without_a_team_part() {
    let project = Project::new();
    tag_project(&project);
    let stored = project
        .root()
        .join("NOWHERE")
        .join("DOSSIER")
        .display()
        .to_string()
        .replace('\\', "/");
    dossier::config::set_value(
        &project.root().join("DOSSIER"),
        "team",
        &format!("\"{stored}\""),
    )
    .expect("the team is named");

    let text = brief_now(&project, NOW);

    assert!(text.starts_with("Project P-001\n"), "{text}");
    assert!(!text.contains("## Team lessons and how-tos"), "{text}");
}

/// A draft how-to of the team for `software` (format.md §22), written as the `howto` command would
/// write it, for `approve` to approve.
fn write_draft_how_to(team: &Team, id: &str, title: &str, software: &str) {
    let text = format!(
        "<!-- dossier-format: 1 -->\n\
         # {id} · {title}\n\
         \n\
         - kind: howto\n\
         - status: draft\n\
         - created: {NOW}\n\
         - author: anna\n\
         - software: {software}\n\
         - history: {NOW} anna: created\n\
         \n\
         ## Purpose\n\
         \n\
         An invented purpose.\n\
         \n\
         ## Steps\n\
         \n\
         An invented step.\n"
    );
    let folder = team.dossier.join("howtos");
    fs::create_dir_all(&folder).expect("the howtos folder is created");
    let slug = title.to_lowercase().replace(' ', "-");
    fs::write(folder.join(format!("{id}-{slug}.md")), text).expect("the how-to is written");
}

/// Approves the draft `id` of the team dossier as anna, answering `a` to its question.
fn approve_in_team(project: &Project, team: &Team, id: &str) {
    project
        .command("anna", NOW)
        .arg("--dossier")
        .arg(&team.dossier)
        .env("DOSSIER_ANSWERS", "a")
        .args(["approve", id])
        .assert()
        .success();
}

#[test]
fn a_team_how_to_changed_by_hand_after_its_approval_is_marked() {
    let project = Project::new();
    tag_project(&project);
    let team = with_team(&project);
    write_draft_how_to(&team, "HOW-001", "Restart the solver", "ExampleSolver");
    approve_in_team(&project, &team, "HOW-001");
    let path = entry_file_in(&team.dossier, "howtos", "HOW-001");
    let text = fs::read_to_string(&path).expect("the how-to is read");
    fs::write(&path, format!("{text}\nA line added by hand.\n")).expect("the how-to is changed");

    let text = brief_now(&project, NOW);

    assert!(
        text.lines()
            .any(|line| line == "team:HOW-001 · Restart the solver [changed after approval]"),
        "{text}"
    );
}

#[test]
fn a_team_lesson_and_how_to_past_their_review_date_are_marked_due_for_review() {
    let project = Project::new();
    tag_project(&project);
    let team = with_team(&project);
    learn_in_team(
        &project,
        &team,
        "anna",
        NOW,
        "Steady runs overpredict the stall margin.",
        "Stall margin",
        "axial compressor",
    )
    .success();
    in_team(
        &project,
        &team,
        "anna",
        NOW,
        &["set", "LES-001", "--field", "review=2026-11-19"],
    )
    .success();
    write_how_to(&team, "HOW-001", "Restart the solver", "ExampleSolver");
    let path = entry_file_in(&team.dossier, "howtos", "HOW-001");
    let text = fs::read_to_string(&path).expect("the how-to is read");
    fs::write(
        &path,
        text.replace(
            "- software: ExampleSolver\n",
            "- software: ExampleSolver\n- review: 2026-11-19\n",
        ),
    )
    .expect("the review date is set");

    let text = brief_now(&project, NOW);

    let lines: Vec<&str> = text.lines().collect();
    assert!(
        lines.contains(&"team:LES-001 · Stall margin [due for review]"),
        "{text}"
    );
    assert!(
        lines.contains(&"team:HOW-001 · Restart the solver [due for review]"),
        "{text}"
    );
}
