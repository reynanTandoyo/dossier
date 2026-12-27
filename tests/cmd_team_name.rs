//! Runs the built program for `team name add|remove`: the plain names of people who are not users
//! (D34).
//! Each test runs in its own temporary project folder with the clock fixed; the names and texts
//! are invented.

mod common;
#[path = "support/team.rs"]
mod support;

use common::Project;
use predicates::str::contains;
use serde_json::Value;
use std::path::Path;
use support::{NOW, git_out, git_runs, journal, linked_team, owned, settings_of, team_journal};

/// The plain names of a DOSSIER folder's settings.
fn names_of(dossier: &Path) -> Vec<String> {
    dossier::config::load(dossier)
        .expect("the settings load")
        .names
}

/// The text of a decision with `id` in the project, parsed.
fn decision_of(project: &Project, id: &str) -> dossier::entry::Entry {
    let text = std::fs::read_to_string(project.entry_file(id)).expect("the decision reads");
    dossier::entry::Entry::parse(&text).expect("the decision parses")
}

#[test]
fn name_add_keeps_a_plain_name_with_spaces_and_journals_it_with_who_and_when() {
    let project = Project::new();
    let team = linked_team(&project);
    let before = team_journal(&team).len();

    project
        .run("anna", &["team", "name", "add", "Dr. Weber"])
        .success()
        .stdout("added name Dr. Weber\n")
        .stderr("");
    assert_eq!(names_of(&team.dossier), owned(&["Dr. Weber"]));
    assert!(
        settings_of(&team.dossier).contains("names = [\"Dr. Weber\"]"),
        "dossier.toml lists the name: {}",
        settings_of(&team.dossier)
    );

    let records = team_journal(&team);
    assert_eq!(records.len(), before + 1);
    let record = records.last().expect("the change is in the team's journal");
    assert_eq!(record.id, "SETTINGS");
    assert_eq!(record.event, "changed");
    assert_eq!(record.command, "team");
    assert_eq!(record.detail, "name Dr. Weber added");
    assert_eq!(record.name, "anna");
    assert_eq!(record.person, "anna");
    assert!(!record.llm);
    assert_eq!(record.time, NOW);
}

#[test]
fn name_add_as_json_gives_the_name_and_the_names() {
    let project = Project::new();
    let _team = linked_team(&project);
    let out = project.stdout("anna", &["--json", "team", "name", "add", "Dr. Weber"]);
    let line: Value = serde_json::from_str(out.trim_end()).expect("one JSON line");
    assert_eq!(line["schema"], "dossier.team.v1");
    assert_eq!(line["ok"], true);
    assert_eq!(line["data"]["name"], "Dr. Weber");
    assert_eq!(line["data"]["names"], serde_json::json!(["Dr. Weber"]));
    assert_eq!(line["warnings"], serde_json::json!([]));
}

#[test]
fn a_plain_name_is_the_author_of_a_decision_and_cannot_write() {
    let project = Project::new();
    let team = linked_team(&project);
    project
        .run("anna", &["team", "name", "add", "Dr. Weber"])
        .success();

    // The project knows the team's plain names, so anna-claude may name Dr. Weber as the author.
    project
        .run(
            "anna-claude",
            &[
                "decide",
                "Use the transient runs for the last three points",
                "--reason",
                "The customer asked for transient results",
                "--said-by",
                "Dr. Weber",
            ],
        )
        .success();
    let decision = decision_of(&project, "DEC-001");
    assert_eq!(decision.field("author").as_deref(), Some("Dr. Weber"));
    assert_eq!(decision.field("via").as_deref(), Some("anna-claude"));
    assert_eq!(decision.status(), Some(dossier::entry::Status::Approved));

    // Named as the writer, the plain name is refused, and nothing is written.
    let journal_before = project.entry_journal().len();
    let out = project
        .command("Dr. Weber", NOW)
        .args([
            "--json",
            "found",
            "An invented observation for the team test.",
        ])
        .assert()
        .failure()
        .code(1)
        .get_output()
        .stdout
        .clone();
    let line: Value = serde_json::from_slice(&out).expect("one JSON line");
    assert_eq!(line["error"]["code"], "UNKNOWN_NAME");
    assert_eq!(project.entry_journal().len(), journal_before);
    assert_eq!(names_of(&team.dossier), owned(&["Dr. Weber"]));
}

#[test]
fn name_add_without_a_team_changes_the_project_settings() {
    let project = Project::new();
    project
        .run("anna", &["team", "name", "add", "Dr. Weber"])
        .success()
        .stdout("added name Dr. Weber\n");
    let dossier = project.root().join("DOSSIER");
    assert_eq!(names_of(&dossier), owned(&["Dr. Weber"]));

    let records = journal(&project);
    let record = records
        .last()
        .expect("the change is in the project's journal");
    assert_eq!(record.id, "SETTINGS");
    assert_eq!(record.command, "team");
    assert_eq!(record.detail, "name Dr. Weber added");
    assert_eq!(record.name, "anna");
}

#[test]
fn a_project_plain_name_is_not_copied_into_the_team_dossier() {
    let project = Project::new();
    project
        .run("anna", &["team", "name", "add", "Carl Local"])
        .success();
    let team = linked_team(&project);

    // The project's plain name is known in the project, but the team's list is the team's own.
    project
        .run("anna", &["team", "name", "add", "Dr. Weber"])
        .success();
    assert_eq!(names_of(&team.dossier), owned(&["Dr. Weber"]));
    assert_eq!(
        names_of(&project.root().join("DOSSIER")),
        owned(&["Carl Local"])
    );

    // The team does not list Carl Local, so the team cannot remove it either.
    project
        .command("anna", NOW)
        .env("DOSSIER_ANSWERS", "yes")
        .args(["team", "name", "remove", "Carl Local"])
        .assert()
        .failure()
        .code(1)
        .stderr(contains("Carl Local is not a plain name"));
    assert_eq!(
        names_of(&project.root().join("DOSSIER")),
        owned(&["Carl Local"])
    );
}

#[test]
fn name_add_refuses_a_name_already_listed_or_a_bad_name_and_changes_nothing() {
    let project = Project::new();
    let team = linked_team(&project);
    project
        .run("anna", &["team", "name", "add", "Dr. Weber"])
        .success();
    let before = team_journal(&team).len();
    let settings_before = settings_of(&team.dossier);

    for (args, code) in [
        (vec!["team", "name", "add", "dr. weber"], "EXISTS"),
        (vec!["team", "name", "add", "   "], "BAD_VALUE"),
        (vec!["team", "name", "add", "Dr.\tWeber"], "BAD_VALUE"),
    ] {
        let out = project
            .command("anna", NOW)
            .arg("--json")
            .args(&args)
            .assert()
            .failure()
            .code(1)
            .get_output()
            .stdout
            .clone();
        let line: Value = serde_json::from_slice(&out).expect("one JSON line");
        assert_eq!(line["ok"], false);
        assert_eq!(line["error"]["code"], code, "for {args:?}");
    }
    assert_eq!(settings_of(&team.dossier), settings_before);
    assert_eq!(team_journal(&team).len(), before);
}

#[test]
fn name_remove_needs_a_person_at_a_terminal() {
    let project = Project::new();
    let team = linked_team(&project);
    project
        .run("anna", &["team", "name", "add", "Dr. Weber"])
        .success();
    let before = team_journal(&team).len();

    // Run by a test, the command has no terminal: a person is refused.
    project
        .command("anna", NOW)
        .args(["team", "name", "remove", "Dr. Weber"])
        .assert()
        .failure()
        .code(1)
        .stderr(contains("must be run by a person at a terminal"));
    // An LLM without --said-by is refused even at a terminal (DOSSIER_ANSWERS stands in for one).
    project
        .command("anna-claude", NOW)
        .env("DOSSIER_ANSWERS", "yes")
        .args(["team", "name", "remove", "Dr. Weber"])
        .assert()
        .failure()
        .code(1)
        .stderr(contains("--said-by anna"));

    assert_eq!(names_of(&team.dossier), owned(&["Dr. Weber"]));
    assert_eq!(team_journal(&team).len(), before);
}

#[test]
fn name_remove_by_a_person_at_a_terminal_removes_the_name_and_journals_it() {
    let project = Project::new();
    let team = linked_team(&project);
    project
        .run("anna", &["team", "name", "add", "Dr. Weber"])
        .success();
    let before = team_journal(&team).len();

    project
        .command("anna", NOW)
        .env("DOSSIER_ANSWERS", "yes")
        .args(["team", "name", "remove", "dr. weber"])
        .assert()
        .success()
        .stdout("removed name Dr. Weber\n")
        .stderr("");
    assert_eq!(names_of(&team.dossier), owned(&[]));

    let records = team_journal(&team);
    assert_eq!(records.len(), before + 1);
    let record = records
        .last()
        .expect("the removal is in the team's journal");
    assert_eq!(record.id, "SETTINGS");
    assert_eq!(record.event, "changed");
    assert_eq!(record.command, "team");
    assert_eq!(record.detail, "name Dr. Weber removed");
    assert_eq!(record.name, "anna");
    assert_eq!(record.time, NOW);

    // The removed name is no longer known, so it cannot be the author of a decision.
    project
        .run(
            "anna-claude",
            &[
                "decide",
                "Use the transient runs for the last three points",
                "--reason",
                "The customer asked for transient results",
                "--said-by",
                "Dr. Weber",
            ],
        )
        .failure()
        .code(1)
        .stderr(contains("(\"Dr. Weber\" is not one)"));

    // A name that is not listed is not found, and nothing changes.
    project
        .command("anna", NOW)
        .env("DOSSIER_ANSWERS", "yes")
        .args(["team", "name", "remove", "nobody"])
        .assert()
        .failure()
        .code(1)
        .stderr(contains("nobody is not a plain name"));
    assert_eq!(names_of(&team.dossier), owned(&[]));
    assert_eq!(team_journal(&team).len(), before + 1);
}

#[test]
fn name_remove_by_an_llm_with_said_by_its_person_removes_the_name_and_journals_both() {
    let project = Project::new();
    let team = linked_team(&project);
    project
        .run("anna", &["team", "name", "add", "Dr. Weber"])
        .success();
    let before = team_journal(&team).len();

    project
        .command("anna-claude", NOW)
        .args(["team", "name", "remove", "Dr. Weber", "--said-by", "anna"])
        .assert()
        .success()
        .stdout("removed name Dr. Weber\n")
        .stderr("");
    assert_eq!(names_of(&team.dossier), owned(&[]));

    let records = team_journal(&team);
    assert_eq!(records.len(), before + 1);
    let record = records
        .last()
        .expect("the removal is in the team's journal");
    assert_eq!(record.detail, "name Dr. Weber removed");
    assert_eq!(record.person, "anna");
    assert_eq!(record.name, "anna-claude");
    assert!(record.llm);
}

#[test]
fn a_project_person_who_is_not_a_team_member_cannot_add_a_name() {
    let project = Project::new();
    let team = linked_team(&project);
    let out = project
        .command("ben", NOW)
        .args(["--json", "team", "name", "add", "Carl"])
        .assert()
        .failure()
        .get_output()
        .stdout
        .clone();
    let line: Value = serde_json::from_slice(&out).expect("one JSON line");
    assert_eq!(line["error"]["code"], "UNKNOWN_NAME");
    assert_eq!(names_of(&team.dossier), owned(&[]));
}

#[test]
fn name_add_with_dry_run_writes_nothing() {
    let project = Project::new();
    let team = linked_team(&project);
    let before = team_journal(&team).len();
    let settings_before = settings_of(&team.dossier);

    project
        .command("anna", NOW)
        .args(["--dry-run", "team", "name", "add", "Dr. Weber"])
        .assert()
        .success()
        .stdout(contains("added name Dr. Weber"))
        .stderr(contains("dry run: would write"));
    assert_eq!(settings_of(&team.dossier), settings_before);
    assert_eq!(team_journal(&team).len(), before);
}

#[test]
fn a_name_change_in_a_team_repository_is_committed_with_its_subject() {
    if !git_runs() {
        return;
    }
    let project = Project::new();
    let team = linked_team(&project);
    let folder = team.dir.path();
    git_out(folder, &["init", "-q"]);
    git_out(folder, &["config", "user.name", "Test Person"]);
    git_out(
        folder,
        &["config", "user.email", "test.person@example.invalid"],
    );
    git_out(folder, &["config", "commit.gpgsign", "false"]);

    project
        .command("anna", NOW)
        .args(["team", "name", "add", "Dr. Weber"])
        .assert()
        .success()
        .stderr("");
    assert_eq!(
        git_out(folder, &["log", "-1", "--format=%s"]),
        "team: name Dr. Weber added"
    );
    assert_eq!(git_out(folder, &["status", "--porcelain"]), "");
}
