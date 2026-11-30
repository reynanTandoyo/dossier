//! Runs the built program for `sweep`: two approved entries whose titles share their rare words
//! are one pair, with the rules for judging it, and an unrelated entry is not named; a link
//! between the two leaves no pair; a `distinct` field set on either side leaves no pair (D65);
//! a draft is never paired; `--limit` cuts the pairs; `--json` gives the IDs, kinds, titles and
//! scores; and nothing is written. Each test runs in its own temporary project folder with the
//! clock fixed by `common::Project` (2026-11-20T10:00:00+01:00).

mod common;

use common::Project;
use std::fs;

/// Invented titles. The first two share the rare words labyrinth, seal, clearance and millimetres;
/// the third is about something else.
const LABYRINTH_ONE: &str = "Labyrinth seal clearance fixed at two millimetres";
const LABYRINTH_TWO: &str = "Labyrinth seal clearance kept at two millimetres for the rig";
const LABYRINTH_THREE: &str =
    "Labyrinth seal clearance checked at two millimetres after the rebuild";
const COOLANT: &str = "Coolant manifold pressure logged every ten seconds";

/// Invented reasons, one for the labyrinth decisions and one for the coolant decision.
const LABYRINTH_REASON: &str = "An invented reason: the tighter gap leaked less in the rig.";
const COOLANT_REASON: &str = "An invented reason: the logged values drifted slowly over the shift.";

/// Invented parts of a lesson for the LLM draft.
const VALID_FOR: &str = "An invented test rig with a tip Mach number above 1.1.";
const EVIDENCE: &str = "An invented comparison of two speedlines, section 1.";

/// The first line of the rules printed after the pairs.
const RULES_START: &str = "Judge each pair with your person; change nothing without their yes:\n";

/// Decides an approved decision as anna, with its reason.
fn decide(project: &Project, title: &str, reason: &str) {
    project.stdout("anna", &["decide", title, "--reason", reason]);
}

/// Marks the pair `id` and `other` as distinct: sets the field `distinct` of `id` to `other`.
fn mark_distinct(project: &Project, id: &str, other: &str) {
    let field = format!("distinct={other}");
    project.stdout("anna", &["set", id, "--field", field.as_str()]);
}

/// Runs `learn` as anna-claude with a complete lesson: a draft, not in force.
fn draft_lesson(project: &Project, statement: &str) {
    project
        .run(
            "anna-claude",
            &[
                "learn",
                statement,
                "--valid-for",
                VALID_FOR,
                "--evidence",
                EVIDENCE,
                "--confidence",
                "simulated",
            ],
        )
        .success();
}

/// The number of pair lines in the output: each pair has two, and the decision kind is in both.
fn pair_lines(stdout: &str) -> usize {
    stdout
        .lines()
        .filter(|line| line.contains(" · decision · "))
        .count()
}

/// The journal, as its text.
fn journal_text(project: &Project) -> String {
    project.read("DOSSIER/.state/journal.jsonl")
}

#[test]
fn two_decisions_with_the_same_rare_words_are_one_pair_and_the_third_is_not_named() {
    let project = Project::new();
    decide(&project, LABYRINTH_ONE, LABYRINTH_REASON);
    decide(&project, LABYRINTH_TWO, LABYRINTH_REASON);
    decide(&project, COOLANT, COOLANT_REASON);

    let stdout = project.stdout("", &["sweep"]);
    let head = format!(
        "1 pair of entries in force looks alike:\n\n\
         DEC-001 · decision · {LABYRINTH_ONE}\n\
         DEC-002 · decision · {LABYRINTH_TWO}\n\n\
         {RULES_START}"
    );
    assert!(stdout.starts_with(&head), "{stdout}");
    assert!(
        stdout
            .contains("- The same lesson under other conditions (Valid for) is not a duplicate.\n"),
        "{stdout}"
    );
    assert!(!stdout.contains("DEC-003"), "{stdout}");
}

#[test]
fn a_link_between_the_two_leaves_no_pair() {
    let project = Project::new();
    decide(&project, LABYRINTH_ONE, LABYRINTH_REASON);
    decide(&project, LABYRINTH_TWO, LABYRINTH_REASON);
    assert_eq!(
        project.stdout("", &["sweep"]).lines().next(),
        Some("1 pair of entries in force looks alike:")
    );

    project.stdout("anna", &["link", "DEC-001", "DEC-002"]);

    assert_eq!(
        project.stdout("", &["sweep"]),
        "no entries in force look alike\n"
    );
}

#[test]
fn a_pair_marked_distinct_on_the_first_entry_is_not_listed() {
    let project = Project::new();
    decide(&project, LABYRINTH_ONE, LABYRINTH_REASON);
    decide(&project, LABYRINTH_TWO, LABYRINTH_REASON);
    assert_eq!(
        project.stdout("", &["sweep"]).lines().next(),
        Some("1 pair of entries in force looks alike:")
    );

    mark_distinct(&project, "DEC-001", "DEC-002");

    assert_eq!(
        project.stdout("", &["sweep"]),
        "no entries in force look alike\n"
    );
}

#[test]
fn a_pair_marked_distinct_on_the_second_entry_is_not_listed() {
    let project = Project::new();
    decide(&project, LABYRINTH_ONE, LABYRINTH_REASON);
    decide(&project, LABYRINTH_TWO, LABYRINTH_REASON);

    mark_distinct(&project, "DEC-002", "DEC-001");

    assert_eq!(
        project.stdout("", &["sweep"]),
        "no entries in force look alike\n"
    );
}

#[test]
fn a_pair_marked_distinct_is_left_out_and_the_other_pairs_stay() {
    let project = Project::new();
    decide(&project, LABYRINTH_ONE, LABYRINTH_REASON);
    decide(&project, LABYRINTH_TWO, LABYRINTH_REASON);
    decide(&project, LABYRINTH_THREE, LABYRINTH_REASON);
    mark_distinct(&project, "DEC-001", "DEC-002");

    let stdout = project.stdout("", &["sweep"]);
    assert!(
        stdout.starts_with("2 pairs of entries in force look alike:\n"),
        "{stdout}"
    );
    assert_eq!(pair_lines(&stdout), 4, "{stdout}");
    let blocks: Vec<&str> = stdout
        .split("\n\n")
        .filter(|block| block.contains(" · decision · "))
        .collect();
    assert!(
        blocks
            .iter()
            .all(|block| !(block.contains("DEC-001 · ") && block.contains("DEC-002 · "))),
        "{stdout}"
    );
}

#[test]
fn a_listed_pair_comes_with_the_rule_for_distinct_entries() {
    let project = Project::new();
    decide(&project, LABYRINTH_ONE, LABYRINTH_REASON);
    decide(&project, LABYRINTH_TWO, LABYRINTH_REASON);

    let stdout = project.stdout("", &["sweep"]);
    assert!(
        stdout.contains(
            "- They only look alike and are not about the same thing: dossier link <A> <B> --as distinct.\n"
        ),
        "{stdout}"
    );
}

#[test]
fn a_draft_that_looks_like_a_decision_is_not_paired() {
    let project = Project::new();
    decide(&project, LABYRINTH_ONE, LABYRINTH_REASON);
    decide(&project, LABYRINTH_TWO, LABYRINTH_REASON);
    draft_lesson(
        &project,
        "Labyrinth seal clearance at two millimetres closes the leak path",
    );

    let stdout = project.stdout("", &["sweep"]);
    assert!(
        stdout.starts_with("1 pair of entries in force looks alike:\n"),
        "{stdout}"
    );
    assert!(!stdout.contains("LES-001"), "{stdout}");
    assert_eq!(pair_lines(&stdout), 2, "{stdout}");
}

#[test]
fn limit_cuts_the_pairs_and_the_count_line_follows_the_cut() {
    let project = Project::new();
    decide(&project, LABYRINTH_ONE, LABYRINTH_REASON);
    decide(&project, LABYRINTH_TWO, LABYRINTH_REASON);
    decide(&project, LABYRINTH_THREE, LABYRINTH_REASON);

    let all = project.stdout("", &["sweep"]);
    assert!(
        all.starts_with("3 pairs of entries in force look alike:\n"),
        "{all}"
    );
    assert_eq!(pair_lines(&all), 6, "{all}");

    let one = project.stdout("", &["sweep", "--limit", "1"]);
    assert!(
        one.starts_with("1 pair of entries in force looks alike:\n"),
        "{one}"
    );
    assert_eq!(pair_lines(&one), 2, "{one}");
}

#[test]
fn json_gives_the_ids_kinds_titles_and_a_score_of_each_pair() {
    let project = Project::new();
    decide(&project, LABYRINTH_ONE, LABYRINTH_REASON);
    decide(&project, LABYRINTH_TWO, LABYRINTH_REASON);

    let stdout = project.stdout("", &["--json", "sweep"]);
    let value: serde_json::Value = serde_json::from_str(&stdout).expect("one JSON line");
    let pairs = value["data"]["pairs"].as_array().expect("a list of pairs");

    assert_eq!(pairs.len(), 1, "{stdout}");
    assert_eq!(pairs[0]["a"]["id"], "DEC-001", "{stdout}");
    assert_eq!(pairs[0]["a"]["kind"], "decision", "{stdout}");
    assert_eq!(pairs[0]["a"]["title"], LABYRINTH_ONE, "{stdout}");
    assert_eq!(pairs[0]["b"]["id"], "DEC-002", "{stdout}");
    assert_eq!(pairs[0]["b"]["kind"], "decision", "{stdout}");
    assert_eq!(pairs[0]["b"]["title"], LABYRINTH_TWO, "{stdout}");
    assert!(pairs[0]["score"].as_u64().is_some(), "{stdout}");
}

/// The first and second parts of the invented words of the generated titles: 30 words.
const WORD_STARTS: [&str; 5] = ["ba", "do", "ki", "mu", "ta"];
const WORD_ENDS: [&str; 6] = ["ren", "sol", "vik", "lum", "pex", "dor"];

/// The invented word number `n` of the 30 (any `n` is taken modulo 30).
fn title_word(n: usize) -> String {
    format!("{}{}", WORD_STARTS[n % 5], WORD_ENDS[(n / 5) % 6])
}

/// The text of an approved decision file with the given ID and title.
fn decision_file(id: &str, title: &str) -> String {
    format!(
        "<!-- dossier-format: 1 -->\n\
         # {id} · {title}\n\n\
         - kind: decision\n\
         - status: approved\n\
         - created: 2026-11-20T10:00:00+01:00\n\
         - author: anna\n\
         - approved: 2026-11-20T10:00:00+01:00 by anna\n\
         - valid-from: 2026-11-20T10:00:00+01:00\n\
         - history: 2026-11-20T10:00:00+01:00 anna: created\n\
         - history: 2026-11-20T10:00:00+01:00 anna: approved\n\n\
         ## Decision\n\n\
         {title}.\n\n\
         ## Reason\n\n\
         An invented reason for a generated entry.\n"
    )
}

#[test]
fn two_thousand_entries_are_swept_and_pairs_are_listed() {
    let project = Project::new();
    for n in 1..=2000usize {
        let title = format!(
            "{} {} {}",
            title_word(n),
            title_word(n / 30),
            title_word(n / 900)
        );
        let id = format!("DEC-{n:04}");
        project.write(
            &format!("DOSSIER/decisions/{id}-generated.md"),
            &decision_file(&id, &title),
        );
    }

    let stdout = project.stdout("", &["sweep"]);

    assert!(
        stdout.starts_with("20 pairs of entries in force look alike:\n"),
        "{}",
        stdout.lines().take(5).collect::<Vec<_>>().join("\n")
    );
    assert_eq!(pair_lines(&stdout), 40);
}

#[test]
fn sweep_writes_nothing_and_the_journal_keeps_its_lines() {
    let project = Project::new();
    decide(&project, LABYRINTH_ONE, LABYRINTH_REASON);
    decide(&project, LABYRINTH_TWO, LABYRINTH_REASON);
    decide(&project, COOLANT, COOLANT_REASON);
    let journal_before = journal_text(&project);
    let lines_before = journal_before.lines().count();
    let first_before = fs::read(project.entry_file("DEC-001")).expect("the entry file can be read");
    let second_before =
        fs::read(project.entry_file("DEC-002")).expect("the entry file can be read");

    project.stdout("", &["sweep"]);

    let journal_after = journal_text(&project);
    assert_eq!(journal_after.lines().count(), lines_before);
    assert_eq!(journal_after, journal_before);
    assert_eq!(
        fs::read(project.entry_file("DEC-001")).expect("the entry file can be read"),
        first_before
    );
    assert_eq!(
        fs::read(project.entry_file("DEC-002")).expect("the entry file can be read"),
        second_before
    );
}
