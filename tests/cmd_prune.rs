//! Runs the built program for `prune`: a person at a terminal, or an LLM with `--said-by <person>`
//! (D57), removes the copies of values.md, glossary.md and map.md that a dossier kept before D71.
//! The folders of VALUES and MAP go, each with one `pruned` journal line; the snapshot of an entry
//! stays. An LLM without `--said-by` and a person without a terminal are refused, and nothing is
//! removed. Each test runs in its own temporary project folder, with the clock fixed by
//! `common::Project` (2026-11-20T10:00:00+01:00).

mod common;

use common::Project;
use predicates::str::contains;
use std::path::PathBuf;

/// The fixed clock of `common::Project`.
const NOW: &str = "2026-11-20T10:00:00+01:00";

/// The copies folder of `id` in the state folder of `project`.
fn copies_of(project: &Project, id: &str) -> PathBuf {
    project
        .root()
        .join("DOSSIER")
        .join(".state")
        .join("history")
        .join(id)
}

/// The copies that a dossier from before D71 keeps: two snapshots of VALUES (600 bytes each), one
/// of MAP (300 bytes), and a snapshot of the entry DEC-001 that must stay. All text is invented.
fn old_copies(project: &Project) {
    project.write("DOSSIER/.state/history/VALUES/000001.md", &"v".repeat(600));
    project.write("DOSSIER/.state/history/VALUES/000002.md", &"v".repeat(600));
    project.write("DOSSIER/.state/history/MAP/000001.md", &"m".repeat(300));
    project.write(
        "DOSSIER/.state/history/DEC-001/000001.md",
        "An invented snapshot of the decision DEC-001.\n",
    );
}

#[test]
fn an_llm_without_said_by_is_refused_and_nothing_is_removed() {
    let project = Project::new();
    old_copies(&project);

    project
        .command("anna-claude", NOW)
        .args(["prune"])
        .assert()
        .failure()
        .code(1)
        .stderr(contains("--said-by anna"));

    assert!(copies_of(&project, "VALUES").is_dir());
    assert!(copies_of(&project, "MAP").is_dir());
    assert!(
        project
            .entry_journal()
            .iter()
            .all(|record| record.event != "pruned")
    );
}

#[test]
fn a_person_without_a_terminal_is_refused_and_nothing_is_removed() {
    let project = Project::new();
    old_copies(&project);

    project
        .command("ben", NOW)
        .args(["prune", "--json"])
        .assert()
        .code(1)
        .stdout(contains("\"code\":\"NEEDS_TERMINAL\""));

    assert!(copies_of(&project, "VALUES").is_dir());
    assert!(copies_of(&project, "MAP").is_dir());
}

#[test]
fn with_said_by_the_copies_of_values_and_map_are_removed_and_the_entry_snapshot_stays() {
    let project = Project::new();
    old_copies(&project);

    project
        .command("anna-claude", NOW)
        .args(["prune", "--said-by", "anna"])
        .assert()
        .success()
        .stdout(
            "VALUES: removed 2 snapshots (1.2 KB)\n\
             MAP: removed 1 snapshots (0.3 KB)\n\
             freed 1.5 KB\n",
        );

    assert!(!copies_of(&project, "VALUES").exists());
    assert!(!copies_of(&project, "MAP").exists());
    assert!(copies_of(&project, "DEC-001").join("000001.md").is_file());
    assert_eq!(
        project.read("DOSSIER/.state/history/DEC-001/000001.md"),
        "An invented snapshot of the decision DEC-001.\n"
    );

    let pruned: Vec<_> = project
        .entry_journal()
        .into_iter()
        .filter(|record| record.event == "pruned")
        .collect();
    assert_eq!(pruned.len(), 2);
    assert_eq!(pruned[0].id, "VALUES");
    assert_eq!(pruned[0].detail, "2 snapshots, 1200 bytes");
    assert_eq!(pruned[0].time, NOW);
    assert_eq!(pruned[0].command, "prune");
    assert_eq!(pruned[0].name, "anna-claude");
    assert_eq!(pruned[0].person, "anna");
    assert!(pruned[0].llm);
    assert_eq!(pruned[1].id, "MAP");
    assert_eq!(pruned[1].detail, "1 snapshots, 300 bytes");
}

#[test]
fn a_dry_run_removes_nothing_and_says_would() {
    let project = Project::new();
    old_copies(&project);

    project
        .command("anna-claude", NOW)
        .args(["prune", "--said-by", "anna", "--dry-run"])
        .assert()
        .success()
        .stdout(
            "VALUES: would remove 2 snapshots (1.2 KB)\n\
             MAP: would remove 1 snapshots (0.3 KB)\n\
             would free 1.5 KB\n",
        );

    assert!(copies_of(&project, "VALUES").is_dir());
    assert!(copies_of(&project, "MAP").is_dir());
    assert!(
        project
            .entry_journal()
            .iter()
            .all(|record| record.event != "pruned")
    );

    project
        .command("anna-claude", NOW)
        .args(["prune", "--said-by", "anna", "--dry-run", "--json"])
        .assert()
        .success()
        .stdout(contains("\"dry_run\":true"))
        .stdout(contains("\"bytes\":1500"));
}

#[test]
fn a_second_run_finds_nothing_to_prune() {
    let project = Project::new();
    old_copies(&project);
    project
        .command("anna-claude", NOW)
        .args(["prune", "--said-by", "anna"])
        .assert()
        .success();

    project
        .command("anna-claude", NOW)
        .args(["prune", "--said-by", "anna"])
        .assert()
        .success()
        .stdout("nothing to prune\n");
}

#[test]
fn a_folder_of_more_than_a_megabyte_is_shown_in_megabytes() {
    let project = Project::new();
    project.write(
        "DOSSIER/.state/history/VALUES/000001.md",
        &"v".repeat(1_572_864),
    );

    project
        .command("anna-claude", NOW)
        .args(["prune", "--said-by", "anna"])
        .assert()
        .success()
        .stdout("VALUES: removed 1 snapshots (1.5 MB)\nfreed 1.5 MB\n");
    assert!(!copies_of(&project, "VALUES").exists());
}
