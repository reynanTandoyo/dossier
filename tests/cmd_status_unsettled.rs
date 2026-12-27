//! Runs the built program for the entries on the screen of `status`: key values, the last
//! exchange (R-EXCH-5), proposals, open assumptions, what rests on a wrong one, and entries that
//! left the list.
//! Each test runs in its own temporary project folder with the clock fixed; the names and texts
//! are invented.

mod common;
#[path = "support/status.rs"]
mod support;

use common::Project;
use serde_json::json;
use support::{NOW, project_resting_on_a_wrong_assumption, status_data};

#[test]
fn key_values_show_the_key_one_first_with_its_source_and_date_and_at_most_fifteen() {
    let project = Project::new();
    for number in 1..=15 {
        let name = format!("test.v{number:02}");
        project.stdout("anna", &["value", "set", name.as_str(), "1 m"]);
    }
    project.stdout(
        "anna",
        &[
            "value",
            "set",
            "design.massflow",
            "12.4 kg/s",
            "--key",
            "--source",
            "spec rev3",
        ],
    );
    let mut expected = String::from(
        "Project P-001\n\
         ## Key values\n\
         design.massflow  12.4 kg/s  (spec rev3, 2026-11-20)\n",
    );
    for number in 1..=14 {
        expected.push_str(&format!("test.v{number:02}  1 m  (2026-11-20)\n"));
    }
    expected.push_str(
        "tasks: todo is not installed\n\
         ## Decisions in force\n\
         none\n\
         ## Newest findings\n\
         none\n\
         ## Unsettled\n\
         nothing waiting\n",
    );
    assert_eq!(project.stdout("anna", &["status"]), expected);

    let data = status_data(&project, &[]);
    assert_eq!(data["values"].as_array().map(Vec::len), Some(15));
    assert_eq!(data["values"][0]["name"], "design.massflow");
    assert_eq!(data["values"][0]["key"], true);
    assert_eq!(data["values"][0]["unit"], "kg/s");
    assert_eq!(data["values"][1]["name"], "test.v01");
}

#[test]
fn a_proposal_waits_in_unsettled_and_is_listed_as_data() {
    let project = Project::new();
    project.stdout(
        "ben",
        &[
            "propose",
            "Use the steady runs",
            "--reason",
            "They converged.",
        ],
    );
    assert_eq!(
        project.stdout("anna", &["status"]),
        "Project P-001\n\
         tasks: todo is not installed\n\
         ## Decisions in force\n\
         none\n\
         ## Newest findings\n\
         none\n\
         ## Unsettled\n\
         1 proposal waiting\n"
    );
    assert_eq!(status_data(&project, &[])["proposals"], json!(["DEC-001"]));
}

#[test]
fn what_rests_on_a_wrong_assumption_is_counted_in_unsettled_and_listed_as_data() {
    let project = project_resting_on_a_wrong_assumption();
    let stdout = project.stdout("anna", &["status"]);
    assert!(
        stdout.ends_with("## Unsettled\n2 entries and files rest on a wrong assumption\n"),
        "{stdout}"
    );
    assert_eq!(
        status_data(&project, &[])["rests_on"],
        json!([
            {"kind": "entry", "id": "DEC-001", "rests_on": ["ASM-001"]},
            {"kind": "file", "task": "T-042", "path": "data/model.sim", "rests_on": ["ASM-001"]}
        ])
    );
}

#[test]
fn a_detached_file_that_rests_on_a_wrong_assumption_is_not_counted() {
    let project = project_resting_on_a_wrong_assumption();
    project.stdout("anna", &["detach", "T-042", "data/model.sim"]);
    let stdout = project.stdout("anna", &["status"]);
    assert!(
        stdout.ends_with("## Unsettled\n1 entry or file rests on a wrong assumption\n"),
        "{stdout}"
    );
    assert_eq!(
        status_data(&project, &[])["rests_on"],
        json!([{"kind": "entry", "id": "DEC-001", "rests_on": ["ASM-001"]}])
    );
}

#[test]
fn the_last_received_and_the_last_delivered_record_show_in_their_own_part() {
    let project = Project::new();
    project.write("spec.pdf", "spec\n");
    project.write("spec-rev2.pdf", "spec rev 2\n");
    project.stdout("anna", &["received", "spec.pdf", "--from", "the customer"]);
    project
        .run_at(
            "anna",
            "2026-11-22T09:00:00+01:00",
            &["received", "spec-rev2.pdf", "--from", "the customer"],
        )
        .success();
    project.stdout("anna", &["delivered", "spec.pdf", "--to", "the customer"]);

    assert_eq!(
        project.stdout("anna", &["status"]),
        "Project P-001\n\
         tasks: todo is not installed\n\
         ## Decisions in force\n\
         none\n\
         ## Newest findings\n\
         none\n\
         ## Unsettled\n\
         nothing waiting\n\
         ## Exchange\n\
         received 2026-11-22 RCV-002 from the customer\n\
         delivered 2026-11-20 DLV-001 to the customer\n"
    );
    let data = status_data(&project, &[]);
    assert_eq!(
        data["exchange"]["received"],
        json!({"id": "RCV-002", "date": "2026-11-22", "who": "the customer"})
    );
    assert_eq!(
        data["exchange"]["delivered"],
        json!({"id": "DLV-001", "date": "2026-11-20", "who": "the customer"})
    );
}

#[test]
fn open_assumptions_and_what_rests_on_a_wrong_assumption_are_listed_under_the_decisions() {
    let project = project_resting_on_a_wrong_assumption();
    project.stdout(
        "anna",
        &[
            "assume",
            "The wall function is valid",
            "--reason",
            "It was used in the last project.",
            "--affects",
            "T-042",
        ],
    );
    assert_eq!(
        project.stdout("anna", &["status"]),
        "Project P-001\n\
         tasks: todo is not installed\n\
         ## Decisions in force\n\
         DEC-001 · Use transient runs for the last three speedline points (anna, 2026-11-20)\n\
         ## Open assumptions\n\
         ASM-002 · The wall function is valid\n\
         ## Rests on a wrong assumption\n\
         DEC-001 · Use transient runs for the last three speedline points [rests on ASM-001]\n\
         T-042 data/model.sim [rests on ASM-001]\n\
         ## Newest findings\n\
         none\n\
         ## Unsettled\n\
         1 open assumption\n\
         1 open assumption names nothing that would settle it\n\
         2 entries and files rest on a wrong assumption\n"
    );
    let data = status_data(&project, &[]);
    assert_eq!(data["open_assumptions"], json!(["ASM-002"]));
    assert_eq!(data["rests"], json!(["DEC-001", "T-042 data/model.sim"]));
    assert_eq!(data["map"], json!([]));
}

#[test]
fn the_open_assumptions_are_cut_before_the_decisions_when_the_screen_is_too_long() {
    let project = Project::new();
    for number in 1..=3 {
        let title = format!("Decision number {number}");
        project
            .run("anna", &["decide", title.as_str(), "--reason", "A reason."])
            .success();
    }
    for number in 1..=3 {
        let title = format!("Assumption number {number}");
        project
            .run("anna", &["assume", title.as_str(), "--reason", "A reason."])
            .success();
    }
    let settings = project
        .read("DOSSIER/dossier.toml")
        .replace("status_lines = 60", "status_lines = 13");
    project.write("DOSSIER/dossier.toml", &settings);
    assert_eq!(
        project.stdout("anna", &["status"]),
        "Project P-001\n\
         tasks: todo is not installed\n\
         ## Decisions in force\n\
         DEC-003 · Decision number 3 (anna, 2026-11-20)\n\
         DEC-002 · Decision number 2 (anna, 2026-11-20)\n\
         DEC-001 · Decision number 1 (anna, 2026-11-20)\n\
         ## Open assumptions\n\
         3 more: dossier list --kind assumption\n\
         ## Newest findings\n\
         none\n\
         ## Unsettled\n\
         3 open assumptions\n\
         3 open assumptions name nothing that would settle them\n"
    );
}

/// Writes `deciders = ["anna"]` into dossier.toml after the `code` line, so that anna may decline.
fn only_anna_decides(project: &Project) {
    let text = project.read("DOSSIER/dossier.toml");
    let mut edited = String::new();
    for line in text.split_inclusive('\n') {
        edited.push_str(line);
        if line.starts_with("code = ") {
            edited.push_str("deciders = [\"anna\"]\n");
        }
    }
    assert!(edited.contains("deciders = [\"anna\"]\n"), "{edited}");
    project.write("DOSSIER/dossier.toml", &edited);
}

#[test]
fn a_proposal_that_rests_on_a_refuted_assumption_is_listed_with_its_mark_and_counted() {
    let project = Project::new();
    project.stdout(
        "ben",
        &[
            "propose",
            "Use the steady runs",
            "--reason",
            "They converged.",
        ],
    );
    project.stdout(
        "anna",
        &[
            "assume",
            "The inlet profile is uniform",
            "--reason",
            "No measured profile was delivered.",
            "--affects",
            "DEC-001",
        ],
    );
    project
        .command("anna", NOW)
        .env("DOSSIER_ANSWERS", "")
        .args([
            "refute",
            "ASM-001",
            "--by",
            "anna, from the rig measurements",
        ])
        .assert()
        .success();
    assert_eq!(
        project.stdout("anna", &["status"]),
        "Project P-001\n\
         tasks: todo is not installed\n\
         ## Decisions in force\n\
         none\n\
         ## Rests on a wrong assumption\n\
         DEC-001 · Use the steady runs [proposed] [rests on ASM-001]\n\
         ## Newest findings\n\
         none\n\
         ## Unsettled\n\
         1 proposal waiting\n\
         1 entry or file rests on a wrong assumption\n"
    );
    let data = status_data(&project, &[]);
    assert_eq!(data["proposals"], json!(["DEC-001"]));
    assert_eq!(data["rests"], json!(["DEC-001"]));
}

#[test]
fn an_entry_that_is_rejected_declined_or_retired_leaves_the_list_and_the_count() {
    let project = Project::new();
    only_anna_decides(&project);
    project.stdout(
        "anna",
        &[
            "decide",
            "Use the transient runs",
            "--reason",
            "Steady runs converged where rotating stall already shows.",
        ],
    );
    project.stdout(
        "ben",
        &[
            "propose",
            "Use the steady runs",
            "--reason",
            "They converged.",
        ],
    );
    project.stdout(
        "ben",
        &["found", "The mass flow still oscillates", "--later"],
    );
    project.stdout(
        "anna",
        &[
            "assume",
            "The inlet profile is uniform",
            "--reason",
            "No measured profile was delivered.",
            "--affects",
            "DEC-001, DEC-002, FND-001",
        ],
    );
    project
        .command("anna", NOW)
        .env("DOSSIER_ANSWERS", "")
        .args([
            "refute",
            "ASM-001",
            "--by",
            "anna, from the rig measurements",
        ])
        .assert()
        .success();
    assert_eq!(
        project.stdout("anna", &["status"]),
        "Project P-001\n\
         tasks: todo is not installed\n\
         ## Decisions in force\n\
         DEC-001 · Use the transient runs (anna, 2026-11-20)\n\
         ## Rests on a wrong assumption\n\
         DEC-001 · Use the transient runs [rests on ASM-001]\n\
         FND-001 · The mass flow still oscillates [draft] [rests on ASM-001]\n\
         DEC-002 · Use the steady runs [proposed] [rests on ASM-001]\n\
         ## Newest findings\n\
         none\n\
         ## Unsettled\n\
         1 draft waiting\n\
         1 proposal waiting\n\
         3 entries and files rest on a wrong assumption\n"
    );

    project
        .run("anna", &["reject", "FND-001", "--reason", "Not needed."])
        .success();
    project
        .run(
            "anna",
            &["retire", "DEC-001", "--reason", "The plan changed."],
        )
        .success();
    project
        .command("anna", NOW)
        .env("DOSSIER_ANSWERS", "")
        .args([
            "decline",
            "DEC-002",
            "--reason",
            "The inlet profile was measured later.",
        ])
        .assert()
        .success();
    assert_eq!(
        project.stdout("anna", &["status"]),
        "Project P-001\n\
         tasks: todo is not installed\n\
         ## Decisions in force\n\
         none\n\
         ## Newest findings\n\
         none\n\
         ## Unsettled\n\
         nothing waiting\n"
    );
    let data = status_data(&project, &[]);
    assert_eq!(data["rests"], json!([]));
    assert_eq!(data["rests_on"], json!([]));
}
