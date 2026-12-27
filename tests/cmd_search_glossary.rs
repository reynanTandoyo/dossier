//! Runs the built program for `search` through the glossaries of the project and the team
//! (R-TERM-4) and by the stem of a word.
//! Each test runs in its own temporary project folder with the clock fixed; the names and texts
//! are invented.

mod common;
#[path = "support/search.rs"]
mod support;

use common::Project;
use predicates::str::contains;
use std::fs;
use support::{LATER, NOW, learn_in_team, linked_team, result_ids};

/// A glossary file in the format of format.md section 20, with one invented term, its meaning
/// and its other spelling `also`, written into the dossier folder `dossier`.
fn write_glossary(dossier: &std::path::Path, code: &str, term: &str, also: &str) {
    let text = format!(
        "<!-- dossier-format: 1 -->\n# Glossary of {code}\n\n## {term}\n\n\
         - meaning: an invented test term\n- also: {also}\n"
    );
    fs::write(dossier.join("glossary.md"), text).expect("the glossary file is written");
}

#[test]
fn a_german_word_finds_the_english_entries_through_the_project_glossary() {
    let project = Project::new();
    project
        .run(
            "anna",
            &["found", "The mass flow still oscillated by 0.4 %"],
        )
        .success();
    let expected = "FND-001  The mass flow still oscillated by 0.4 %  — \
        # FND-001 · The mass flow still oscillated by 0.4 %\n\
        1 match\n";

    project
        .run("", &["search", "Massenstrom"])
        .success()
        .stdout("0 matches\n");

    write_glossary(
        &project.root().join("DOSSIER"),
        "P-001",
        "mass flow",
        "Massenstrom",
    );
    assert_eq!(project.stdout("", &["search", "Massenstrom"]), expected);
    assert_eq!(project.stdout("", &["search", "MASSENSTROM"]), expected);
    assert_eq!(project.stdout("", &["search", "mass flow"]), expected);
}

#[test]
fn a_spelling_found_in_the_text_is_the_line_shown() {
    let project = Project::new();
    project
        .run(
            "anna",
            &[
                "assume",
                "Seal leakage is negligible",
                "--reason",
                "Measured mass flow through the seal stayed under 1 %.",
            ],
        )
        .success();
    write_glossary(
        &project.root().join("DOSSIER"),
        "P-001",
        "mass flow",
        "Massenstrom",
    );

    let stdout = project.stdout("", &["search", "Massenstrom"]);
    assert_eq!(result_ids(&stdout), ["ASM-001"], "{stdout}");
    assert!(
        stdout.contains("— Measured mass flow through the seal stayed under 1 %.\n"),
        "{stdout}"
    );
    assert!(stdout.ends_with("1 match\n"), "{stdout}");
}

#[test]
fn a_word_matches_a_word_of_the_same_stem_and_a_title_match_comes_first() {
    let project = Project::new();
    project
        .run("anna", &["found", "Reusing one valve connection"])
        .success();
    project
        .run_at(
            "anna",
            LATER,
            &[
                "assume",
                "Seal leakage is negligible",
                "--reason",
                "The connection is reused on each run.",
            ],
        )
        .success();

    // `reuse` matches `Reusing` in the title, so the older finding is in the title group and comes
    // before the newer assumption, which has `reused` only in its text.
    let stdout = project.stdout("", &["search", "connection", "reuse"]);
    assert_eq!(result_ids(&stdout), ["FND-001", "ASM-001"], "{stdout}");
    assert!(stdout.ends_with("2 matches\n"), "{stdout}");
}

#[test]
fn a_word_found_by_its_stem_is_listed_with_the_line_that_holds_it() {
    let project = Project::new();
    project
        .run(
            "anna",
            &[
                "assume",
                "Seal wear is slow",
                "--reason",
                "The seal is replaced at each overhaul.",
            ],
        )
        .success();
    project
        .run_at(
            "anna",
            LATER,
            &[
                "assume",
                "Seal life is long",
                "--reason",
                "Seal replacement costs little.",
            ],
        )
        .success();

    let expected = "ASM-002  Seal life is long  — Seal replacement costs little.\n\
        ASM-001  Seal wear is slow  — The seal is replaced at each overhaul.\n\
        2 matches\n";
    assert_eq!(project.stdout("", &["search", "replaced"]), expected);
}

#[test]
fn the_team_glossary_is_used_by_the_project_search() {
    let project = Project::new();
    let team = linked_team(&project);
    write_glossary(
        &team.path().join("DOSSIER"),
        "TEAM",
        "pressure ratio",
        "Druckverhältnis",
    );
    learn_in_team(
        &team,
        &project,
        NOW,
        "Steady runs overpredict the pressure ratio",
    );
    project
        .run("anna", &["found", "Stall margin of the first stage"])
        .success();

    let stdout = project.stdout("", &["search", "Druckverhältnis"]);
    assert_eq!(result_ids(&stdout), ["team:LES-001"], "{stdout}");
    assert!(stdout.ends_with("1 match\n"), "{stdout}");
}

#[test]
fn team_search_uses_only_the_team_glossary() {
    let project = Project::new();
    let team = linked_team(&project);
    write_glossary(
        &project.root().join("DOSSIER"),
        "P-001",
        "pressure ratio",
        "Druckverhältnis",
    );
    learn_in_team(
        &team,
        &project,
        NOW,
        "Steady runs overpredict the pressure ratio",
    );

    // The project's term is not in the team's glossary, so `--team` finds nothing.
    project
        .run("", &["--team", "search", "Druckverhältnis"])
        .success()
        .stdout("0 matches\n");
    // The project's own search does use the project's term.
    let stdout = project.stdout("", &["search", "Druckverhältnis"]);
    assert_eq!(result_ids(&stdout), ["team:LES-001"], "{stdout}");
}

#[test]
fn an_unreadable_glossary_is_a_warning_and_the_search_goes_on() {
    let project = Project::new();
    project
        .run("anna", &["found", "Stall seen at the lowest mass flow"])
        .success();
    fs::write(
        project.root().join("DOSSIER").join("glossary.md"),
        [0xff, 0xfe, b'#'],
    )
    .expect("the glossary file is written");

    let assert = project
        .run("", &["search", "stall"])
        .success()
        .stderr(contains("warning: glossary.md: not UTF-8"));
    let stdout = String::from_utf8(assert.get_output().stdout.clone()).expect("UTF-8 output");
    let expected = "FND-001  Stall seen at the lowest mass flow  — \
        # FND-001 · Stall seen at the lowest mass flow\n\
        1 match\n";
    assert_eq!(stdout, expected);
}
