//! Runs the built program for `search --similar <ID>`: the entries that share a tag or a title
//! word, why, and in which order.
//! Each test runs in its own temporary project folder with the clock fixed; the names and texts
//! are invented.

mod common;
#[path = "support/search.rs"]
mod support;

use common::Project;
use predicates::str::contains;
use support::{LATER, NOW, linked_team, result_ids};

/// Runs `learn` as anna in the project, with an invented statement, the fixed evidence and the
/// `extra` options (tags). The title is the statement.
fn learn(project: &Project, statement: &str, extra: &[&str]) {
    let mut args = vec![
        "learn",
        statement,
        "--valid-for",
        "Invented test rig",
        "--evidence",
        "Invented log",
        "--confidence",
        "measured",
    ];
    args.extend_from_slice(extra);
    project.run("anna", &args).success();
}

/// Runs `learn` as anna in the team's folder, as `learn` in `learn_in_team` does, with the `extra`
/// options added.
fn learn_in_team_with(
    team: &tempfile::TempDir,
    project: &Project,
    statement: &str,
    extra: &[&str],
) {
    let mut args = vec![
        "learn",
        statement,
        "--valid-for",
        "Invented test rig",
        "--evidence",
        "Invented log",
        "--confidence",
        "measured",
    ];
    args.extend_from_slice(extra);
    project
        .command("anna", NOW)
        .current_dir(team.path())
        .args(&args)
        .assert()
        .success();
}

#[test]
fn similar_lists_the_entries_that_share_a_tag_or_a_title_word_and_not_the_entry_itself() {
    let project = Project::new();
    // LES-001 is the entry; LES-002 shares its machine and the title word `runs`; LES-003 shares
    // nothing with it.
    learn(
        &project,
        "Steady runs overpredict stall margin",
        &["--machine", "axial compressor", "--analysis", "steady RANS"],
    );
    learn(
        &project,
        "Transient runs at high speed",
        &["--machine", "axial compressor"],
    );
    learn(
        &project,
        "Fan blade flutter is damped at low speed",
        &[
            "--machine",
            "radial turbine",
            "--analysis",
            "modal analysis",
        ],
    );

    // LES-002 shares the machine, a tag, so the reason is `tag match` (not the title word).
    let stdout = project.stdout("", &["search", "--similar", "LES-001"]);
    assert_eq!(
        stdout,
        "LES-002  Transient runs at high speed  — tag match\n1 match\n"
    );

    let json = project.stdout("", &["--json", "search", "--similar", "LES-001"]);
    let value: serde_json::Value = serde_json::from_str(&json).expect("one JSON line");
    assert_eq!(value["schema"], "dossier.search.v1");
    assert_eq!(value["ok"], true);
    let expected = serde_json::json!([
        {
            "id": "LES-002",
            "title": "Transient runs at high speed",
            "status": "approved",
            "line": "Transient runs at high speed",
            "place": "project",
            "reason": "tag match",
            "linked": [],
            "revisit_if": null,
        },
    ]);
    assert_eq!(value["data"], expected);
}

#[test]
fn similar_says_why_each_entry_is_similar_and_a_word_search_gives_no_reason() {
    let project = Project::new();
    learn(
        &project,
        "Steady runs overpredict stall margin",
        &["--machine", "axial compressor"],
    );
    // A tag match: the machine. The title word `runs` also matches, but a tag match is the reason.
    learn(
        &project,
        "Transient runs at high speed",
        &["--machine", "axial compressor"],
    );
    // A word match only: it shares the title words `stall` and `margin` and no tag.
    project
        .run("anna", &["found", "Stall margin reading"])
        .success();

    let stdout = project.stdout("", &["search", "--similar", "LES-001"]);
    assert_eq!(
        stdout,
        "FND-001  Stall margin reading  — word match\n\
        LES-002  Transient runs at high speed  — tag match\n\
        2 matches\n"
    );

    let json = project.stdout("", &["--json", "search", "--similar", "LES-001"]);
    let value: serde_json::Value = serde_json::from_str(&json).expect("one JSON line");
    assert_eq!(value["data"][0]["id"], "FND-001");
    assert_eq!(value["data"][0]["reason"], "word match");
    assert_eq!(value["data"][1]["id"], "LES-002");
    assert_eq!(value["data"][1]["reason"], "tag match");

    // A word search keeps its matched line and gives no reason, in text or in JSON.
    let plain = project.stdout("", &["search", "stall"]);
    assert!(!plain.contains("word match"), "{plain}");
    let json = project.stdout("", &["--json", "search", "stall"]);
    let value: serde_json::Value = serde_json::from_str(&json).expect("one JSON line");
    let hits = value["data"].as_array().expect("an array of results");
    assert!(!hits.is_empty(), "{json}");
    assert!(hits.iter().all(|hit| hit.get("reason").is_none()), "{json}");
}

#[test]
fn similar_orders_by_the_points_shared_and_not_by_age() {
    let project = Project::new();
    learn(
        &project,
        "Steady runs overpredict stall margin",
        &["--machine", "axial compressor", "--analysis", "steady RANS"],
    );
    // Oldest: a title word and a tag.
    learn(
        &project,
        "Transient runs at high speed",
        &["--machine", "axial compressor"],
    );
    // Newer: a title word only (the title and the observation both hold it).
    project
        .run_at("anna", LATER, &["found", "Stall seen in rig"])
        .success();
    // Newest: a tag and the word `steady` in that tag only; the tag word counts too (R-FIND-2),
    // so it ranks above the entry that holds a word in its title and text.
    project
        .run_at(
            "anna",
            "2026-11-21T11:00:00+01:00",
            &["found", "Mixing plane check", "--analysis", "steady RANS"],
        )
        .success();

    let stdout = project.stdout("", &["search", "--similar", "LES-001"]);
    assert_eq!(
        result_ids(&stdout),
        ["LES-002", "FND-002", "FND-001"],
        "{stdout}"
    );
    assert!(stdout.ends_with("3 matches\n"), "{stdout}");
}

#[test]
fn similar_lists_at_most_ten_entries() {
    let project = Project::new();
    learn(&project, "Steady runs overpredict stall margin", &[]);
    for _ in 0..12 {
        project
            .run("anna", &["found", "Stall margin reading"])
            .success();
    }

    let stdout = project.stdout("", &["search", "--similar", "LES-001"]);
    assert_eq!(result_ids(&stdout).len(), 10, "{stdout}");
    assert!(stdout.ends_with("10 matches\n"), "{stdout}");
}

#[test]
fn similar_applies_the_filter_so_a_draft_is_listed_only_with_drafts() {
    let project = Project::new();
    learn(&project, "Steady runs overpredict stall margin", &[]);
    project
        .run("anna", &["found", "Stall margin read by hand", "--later"])
        .success();

    project
        .run("", &["search", "--similar", "LES-001"])
        .success()
        .stdout("0 matches\n");
    assert_eq!(
        project.stdout("", &["search", "--similar", "LES-001", "--drafts"]),
        "FND-001  [draft] Stall margin read by hand  — word match\n1 match\n"
    );
}

#[test]
fn similar_reads_the_team_dossier_and_leaves_out_only_the_entry_itself() {
    let project = Project::new();
    let team = linked_team(&project);
    learn(
        &project,
        "Steady runs overpredict stall margin",
        &["--machine", "axial compressor"],
    );
    // The team's LES-001 has the same title and tag. It is another entry, so it is listed.
    learn_in_team_with(
        &team,
        &project,
        "Steady runs overpredict stall margin",
        &["--machine", "axial compressor"],
    );

    let stdout = project.stdout("", &["search", "--similar", "LES-001"]);
    assert_eq!(result_ids(&stdout), ["team:LES-001"], "{stdout}");

    // With the place `team:`, the team's LES-001 is the entry; the project's is listed instead.
    let stdout = project.stdout("", &["search", "--similar", "team:LES-001"]);
    assert_eq!(result_ids(&stdout), ["LES-001"], "{stdout}");
}

#[test]
fn similar_with_words_is_a_usage_error_and_no_words_without_similar_is_too() {
    let project = Project::new();
    learn(&project, "Steady runs overpredict stall margin", &[]);

    project
        .run("", &["search", "stall", "--similar", "LES-001"])
        .code(2)
        .stderr(contains("not both"));
    project.run("", &["search"]).code(2);
}

#[test]
fn an_unknown_similar_id_is_not_found() {
    let project = Project::new();
    project
        .run("", &["search", "--similar", "LES-404"])
        .code(1)
        .stderr(contains("no entry LES-404"));
    // A team entry in a project with no team dossier: the team cannot be reached.
    project
        .run("", &["search", "--similar", "team:LES-001"])
        .code(4);
}

#[test]
fn similar_lists_an_entry_whose_title_holds_other_forms_of_the_words() {
    let project = Project::new();
    learn(&project, "Reusing one valve connection", &[]);
    learn(&project, "Connection reuse on the rig", &[]);

    assert_eq!(
        project.stdout("", &["search", "--similar", "LES-001"]),
        "LES-002  Connection reuse on the rig  — word match\n1 match\n"
    );
}

#[test]
fn similar_leaves_out_an_entry_that_shares_only_the_common_words() {
    let project = Project::new();
    learn(&project, "Reusing the valve and connection", &[]);
    // The two entries share only `the` and `and`, which relate nothing (R-FIND-1).
    learn(&project, "Pump and the drive shaft", &[]);

    project
        .run("", &["search", "--similar", "LES-001"])
        .success()
        .stdout("0 matches\n");
}
