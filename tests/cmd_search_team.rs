//! Runs the built program for the team's entries in the results of `search`, marked `team:`
//! before their ID and sorted in with the project's own.
//! Each test runs in its own temporary project folder with the clock fixed; the names and texts
//! are invented.

mod common;
#[path = "support/search.rs"]
mod support;

use common::Project;
use support::{LATER, NOW, learn_in_team, linked_team, result_ids, stored_path};

#[test]
fn a_team_lesson_is_found_from_the_project_with_the_team_mark() {
    let project = Project::new();
    let team = linked_team(&project);
    learn_in_team(
        &team,
        &project,
        NOW,
        "Steady runs overpredict the stall margin",
    );

    let heading = "team:LES-001  Steady runs overpredict the stall margin  — \
        # LES-001 · Steady runs overpredict the stall margin";
    assert_eq!(
        project.stdout("", &["search", "stall"]),
        format!("{heading}\n1 match\n")
    );
}

#[test]
fn json_gives_the_place_of_each_result() {
    let project = Project::new();
    let team = linked_team(&project);
    learn_in_team(
        &team,
        &project,
        NOW,
        "Steady runs overpredict the stall margin",
    );
    project
        .run("anna", &["found", "Stall seen at the lowest mass flow"])
        .success();

    let stdout = project.stdout("", &["--json", "search", "stall"]);
    let value: serde_json::Value = serde_json::from_str(&stdout).expect("one JSON line");
    let expected = serde_json::json!([
        {
            "id": "FND-001",
            "title": "Stall seen at the lowest mass flow",
            "status": "approved",
            "line": "# FND-001 · Stall seen at the lowest mass flow",
            "match": "all",
            "place": "project",
            "linked": [],
            "revisit_if": null,
        },
        {
            "id": "LES-001",
            "title": "Steady runs overpredict the stall margin",
            "status": "approved",
            "line": "# LES-001 · Steady runs overpredict the stall margin",
            "match": "all",
            "place": "team",
            "linked": [],
            "revisit_if": null,
        },
    ]);
    assert_eq!(value["data"], expected);
}

#[test]
fn team_results_are_sorted_in_with_the_project_ones() {
    let project = Project::new();
    let team = linked_team(&project);
    // The project's LES-001 and the team's LES-001 are made at the same time: the project's
    // comes first. The team's LES-002 is the newest, so it comes first of all.
    project
        .run(
            "anna",
            &[
                "learn",
                "Steady runs overpredict the stall margin",
                "--valid-for",
                "Transonic front stages",
                "--evidence",
                "Report section 4.2",
                "--confidence",
                "measured",
            ],
        )
        .success();
    learn_in_team(
        &team,
        &project,
        NOW,
        "Stall margin of steady runs was measured on the rig",
    );
    learn_in_team(&team, &project, LATER, "Stall onset moves with the tip gap");

    let stdout = project.stdout("", &["search", "stall"]);
    assert_eq!(
        result_ids(&stdout),
        ["team:LES-002", "LES-001", "team:LES-001"],
        "{stdout}"
    );
    assert!(stdout.ends_with("3 matches\n"), "{stdout}");
}

#[test]
fn search_with_team_runs_in_the_team_and_marks_its_entries() {
    let project = Project::new();
    let team = linked_team(&project);
    learn_in_team(
        &team,
        &project,
        NOW,
        "Steady runs overpredict the stall margin",
    );
    project
        .run("anna", &["found", "Stall seen at the lowest mass flow"])
        .success();

    // --team searches the team dossier alone, so the project's finding is not listed.
    let stdout = project.stdout("", &["--team", "search", "stall"]);
    assert_eq!(result_ids(&stdout), ["team:LES-001"], "{stdout}");
    assert!(stdout.ends_with("1 match\n"), "{stdout}");
}

#[test]
fn an_unreachable_team_leaves_the_project_search_working() {
    let project = Project::new();
    project
        .run("anna", &["found", "Stall seen at the lowest mass flow"])
        .success();
    // A team folder that does not exist: the project names it, but nothing is there.
    let missing = project.root().join("Nowhere").join("DOSSIER");
    dossier::config::set_value(
        &project.root().join("DOSSIER"),
        "team",
        &format!("\"{}\"", stored_path(&missing)),
    )
    .expect("the project names a team that is not there");

    let expected = "FND-001  Stall seen at the lowest mass flow  — \
        # FND-001 · Stall seen at the lowest mass flow\n\
        1 match\n";
    assert_eq!(project.stdout("", &["search", "stall"]), expected);
}

#[test]
fn a_team_entry_due_for_review_is_marked_after_its_team_prefix() {
    let project = Project::new();
    let team = linked_team(&project);
    learn_in_team(
        &team,
        &project,
        NOW,
        "Steady runs overpredict the stall margin",
    );
    project
        .command("anna", NOW)
        .current_dir(team.path())
        .args(["set", "LES-001", "--field", "review=2026-11-19"])
        .assert()
        .success();

    project
        .run_at("", NOW, &["search", "stall"])
        .success()
        .stdout(
            "team:LES-001  [due for review] Steady runs overpredict the stall margin  — \
        # LES-001 · Steady runs overpredict the stall margin\n\
        1 match\n",
        );
}
