//! Runs the built program for the hint on a new tag (R-WRITE-19): a new entry with a tag that no
//! other entry has, and that shares a word stem with a tag in use, adds a warning; the entry is
//! written all the same. Each test runs in its own project folder, with the clock fixed by
//! `common::Project`.

mod common;

use common::Project;
use predicates::prelude::PredicateBooleanExt;
use predicates::str::contains;

/// The warning for the new tag `ssh-session` when `ssh` is in use.
const HINT: &str = "new tag ssh-session: tags in use that look like it: ssh";

/// Invented text for the parts of a lesson.
const STATEMENT: &str = "A long idle shell session drops the tunnel after ten minutes.";
const VALID_FOR: &str = "An invented jump host with the default keep-alive settings.";
const EVIDENCE: &str = "An invented session log, lines 3 to 9.";

/// Runs `decide` as anna with the invented decision `text` and the tags `tags`.
fn decide(project: &Project, text: &str, tags: &str) -> assert_cmd::assert::Assert {
    project.run(
        "anna",
        &[
            "decide",
            text,
            "--reason",
            "The invented jump host asks for it.",
            "--tags",
            tags,
        ],
    )
}

/// Runs `learn` as anna-claude with a complete lesson and the tags `tags`, plus `extra`.
fn learn(project: &Project, tags: &str, extra: &[&str]) -> assert_cmd::assert::Assert {
    let mut args = vec![
        "learn",
        STATEMENT,
        "--valid-for",
        VALID_FOR,
        "--evidence",
        EVIDENCE,
        "--confidence",
        "simulated",
        "--tags",
        tags,
    ];
    args.extend_from_slice(extra);
    project.run("anna-claude", &args)
}

#[test]
fn a_new_tag_that_looks_like_one_in_use_gives_a_hint_and_the_entry_is_written() {
    let project = Project::new();
    decide(&project, "Keep the jump host on key login.", "ssh")
        .success()
        .stderr(contains("new tag").not());

    decide(
        &project,
        "Close idle shell sessions after an hour.",
        "ssh-session",
    )
    .success()
    .stderr(contains(HINT))
    .stderr(contains("; dossier topics --tags counts them"));

    let text = std::fs::read_to_string(project.entry_file("DEC-002")).expect("the second decision");
    assert!(text.contains("\n- tags: ssh-session\n"));
}

#[test]
fn a_tag_in_use_gives_no_hint() {
    let project = Project::new();
    decide(&project, "Keep the jump host on key login.", "ssh").success();
    decide(
        &project,
        "Close idle shell sessions after an hour.",
        "ssh-session",
    )
    .success();

    decide(&project, "Rotate the jump host keys yearly.", "ssh")
        .success()
        .stderr(contains("new tag").not());
}

#[test]
fn a_new_tag_with_no_look_alike_gives_no_hint() {
    let project = Project::new();
    decide(&project, "Keep the jump host on key login.", "ssh").success();

    decide(&project, "Service the invented pumps in spring.", "pumps")
        .success()
        .stderr(contains("new tag").not());
}

#[test]
fn the_hint_appears_for_an_llm_draft_and_for_a_dry_run() {
    let project = Project::new();
    decide(&project, "Keep the jump host on key login.", "ssh").success();

    learn(&project, "ssh-session", &["--dry-run"])
        .success()
        .stderr(contains(HINT));

    learn(&project, "ssh-session", &[])
        .success()
        .stderr(contains(HINT));
    let text = std::fs::read_to_string(project.entry_file("LES-001")).expect("the lesson");
    assert!(text.contains("\n- tags: ssh-session\n"));
}

#[test]
fn changing_an_existing_entry_gives_no_hint() {
    let project = Project::new();
    decide(&project, "Keep the jump host on key login.", "ssh").success();
    decide(&project, "Service the invented pumps in spring.", "pumps").success();

    project
        .run("anna", &["set", "DEC-002", "--field", "tags=ssh-agent"])
        .success()
        .stderr(contains("new tag").not());

    let text = std::fs::read_to_string(project.entry_file("DEC-002")).expect("the decision");
    assert!(text.contains("\n- tags: ssh-agent\n"));
}
