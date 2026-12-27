//! Runs the built program for the warnings of `check`: an abbreviation that no glossary explains
//! (R-TERM-3) and a number without a unit. The command still succeeds.
//! Each test runs in its own temporary project folder with the clock fixed; the names and texts
//! are invented.

mod common;
#[path = "support/check.rs"]
mod support;

use common::Project;
use std::path::{Path, PathBuf};
use support::{EVIDENCE, NOW, OK, VALID_FOR, line_of, problems, shown, text_of, write_entry};

/// Invented observations of findings, for `findings_naming`.
const OBSERVATIONS: [&str; 3] = [
    "The mass flow still oscillated with half the time step.",
    "The outlet temperature drifted after the first hour.",
    "The rotor speed settled only after the third revolution.",
];

/// Records a finding by ben with the observation `observation` and the evidence `evidence`.
fn finding(project: &Project, observation: &str, evidence: &str) {
    project.stdout("ben", &["found", observation, "--evidence", evidence]);
}

/// Records the first `count` findings (FND-001 on) by ben, each with the evidence "Run <n> used
/// the invented <word> setup.", so that `word` appears in `count` entries.
fn findings_naming(project: &Project, word: &str, count: usize) {
    for (number, observation) in OBSERVATIONS.iter().take(count).enumerate() {
        let evidence = format!("Run {} used the invented {word} setup.", 12 + number);
        finding(project, observation, &evidence);
    }
}

/// Runs `check` as anna, where it must succeed: asserts exit code 0 and returns the standard error
/// text, which holds the warnings.
fn warnings(project: &Project) -> String {
    let stderr = project
        .run("anna", &["check"])
        .code(0)
        .get_output()
        .stderr
        .clone();
    String::from_utf8(stderr).expect("the standard error is UTF-8")
}

/// The line number (1-based) of the first line of `text` that contains `word`.
fn line_containing(text: &str, word: &str) -> usize {
    text.lines()
        .position(|line| line.contains(word))
        .expect("the word is in the text")
        + 1
}

/// The message of the TERM warning of CFD, which the first entry FND-001 holds on `line`.
fn cfd_warning(file: &str, line: usize) -> String {
    format!(
        "{file}:{line}: FND-001 TERM CFD appears in 3 entries and is in no glossary; add it with: dossier term add CFD \"<meaning>\""
    )
}

#[test]
fn an_abbreviation_in_three_entries_and_no_glossary_is_a_warning() {
    let project = Project::new();
    findings_naming(&project, "CFD", 3);
    let file = project.entry_file("FND-001");
    let line = line_containing(&text_of(&project, "FND-001"), "CFD");

    assert_eq!(project.stdout("anna", &["check"]), OK);
    assert_eq!(
        warnings(&project),
        format!("warning: {}\n", cfd_warning(&shown(&file), line))
    );
}

#[test]
fn an_abbreviation_in_two_entries_is_not_reported() {
    let project = Project::new();
    findings_naming(&project, "CFD", 2);

    assert_eq!(project.stdout("anna", &["check"]), OK);
    assert_eq!(warnings(&project), "");
}

#[test]
fn an_abbreviation_that_the_project_glossary_explains_is_not_reported() {
    let project = Project::new();
    project.stdout(
        "anna",
        &["term", "add", "CFD", "computational fluid dynamics"],
    );
    findings_naming(&project, "CFD", 3);

    assert_eq!(project.stdout("anna", &["check"]), OK);
    assert_eq!(warnings(&project), "");
}

#[test]
fn a_symbol_or_another_spelling_of_a_term_is_not_reported_whatever_its_case() {
    let project = Project::new();
    project.stdout(
        "anna",
        &[
            "term",
            "add",
            "computational fluid dynamics",
            "fluid flow solved on a mesh",
            "--symbol",
            "CFD",
        ],
    );
    project.stdout(
        "anna",
        &[
            "term",
            "add",
            "finite element analysis",
            "stress and strain solved on a mesh",
            "--also",
            "fea",
        ],
    );
    findings_naming(&project, "CFD", 3);
    findings_naming(&project, "FEA", 3);

    assert_eq!(project.stdout("anna", &["check"]), OK);
    assert_eq!(warnings(&project), "");
}

#[test]
fn a_term_of_the_team_glossary_is_not_reported() {
    let project = Project::new();
    let (_folder, team) = team_dossier(&project);
    link(&project, &team);
    state_none(&project);
    findings_naming(&project, "CFD", 3);
    assert!(
        warnings(&project).contains(" TERM CFD appears in 3 entries"),
        "the team has no CFD term yet"
    );

    project.stdout(
        "anna",
        &[
            "term",
            "add",
            "--team",
            "CFD",
            "computational fluid dynamics",
        ],
    );
    assert_eq!(project.stdout("anna", &["check"]), OK);
    assert_eq!(warnings(&project), "");
}

#[test]
fn references_to_entries_and_exchange_records_are_not_abbreviations() {
    let project = Project::new();
    for observation in OBSERVATIONS {
        finding(
            &project,
            observation,
            "See LES-001 and RCV-001 for the invented data.",
        );
    }

    assert_eq!(project.stdout("anna", &["check"]), OK);
    assert_eq!(warnings(&project), "");
}

#[test]
fn an_abbreviation_is_counted_in_entries_not_in_occurrences() {
    let project = Project::new();
    for observation in &OBSERVATIONS[..2] {
        finding(
            &project,
            observation,
            "The invented CFD run, and the CFD run again.",
        );
    }

    assert_eq!(project.stdout("anna", &["check"]), OK);
    assert_eq!(warnings(&project), "");
}

#[test]
fn an_abbreviation_in_a_field_is_not_counted() {
    let project = Project::new();
    for observation in OBSERVATIONS {
        finding(
            &project,
            observation,
            "Run 12 used the invented solver setup.",
        );
    }
    for id in ["FND-001", "FND-002", "FND-003"] {
        let text = text_of(&project, id);
        let changed = text.replacen("- history:", "- software: CFD\n- history:", 1);
        assert_ne!(changed, text);
        write_entry(&project, id, &changed);
    }

    assert_eq!(project.stdout("anna", &["check"]), OK);
    assert_eq!(warnings(&project), "");
}

#[test]
fn a_problem_is_reported_with_the_warnings_of_the_glossary() {
    let project = Project::new();
    findings_naming(&project, "CFD", 3);
    let file = project.entry_file("FND-001");
    let line = line_containing(&text_of(&project, "FND-001"), "CFD");
    let text = text_of(&project, "FND-002");
    write_entry(
        &project,
        "FND-002",
        &text.replacen("- author: ben\n", "", 1),
    );

    assert_eq!(
        problems(&project),
        format!(
            "error: {}:1: FND-002 WHO missing field author\nwarning: {}\nDOSSIER: 1 problems\n",
            shown(&project.entry_file("FND-002")),
            cfd_warning(&shown(&file), line)
        )
    );
}

#[test]
fn a_glossary_that_does_not_parse_gives_parse_and_no_term_warning() {
    let project = Project::new();
    findings_naming(&project, "CFD", 3);
    project.write(
        "DOSSIER/glossary.md",
        "<!-- dossier-format: 1 -->\nthis file has no heading\n",
    );

    assert_eq!(
        problems(&project),
        "error: DOSSIER/glossary.md:2: - PARSE no heading\nDOSSIER: 1 problems\n"
    );
}

/// A team dossier made by `init --team-dossier --code TEAM` in its own temporary folder, whose
/// name has a space and an umlaut, run as anna. Anna is a member of the team. Returns the folder
/// (it keeps the folder alive) and the DOSSIER folder in it.
fn team_dossier(project: &Project) -> (tempfile::TempDir, PathBuf) {
    let folder = tempfile::Builder::new()
        .prefix("Team Äpfel ")
        .tempdir()
        .expect("a temporary team folder");
    project
        .command("anna", NOW)
        .current_dir(folder.path())
        .args(["init", "--code", "TEAM", "--team-dossier"])
        .assert()
        .success();
    let dossier = folder.path().join("DOSSIER");
    dossier::config::set_list(&dossier, "members", &["anna".to_string()])
        .expect("anna is a member of the team");
    (folder, dossier)
}

/// Links the project to the team dossier at `team`, as `team use` does.
fn link(project: &Project, team: &Path) {
    let path = team.display().to_string();
    project.stdout("anna", &["team", "use", path.as_str()]);
}

/// Writes the project's confidential terms file with the statement that there are none, so that a
/// team write from the project passes the check of R-CONF-5.
fn state_none(project: &Project) {
    project.write(
        "DOSSIER/confidential.md",
        "<!-- dossier-format: 1 -->\n# Confidential terms of P-001\n\n## (no confidential terms)\n\n- stated: 2026-11-02T09:00:00+01:00 by anna\n",
    );
}

/// Writes the how-to HOW-001 with the lines `settings` in its Settings section, as `agent`
/// writes it: approved at once for a person, a draft for an LLM.
fn how_to_with_settings(project: &Project, agent: &str, settings: &str) {
    let settings = format!("Settings={settings}");
    project.stdout(
        agent,
        &[
            "howto",
            "--software",
            "Invented Solver",
            "--title",
            "Warm the solver before a run",
            "--section",
            "Purpose=Prepares an invented solver run.",
            "--section",
            "Steps=Start the invented run with one iteration.",
            "--section",
            &settings,
        ],
    );
}

/// The UNIT warning (R-ENTRY-11) of the line `text` of the entry `id`, on `line` of `file`.
fn unit_warning(file: &str, line: usize, id: &str, text: &str) -> String {
    format!(
        "{file}:{line}: {id} UNIT a number without a unit: \"{text}\"; write the unit, or say that it is dimensionless"
    )
}

#[test]
fn a_number_without_a_unit_in_an_approved_how_to_setting_is_a_warning() {
    let project = Project::new();
    how_to_with_settings(&project, "anna", "CFL: 5");
    let file = project.entry_file("HOW-001");
    let line = line_of(&text_of(&project, "HOW-001"), "CFL: 5");

    assert_eq!(project.stdout("anna", &["check"]), OK);
    assert_eq!(
        warnings(&project),
        format!(
            "warning: {}\n",
            unit_warning(&shown(&file), line, "HOW-001", "CFL: 5")
        )
    );
}

#[test]
fn a_setting_with_a_unit_or_a_word_and_an_exponent_is_not_a_warning() {
    let project = Project::new();
    how_to_with_settings(&project, "anna", "time step: 1e-5 s\nscheme: second order");

    assert_eq!(project.stdout("anna", &["check"]), OK);
    assert_eq!(warnings(&project), "");
}

#[test]
fn a_name_without_a_letter_is_no_setting_but_a_named_number_still_is_a_warning() {
    let project = Project::new();
    how_to_with_settings(&project, "anna", "10:30\ninlet pressure: 4");
    let file = project.entry_file("HOW-001");
    let line = line_of(&text_of(&project, "HOW-001"), "inlet pressure: 4");

    assert_eq!(project.stdout("anna", &["check"]), OK);
    assert_eq!(
        warnings(&project),
        format!(
            "warning: {}\n",
            unit_warning(&shown(&file), line, "HOW-001", "inlet pressure: 4")
        )
    );
}

#[test]
fn a_number_without_a_unit_in_a_draft_how_to_is_not_a_warning() {
    let project = Project::new();
    how_to_with_settings(&project, "anna-claude", "CFL: 5");

    assert_eq!(project.stdout("anna", &["check"]), OK);
    assert_eq!(warnings(&project), "");
}

#[test]
fn a_number_without_a_unit_in_an_approved_lesson_statement_is_a_warning() {
    let project = Project::new();
    project.stdout(
        "anna",
        &[
            "learn",
            "Wall mesh size = 0.5",
            "--valid-for",
            VALID_FOR,
            "--evidence",
            EVIDENCE,
            "--confidence",
            "simulated",
            "--title",
            "Wall mesh size",
        ],
    );
    let file = project.entry_file("LES-001");
    let line = line_of(&text_of(&project, "LES-001"), "Wall mesh size = 0.5");

    assert_eq!(project.stdout("anna", &["check"]), OK);
    assert_eq!(
        warnings(&project),
        format!(
            "warning: {}\n",
            unit_warning(&shown(&file), line, "LES-001", "Wall mesh size = 0.5")
        )
    );
}
