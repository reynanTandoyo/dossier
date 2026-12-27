//! Runs the built program for the results of `search` that hold only some of the words: listed
//! after the full matches and marked in JSON.
//! Each test runs in its own temporary project folder with the clock fixed; the names and texts
//! are invented.

mod common;
#[path = "support/search.rs"]
mod support;

use common::Project;
use std::fs;
use support::LATER;

/// Two entries for the words `valve rotor`: DEC-001 holds both in its title, FND-001 holds only
/// `rotor`, in its title and a day later.
fn valve_and_rotor(project: &Project) {
    project
        .run(
            "anna",
            &[
                "decide",
                "Valve rotor clearance is set at the cold stop",
                "--reason",
                "Set the clearance cold before the first hot run.",
            ],
        )
        .success();
    project
        .run_at(
            "anna",
            LATER,
            &["found", "Rotor speed drifts after restart"],
        )
        .success();
}

#[test]
fn an_entry_with_only_some_of_the_words_is_listed_after_the_full_matches() {
    let project = Project::new();
    valve_and_rotor(&project);

    let expected = "DEC-001  Valve rotor clearance is set at the cold stop  — \
        # DEC-001 · Valve rotor clearance is set at the cold stop\n\
        some of the words:\n\
        FND-001  Rotor speed drifts after restart\n\
        1 match, 1 with some of the words\n";
    assert_eq!(project.stdout("", &["search", "valve", "rotor"]), expected);

    // With --full only the full match is printed whole, and the count is of the full matches.
    let first = fs::read_to_string(project.entry_file("DEC-001")).expect("the decision file");
    assert_eq!(
        project.stdout("", &["search", "valve", "rotor", "--full"]),
        format!("{first}1 match\n")
    );
}

#[test]
fn no_entry_with_every_word_says_so_and_lists_the_partial_ones() {
    let project = Project::new();
    project
        .run("anna", &["found", "Rotor speed drifts after restart"])
        .success();

    let expected = "some of the words:\n\
        FND-001  Rotor speed drifts after restart\n\
        0 matches, 1 with some of the words\n";
    assert_eq!(project.stdout("", &["search", "rotor", "nozzle"]), expected);
}

#[test]
fn partial_results_weigh_each_word_by_every_entry_searched() {
    let project = Project::new();
    project
        .run(
            "anna",
            &[
                "decide",
                "Each command opens its own connection",
                "--reason",
                "Each run starts its own ssh session.",
            ],
        )
        .success();
    project
        .run(
            "anna",
            &[
                "decide",
                "Entry numbers are never reused",
                "--reason",
                "A number belongs to one entry for good.",
            ],
        )
        .success();
    for title in [
        "Cache entries are reused across runs",
        "Probe slots are reused after a restart",
        "Lock files are reused by the next run",
        "Temp folders are reused between builds",
        "Session tokens are reused on retry",
    ] {
        project.run("anna", &["found", title]).success();
    }

    // Only DEC-001 holds `connection`, and six entries hold a form of `reuse`, so DEC-001 weighs
    // most. No entry holds both words, so every entry is listed under `some of the words:`.
    let expected = "some of the words:\n\
        DEC-001  Each command opens its own connection\n\
        DEC-002  Entry numbers are never reused\n\
        FND-001  Cache entries are reused across runs\n\
        FND-002  Probe slots are reused after a restart\n\
        FND-003  Lock files are reused by the next run\n\
        FND-004  Temp folders are reused between builds\n\
        FND-005  Session tokens are reused on retry\n\
        0 matches, 7 with some of the words\n";
    assert_eq!(
        project.stdout("", &["search", "connection", "reuse"]),
        expected
    );
}

#[test]
fn partial_results_cut_to_ten_still_show_their_linked_lines() {
    let project = Project::new();
    project
        .run("anna", &["found", "Invented follow-up on the rig"])
        .success();
    // Fifteen decisions hold `rotor` and no `valve`, and each links the finding FND-001.
    for n in 1..=15 {
        project
            .run(
                "anna",
                &[
                    "decide",
                    &format!("Rotor limit set number {n}"),
                    "--reason",
                    "Invented reason for the test.",
                ],
            )
            .success();
        project
            .run("anna", &["link", &format!("DEC-{n:03}"), "FND-001"])
            .success();
    }

    // All fifteen weigh the same, so the first ten by ID are listed, each with its linked line; the
    // last five are cut and not listed.
    let lines: String = (1..=10)
        .map(|n| {
            format!(
                "DEC-{n:03}  Rotor limit set number {n}\n  linked: FND-001 · Invented follow-up on the rig\n"
            )
        })
        .collect();
    let expected = format!("some of the words:\n{lines}0 matches, 10 with some of the words\n");
    assert_eq!(project.stdout("", &["search", "valve", "rotor"]), expected);
}

#[test]
fn one_typed_word_never_lists_partial_results() {
    let project = Project::new();
    valve_and_rotor(&project);
    project
        .run("anna", &["found", "Nozzle wear was measured"])
        .success();

    let stdout = project.stdout("", &["search", "rotor"]);
    assert!(!stdout.contains("some of the words"), "{stdout}");
    assert!(stdout.ends_with("2 matches\n"), "{stdout}");

    let json = project.stdout("", &["--json", "search", "rotor"]);
    let value: serde_json::Value = serde_json::from_str(&json).expect("one JSON line");
    let hits = value["data"].as_array().expect("the results");
    assert_eq!(hits.len(), 2, "{json}");
    assert!(hits.iter().all(|hit| hit["match"] == "all"), "{json}");
}

#[test]
fn json_marks_each_result_all_or_some_with_the_full_matches_first() {
    let project = Project::new();
    valve_and_rotor(&project);

    let stdout = project.stdout("", &["--json", "search", "valve", "rotor"]);
    let value: serde_json::Value = serde_json::from_str(&stdout).expect("one JSON line");
    let hits = value["data"].as_array().expect("the results");
    assert_eq!(hits.len(), 2, "{stdout}");
    assert_eq!(hits[0]["id"], "DEC-001");
    assert_eq!(hits[0]["match"], "all");
    assert_eq!(hits[1]["id"], "FND-001");
    assert_eq!(hits[1]["match"], "some");
    assert_eq!(hits[1]["line"], "Rotor speed drifts after restart");
}

#[test]
fn a_draft_with_some_of_the_words_is_listed_only_with_drafts() {
    let project = Project::new();
    project
        .run(
            "anna",
            &[
                "decide",
                "Valve rotor clearance is set at the cold stop",
                "--reason",
                "Set the clearance cold before the first hot run.",
            ],
        )
        .success();
    project
        .run_at(
            "anna",
            LATER,
            &["found", "Rotor speed drifts after restart", "--later"],
        )
        .success();

    let approved = "DEC-001  Valve rotor clearance is set at the cold stop  — \
        # DEC-001 · Valve rotor clearance is set at the cold stop\n\
        1 match\n";
    assert_eq!(project.stdout("", &["search", "valve", "rotor"]), approved);

    let expected = "DEC-001  Valve rotor clearance is set at the cold stop  — \
        # DEC-001 · Valve rotor clearance is set at the cold stop\n\
        some of the words:\n\
        FND-001  [draft] Rotor speed drifts after restart\n\
        1 match, 1 with some of the words\n";
    assert_eq!(
        project.stdout("", &["search", "valve", "rotor", "--drafts"]),
        expected
    );
}
