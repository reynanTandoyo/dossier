//! Runs the built program for the options of `used` in the record, the refusals that write
//! nothing, `--dry-run` and `--json`.
//! Each test runs in its own temporary project folder with the clock fixed; the names and texts
//! are invented.

mod common;
#[path = "support/used.rs"]
mod support;

use common::Project;
use predicates::str::contains;
use support::{entry_of, journal_of, list_journal, usage_files, write_files};

#[test]
fn the_options_are_written_into_the_record_and_the_how_to_must_exist() {
    let project = Project::new();
    write_files(&project);
    project.stdout(
        "anna",
        &["found", "Steady runs overpredict near the stability limit"],
    );

    let out = project.stdout(
        "anna",
        &[
            "used",
            "ExampleSolver",
            "--version",
            "2406",
            "--task",
            "t-001",
            "--howto",
            "fnd-001",
            "--title",
            "Speedline point 7",
            "--deviations",
            "Coarser mesh on the rotor.",
            "--note",
            "Second try of the day.",
        ],
    );
    assert_eq!(out.trim_end(), "USE-001: run recorded");

    let entry = entry_of(&project, "USE-001");
    assert_eq!(entry.title(), "Speedline point 7");
    assert_eq!(entry.field("task").as_deref(), Some("T-001"));
    assert_eq!(entry.field("howto").as_deref(), Some("FND-001"));
    assert_eq!(
        entry.section("Deviations").as_deref(),
        Some("Coarser mesh on the rotor.")
    );
    assert_eq!(
        entry.section("Notes").as_deref(),
        Some("Second try of the day.")
    );
    assert_eq!(entry.section("Parameters"), None);
    assert_eq!(entry.section("Outputs"), None);

    project
        .run(
            "anna",
            &[
                "used",
                "ExampleSolver",
                "--version",
                "2406",
                "--task",
                "T-001",
                "--howto",
                "LES-099",
            ],
        )
        .failure()
        .code(1)
        .stderr(contains("no entry LES-099"));
    assert_eq!(usage_files(&project), 1);
}

#[test]
fn a_missing_model_or_a_bad_value_is_refused_and_nothing_is_written() {
    let project = Project::new();
    write_files(&project);

    project
        .run(
            "anna",
            &[
                "used",
                "ExampleSolver",
                "--version",
                "2406",
                "--task",
                "T-001",
                "--model",
                "sim/missing.sim",
            ],
        )
        .failure()
        .code(1)
        .stderr(contains("sim/missing.sim does not exist"));

    project
        .run(
            "anna",
            &[
                "used",
                "ExampleSolver",
                "--version",
                "2406",
                "--task",
                "T-001",
                "--param",
                "p",
            ],
        )
        .failure()
        .code(1)
        .stderr(contains("name=value"));

    project
        .run(
            "anna",
            &[
                "used",
                "ExampleSolver",
                "--version",
                "2406",
                "--task",
                "T-001",
                "--output",
                "../outside.csv",
            ],
        )
        .failure()
        .code(1)
        .stderr(contains("outside the project folder"));

    project
        .run(
            "anna",
            &[
                "used",
                "ExampleSolver",
                "--version",
                "2406",
                "--task",
                "bad task",
            ],
        )
        .failure()
        .code(1)
        .stderr(contains("a task is written like T-042"));

    // Nothing was given out or written: no record, no file list, no journal line.
    assert_eq!(usage_files(&project), 0);
    assert!(!project.root().join("DOSSIER/files/T-001.md").exists());
    assert!(journal_of(&project, "USE-001").is_empty());
    assert!(list_journal(&project).is_empty());
}

#[test]
fn a_run_needs_a_name_and_the_version_and_the_task() {
    let project = Project::new();
    write_files(&project);

    project
        .run(
            "",
            &[
                "used",
                "ExampleSolver",
                "--version",
                "2406",
                "--task",
                "T-001",
            ],
        )
        .failure()
        .code(2)
        .stderr(contains("--agent"));

    project
        .run("anna", &["used", "ExampleSolver", "--task", "T-001"])
        .failure()
        .code(2);
    assert_eq!(usage_files(&project), 0);
}

#[test]
fn json_gives_the_id_in_the_envelope() {
    let project = Project::new();
    write_files(&project);

    let out = project.stdout(
        "anna",
        &[
            "used",
            "ExampleSolver",
            "--version",
            "2406",
            "--task",
            "T-001",
            "--output",
            "out.csv",
            "--json",
        ],
    );
    let value: serde_json::Value = serde_json::from_str(out.trim_end()).expect("one JSON line");
    assert_eq!(value["schema"], "dossier.used.v1");
    assert_eq!(value["ok"], true);
    assert_eq!(value["data"]["id"], "USE-001");
    assert_eq!(value["warnings"], serde_json::json!([]));
}

#[test]
fn a_missing_output_is_refused_before_an_id_is_given_out() {
    let project = Project::new();
    write_files(&project);

    project
        .run(
            "anna",
            &[
                "used",
                "ExampleSolver",
                "--version",
                "2406",
                "--task",
                "T-001",
                "--output",
                "missing.csv",
            ],
        )
        .failure()
        .code(1)
        .stderr(contains("missing.csv does not exist"));
    assert_eq!(usage_files(&project), 0);
    assert!(!project.root().join("DOSSIER/files/T-001.md").exists());

    // The number was not used up: the next run is USE-001.
    let out = project.stdout(
        "anna",
        &[
            "used",
            "ExampleSolver",
            "--version",
            "2406",
            "--task",
            "T-001",
            "--output",
            "out.csv",
        ],
    );
    assert_eq!(out.trim_end(), "USE-001: run recorded");
}

#[test]
fn a_dry_run_writes_nothing() {
    let project = Project::new();
    write_files(&project);

    project
        .run(
            "anna",
            &[
                "--dry-run",
                "used",
                "ExampleSolver",
                "--version",
                "2406",
                "--task",
                "T-001",
                "--model",
                "sim/m.sim",
                "--output",
                "out.csv",
            ],
        )
        .success()
        .stdout(contains("USE-NEW: run recorded"));
    assert_eq!(usage_files(&project), 0);
    assert!(!project.root().join("DOSSIER/files/T-001.md").exists());
    assert!(journal_of(&project, "USE-NEW").is_empty());
}
