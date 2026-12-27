//! Runs the built program for `status --on <date>`, the screen as it was on a day, and the lines
//! of the map.
//! Each test runs in its own temporary project folder with the clock fixed; the names and texts
//! are invented.

mod common;
#[path = "support/status.rs"]
mod support;

use common::Project;
use predicates::str::contains;
use serde_json::{Value, json};
use support::{out_at, project_resting_on_a_wrong_assumption, status_data};

/// The time of the change of design.massflow in `dated_project`.
const CHANGE: &str = "2026-12-01T09:00:00+01:00";

/// A time after every change of `dated_project`: the project as it is now.
const LATER: &str = "2026-12-02T09:00:00+01:00";

/// A project with the history that `--on` reads, all of it invented:
/// - design.massflow is 12.1 kg/s from 2026-11-20 (source spec rev2), and 12.4 kg/s from
///   2026-12-01 (source spec rev3);
/// - DEC-001 (task T-042) is approved on 2026-11-20;
/// - FND-001 (task T-042) is found on 2026-11-22;
/// - the customer sends spec.pdf on 2026-11-21: RCV-001.
fn dated_project() -> Project {
    let project = Project::new();
    project.write("spec.pdf", "spec\n");
    project.stdout(
        "anna",
        &[
            "value",
            "set",
            "design.massflow",
            "12.1 kg/s",
            "--key",
            "--source",
            "spec rev2",
        ],
    );
    project.stdout(
        "anna",
        &[
            "decide",
            "Use transient runs for the last three speedline points",
            "--reason",
            "Steady runs converged where rotating stall already shows.",
            "--task",
            "T-042",
        ],
    );
    project
        .run_at(
            "anna",
            "2026-11-21T09:00:00+01:00",
            &["received", "spec.pdf", "--from", "the customer"],
        )
        .success();
    project
        .run_at(
            "ben",
            "2026-11-22T09:00:00+01:00",
            &[
                "found",
                "Halving the time step did not remove the oscillation",
                "--task",
                "T-042",
            ],
        )
        .success();
    project
        .run_at(
            "anna",
            CHANGE,
            &[
                "value",
                "set",
                "design.massflow",
                "12.4 kg/s",
                "--key",
                "--source",
                "spec rev3",
            ],
        )
        .success();
    project
}

#[test]
fn on_shows_the_decisions_findings_values_and_exchange_as_they_were_on_that_day() {
    let project = dated_project();
    assert_eq!(
        project.stdout("anna", &["status", "--on", "2026-11-21"]),
        "Project P-001\n\
         as of 2026-11-21 for decisions, findings, values and exchange; the rest is now\n\
         ## Key values\n\
         design.massflow  12.1 kg/s  (2026-11-20)\n\
         tasks: todo is not installed\n\
         ## Decisions in force\n\
         DEC-001 · Use transient runs for the last three speedline points (anna, 2026-11-20)\n\
         ## Newest findings\n\
         none\n\
         ## Unsettled\n\
         nothing waiting\n\
         ## Exchange\n\
         received 2026-11-21 RCV-001 from the customer\n\
         nothing delivered\n"
    );
    assert_eq!(
        project.stdout("anna", &["status", "--on", "2026-11-23"]),
        "Project P-001\n\
         as of 2026-11-23 for decisions, findings, values and exchange; the rest is now\n\
         ## Key values\n\
         design.massflow  12.1 kg/s  (2026-11-20)\n\
         tasks: todo is not installed\n\
         ## Decisions in force\n\
         DEC-001 · Use transient runs for the last three speedline points (anna, 2026-11-20)\n\
         ## Newest findings\n\
         FND-001 · Halving the time step did not remove the oscillation (ben, 2026-11-22)\n\
         ## Unsettled\n\
         nothing waiting\n\
         ## Exchange\n\
         received 2026-11-21 RCV-001 from the customer\n\
         nothing delivered\n"
    );
}

#[test]
fn on_a_day_before_the_first_record_shows_nothing_in_force() {
    let project = dated_project();
    assert_eq!(
        project.stdout("anna", &["status", "--on", "2026-11-19"]),
        "Project P-001\n\
         as of 2026-11-19 for decisions, findings, values and exchange; the rest is now\n\
         tasks: todo is not installed\n\
         ## Decisions in force\n\
         none\n\
         ## Newest findings\n\
         none\n\
         ## Unsettled\n\
         nothing waiting\n"
    );
}

#[test]
fn without_on_the_screen_is_the_project_as_it_is_now() {
    let project = dated_project();
    assert_eq!(
        out_at(&project, "anna", LATER, &["status"]),
        "Project P-001\n\
         ## Key values\n\
         design.massflow  12.4 kg/s  (spec rev3, 2026-12-01)\n\
         tasks: todo is not installed\n\
         ## Decisions in force\n\
         DEC-001 · Use transient runs for the last three speedline points (anna, 2026-11-20)\n\
         ## Newest findings\n\
         FND-001 · Halving the time step did not remove the oscillation (ben, 2026-11-22)\n\
         ## Unsettled\n\
         nothing waiting\n\
         ## Exchange\n\
         received 2026-11-21 RCV-001 from the customer\n\
         nothing delivered\n"
    );
}

#[test]
fn the_json_of_on_gives_the_day_and_the_parts_as_they_were() {
    let project = dated_project();
    let data = status_data(&project, &["--on", "2026-11-21"]);
    assert_eq!(data["on"], "2026-11-21");
    assert_eq!(data["values"][0]["name"], "design.massflow");
    assert_eq!(data["values"][0]["value"], "12.1");
    assert_eq!(data["values"][0]["unit"], "kg/s");
    assert_eq!(data["values"][0]["source"], Value::Null);
    assert_eq!(data["values"][0]["valid_from"], "2026-11-20T10:00:00+01:00");
    assert_eq!(data["decisions"], json!(["DEC-001"]));
    assert_eq!(data["findings"], json!([]));
    assert_eq!(
        data["exchange"]["received"],
        json!({"id": "RCV-001", "date": "2026-11-21", "who": "the customer"})
    );
    assert_eq!(data["exchange"]["delivered"], Value::Null);
    assert_eq!(status_data(&project, &[])["on"], Value::Null);
}

#[test]
fn proposals_and_marks_show_on_a_past_day_too_as_they_are_now() {
    let project = project_resting_on_a_wrong_assumption();
    project.stdout(
        "ben",
        &[
            "propose",
            "Use the steady runs",
            "--reason",
            "They converged.",
        ],
    );
    let stdout = project.stdout("anna", &["status", "--on", "2026-11-20"]);
    assert!(
        stdout.ends_with(
            "## Unsettled\n1 proposal waiting\n2 entries and files rest on a wrong assumption\n"
        ),
        "{stdout}"
    );
}

#[test]
fn on_takes_a_date_and_does_not_go_with_since() {
    let project = dated_project();
    project
        .run("anna", &["status", "--on", "2026-13-01"])
        .failure()
        .code(1)
        .stderr(contains("--on takes a date such as 2026-11-21"));
    project
        .run("anna", &["status", "--on", "2026-11-21", "--since", "last"])
        .failure()
        .code(2);
}

#[test]
fn the_map_is_listed_after_the_project_lines_and_not_with_a_day_or_since() {
    let project = Project::new();
    project.write("src/solver/mod.rs", "solver\n");
    project
        .run("anna", &["map", "set", "src/solver", "time integration"])
        .success();
    assert_eq!(
        project.stdout("anna", &["status"]),
        "Project P-001\n\
         ## Map\n\
         src/solver  time integration\n\
         tasks: todo is not installed\n\
         ## Decisions in force\n\
         none\n\
         ## Newest findings\n\
         none\n\
         ## Unsettled\n\
         nothing waiting\n"
    );
    assert!(
        !project
            .stdout("anna", &["status", "--on", "2026-11-20"])
            .contains("## Map")
    );
    assert!(
        !project
            .stdout("anna", &["status", "--since", "2026-11-01"])
            .contains("## Map")
    );
}

#[test]
fn the_map_names_at_most_ten_lines_and_says_how_many_folders_are_left_out() {
    let project = Project::new();
    for number in 1..=11 {
        let folder = format!("folder-{number:02}");
        project.write(&format!("{folder}/notes.txt"), "notes\n");
        let purpose = format!("part {number:02}");
        project
            .run("anna", &["map", "set", folder.as_str(), purpose.as_str()])
            .success();
    }
    let stdout = project.stdout("anna", &["status"]);
    assert!(
        stdout.starts_with("Project P-001\n## Map\nfolder-01  part 01\n"),
        "{stdout}"
    );
    assert!(
        stdout.contains("folder-09  part 09\n2 more: dossier map\ntasks: todo is not installed\n"),
        "{stdout}"
    );
    assert!(!stdout.contains("folder-10"), "{stdout}");
    let data = status_data(&project, &[]);
    assert_eq!(data["map"].as_array().map(Vec::len), Some(10));
    assert_eq!(data["map"][9], "2 more: dossier map");
}
