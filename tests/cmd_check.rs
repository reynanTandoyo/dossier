//! Runs the built program for `check`: a clean dossier is ok; each kind of problem is printed on
//! its own line and the command exits with 1, with and without `--json`; links and credentials.
//! Each test runs in its own temporary project folder with the clock fixed; the names and texts
//! are invented.

mod common;
#[path = "support/check.rs"]
mod support;

use common::Project;
use serde_json::Value;
use std::fs;
use support::{
    NOW, OBSERVATION, OK, decide, learn_by, line_of, problems, shown, text_of, write_entry,
};

#[test]
fn a_clean_dossier_with_two_entries_is_ok() {
    let project = Project::new();
    assert_eq!(project.stdout("anna", &["check"]), OK);

    decide(&project);
    project.stdout(
        "ben",
        &["found", OBSERVATION, "--evidence", "Runs 12 and 13."],
    );

    assert_eq!(project.stdout("anna", &["check"]), OK);
}

#[test]
fn a_clean_dossier_is_ok_in_json_too() {
    let project = Project::new();
    decide(&project);

    let stdout = project.stdout("anna", &["check", "--json"]);
    let value: Value = serde_json::from_str(stdout.trim()).expect("one line of JSON");

    assert_eq!(value["schema"], "dossier.check.v1");
    assert_eq!(value["ok"], true);
    assert!(value["data"].is_null());
}

#[test]
fn approved_lessons_and_drafts_by_an_llm_are_ok() {
    let project = Project::new();
    learn_by(&project, "anna");
    learn_by(&project, "anna-claude");

    assert_eq!(project.stdout("anna", &["check"]), OK);
}

#[test]
fn a_file_renamed_to_another_id_gives_name() {
    let project = Project::new();
    decide(&project);
    let file = project.entry_file("DEC-001");
    let renamed = file.with_file_name(
        file.file_name()
            .and_then(|name| name.to_str())
            .expect("a file name")
            .replacen("DEC-001", "DEC-009", 1),
    );
    fs::rename(&file, &renamed).expect("the file is renamed");

    assert_eq!(
        problems(&project),
        format!(
            "error: {}:1: DEC-001 NAME file name does not start with DEC-001-\nDOSSIER: 1 problems\n",
            shown(&renamed)
        )
    );
}

#[test]
fn a_related_field_naming_a_missing_entry_gives_link() {
    let project = Project::new();
    decide(&project);
    let text = text_of(&project, "DEC-001");
    let changed = text.replacen("- history:", "- related: DEC-999\n- history:", 1);
    write_entry(&project, "DEC-001", &changed);

    let line = line_of(&changed, "- related: DEC-999");
    assert_eq!(
        problems(&project),
        format!(
            "error: {}:{line}: DEC-001 LINK related names DEC-999, which does not exist\nDOSSIER: 1 problems\n",
            shown(&project.entry_file("DEC-001"))
        )
    );
}

#[test]
fn an_approved_lesson_edited_by_hand_gives_changed() {
    let project = Project::new();
    learn_by(&project, "anna");
    let text = text_of(&project, "LES-001");
    let changed = text.replace(
        "overpredict the stall margin",
        "underpredict the stall margin",
    );
    assert_ne!(changed, text);
    write_entry(&project, "LES-001", &changed);

    assert_eq!(
        problems(&project),
        format!(
            "error: {}:1: LES-001 CHANGED approved lesson changed after approval\nDOSSIER: 1 problems\n",
            shown(&project.entry_file("LES-001"))
        )
    );
}

#[test]
fn an_entry_with_the_author_line_deleted_gives_who() {
    let project = Project::new();
    decide(&project);
    let text = text_of(&project, "DEC-001");
    let without = text.replacen("- author: anna\n", "", 1);
    assert_ne!(without, text);
    write_entry(&project, "DEC-001", &without);

    assert_eq!(
        problems(&project),
        format!(
            "error: {}:1: DEC-001 WHO missing field author\nDOSSIER: 1 problems\n",
            shown(&project.entry_file("DEC-001"))
        )
    );
}

#[test]
fn a_file_that_does_not_parse_gives_parse_with_no_id() {
    let project = Project::new();
    project.write(
        "DOSSIER/findings/FND-005-broken.md",
        "<!-- dossier-format: 1 -->\nthis file has no heading\n",
    );

    assert_eq!(
        problems(&project),
        "error: DOSSIER/findings/FND-005-broken.md:2: - PARSE no heading\nDOSSIER: 1 problems\n"
    );
}

#[test]
fn an_unknown_status_gives_status() {
    let project = Project::new();
    decide(&project);
    let text = text_of(&project, "DEC-001");
    let changed = text.replacen("- status: approved", "- status: maybe", 1);
    write_entry(&project, "DEC-001", &changed);

    let line = line_of(&changed, "- status: maybe");
    assert_eq!(
        problems(&project),
        format!(
            "error: {}:{line}: DEC-001 STATUS status must be draft, approved, rejected, superseded or retired, not \"maybe\"\nDOSSIER: 1 problems\n",
            shown(&project.entry_file("DEC-001"))
        )
    );
}

#[test]
fn a_created_time_that_is_not_a_time_gives_time() {
    let project = Project::new();
    decide(&project);
    let text = text_of(&project, "DEC-001");
    let changed = text.replacen(
        "- created: 2026-11-20T10:00:00+01:00",
        "- created: yesterday",
        1,
    );
    assert_ne!(changed, text);
    write_entry(&project, "DEC-001", &changed);

    let line = line_of(&changed, "- created: yesterday");
    assert_eq!(
        problems(&project),
        format!(
            "error: {}:{line}: DEC-001 TIME created is not a time: \"yesterday\"\nDOSSIER: 1 problems\n",
            shown(&project.entry_file("DEC-001"))
        )
    );
}

#[test]
fn two_files_with_one_id_give_duplicate_on_each() {
    let project = Project::new();
    decide(&project);
    let original = project.entry_file("DEC-001");
    let copy = original.with_file_name("DEC-001-copy.md");
    fs::copy(&original, &copy).expect("the entry is copied");

    let stderr = problems(&project);
    let (original, copy) = (shown(&original), shown(&copy));
    assert!(
        stderr.contains(&format!(
            "{original}:2: DEC-001 DUPLICATE the same ID is also in {copy}\n"
        )),
        "{stderr}"
    );
    assert!(
        stderr.contains(&format!(
            "{copy}:2: DEC-001 DUPLICATE the same ID is also in {original}\n"
        )),
        "{stderr}"
    );
    assert!(stderr.ends_with("DOSSIER: 2 problems\n"), "{stderr}");
}

#[test]
fn an_approved_entry_without_a_required_section_gives_incomplete() {
    let project = Project::new();
    decide(&project);
    let text = text_of(&project, "DEC-001");
    let changed = text.replacen("## Reason\n", "## Reasons\n", 1);
    assert_ne!(changed, text);
    write_entry(&project, "DEC-001", &changed);

    assert_eq!(
        problems(&project),
        format!(
            "error: {}:1: DEC-001 INCOMPLETE missing section Reason\nDOSSIER: 1 problems\n",
            shown(&project.entry_file("DEC-001"))
        )
    );
}

#[test]
fn problems_fail_with_exit_one_and_refused_in_json() {
    let project = Project::new();
    decide(&project);
    let text = text_of(&project, "DEC-001");
    write_entry(
        &project,
        "DEC-001",
        &text.replacen("- author: anna\n", "", 1),
    );

    let stdout = project
        .run("anna", &["check", "--json"])
        .code(1)
        .get_output()
        .stdout
        .clone();
    let stdout = String::from_utf8(stdout).expect("the standard output is UTF-8");
    let value: Value = serde_json::from_str(stdout.trim()).expect("one line of JSON");

    assert_eq!(value["schema"], "dossier.check.v1");
    assert_eq!(value["ok"], false);
    assert_eq!(value["error"]["code"], "REFUSED");
    let message = value["error"]["message"]
        .as_str()
        .expect("the message is text");
    assert!(message.ends_with("DOSSIER: 1 problems"), "{message}");
    assert!(message.contains(" WHO missing field author\n"), "{message}");
}

#[test]
fn well_formed_block_files_are_ok() {
    let project = Project::new();
    project.write(
        "DOSSIER/values.md",
        "<!-- dossier-format: 1 -->\n# Values of P-001\n\n## design.massflow\n\n- value: 12.4\n- unit: kg/s\n- source: docs/invented-spec.pdf\n- key: yes\n- valid-from: 2026-11-20T10:00:00+01:00\n- history: 2026-11-20T10:00:00+01:00 anna: set — 12.4 kg/s\n",
    );
    project.write(
        "DOSSIER/map.md",
        "<!-- dossier-format: 1 -->\n# Map of P-001\n\n## src/solver\n\n- purpose: time integration\n- history: 2026-11-20T10:00:00+01:00 anna via anna-claude: set\n",
    );
    project.write(
        "DOSSIER/exchange.md",
        "<!-- dossier-format: 1 -->\n# Exchange of P-001\n\n## RCV-001\n\n- date: 2026-11-02\n- from: Customer A\n- history: 2026-11-02T10:00:00+01:00 anna: received\n",
    );
    project.write(
        "DOSSIER/files/T-001.md",
        "<!-- dossier-format: 1 -->\n# Files of T-001\n\n## results/run1.csv\n\n- role: result\n- type: file\n- size: 3\n- history: 2026-11-20T10:00:00+01:00 ben: attached\n",
    );

    assert_eq!(project.stdout("anna", &["check"]), OK);
}

#[test]
fn block_files_that_do_not_parse_give_parse_with_their_line() {
    let project = Project::new();
    project.write(
        "DOSSIER/values.md",
        "<!-- dossier-format: 1 -->\nthis file has no heading\n",
    );
    project.write(
        "DOSSIER/map.md",
        "<!-- dossier-format: 2 -->\n# Map of P-001\n",
    );
    project.write(
        "DOSSIER/files/T-001.md",
        "<!-- dossier-format: 1 -->\nno heading\n## results/run1.csv\n",
    );
    fs::write(
        project.root().join("DOSSIER/exchange.md"),
        [0xFF, 0xFE, b'#', b' ', b'x'],
    )
    .expect("exchange.md is written");

    assert_eq!(
        problems(&project),
        "error: DOSSIER/exchange.md:1: - PARSE not UTF-8\n\
         DOSSIER/files/T-001.md:2: - PARSE no heading\n\
         DOSSIER/map.md:1: - PARSE this file needs a newer dossier program\n\
         DOSSIER/values.md:2: - PARSE no heading\n\
         DOSSIER: 4 problems\n"
    );
}

#[test]
fn a_rests_on_field_naming_a_missing_assumption_gives_link() {
    let project = Project::new();
    decide(&project);
    let text = text_of(&project, "DEC-001");
    let changed = text.replacen("- history:", "- rests-on: ASM-999\n- history:", 1);
    write_entry(&project, "DEC-001", &changed);

    let line = line_of(&changed, "- rests-on: ASM-999");
    assert_eq!(
        problems(&project),
        format!(
            "error: {}:{line}: DEC-001 LINK rests-on names ASM-999, which does not exist\nDOSSIER: 1 problems\n",
            shown(&project.entry_file("DEC-001"))
        )
    );
}

#[test]
fn a_rests_on_field_of_a_file_block_is_checked_like_an_entry_link() {
    let project = Project::new();
    project.stdout(
        "ben",
        &[
            "assume",
            "The inlet profile is uniform.",
            "--reason",
            "No measured profile was delivered.",
        ],
    );
    let text = "<!-- dossier-format: 1 -->\n# Files of T-001\n\n## results/run1.csv\n\n- role: result\n- type: file\n- rests-on: ASM-001, ASM-999\n- history: 2026-11-20T10:00:00+01:00 ben: attached\n";
    project.write("DOSSIER/files/T-001.md", text);

    let line = line_of(text, "- rests-on: ASM-001, ASM-999");
    assert_eq!(
        problems(&project),
        format!(
            "error: DOSSIER/files/T-001.md:{line}: - LINK results/run1.csv rests-on names ASM-999, which does not exist\nDOSSIER: 1 problems\n"
        )
    );
}

#[test]
fn a_typed_link_naming_a_missing_entry_gives_link() {
    for field in ["refines", "refined-by", "contradicts", "distinct"] {
        let project = Project::new();
        decide(&project);
        let assignment = format!("{field}=DEC-099");
        project.stdout("anna", &["set", "DEC-001", "--field", &assignment]);

        let line = line_of(
            &text_of(&project, "DEC-001"),
            &format!("- {field}: DEC-099"),
        );
        assert_eq!(
            problems(&project),
            format!(
                "error: {}:{line}: DEC-001 LINK {field} names DEC-099, which does not exist\nDOSSIER: 1 problems\n",
                shown(&project.entry_file("DEC-001"))
            )
        );
    }
}

#[test]
fn a_settle_by_field_is_written_and_gives_no_problem() {
    let project = Project::new();
    project.stdout(
        "ben",
        &[
            "assume",
            "The inlet profile is uniform.",
            "--reason",
            "No measured profile was delivered.",
        ],
    );
    project.stdout(
        "ben",
        &[
            "set",
            "ASM-001",
            "--field",
            "settle-by=the rig test in March",
        ],
    );

    let text = text_of(&project, "ASM-001");
    assert!(
        text.lines()
            .any(|line| line == "- settle-by: the rig test in March")
    );
    assert_eq!(project.stdout("anna", &["check"]), OK);
}

/// An invented password line that `check` reports without its value.
const CREDENTIAL_LINE: &str = "password: hunter2secret";

/// The value of CREDENTIAL_LINE. `check` must never print it.
const CREDENTIAL_VALUE: &str = "hunter2secret";

/// The end of a SECRET line for a password line (format.md §27, design.md section 13).
const SECRET_MESSAGE: &str = "looks like a credential (password); remove it, or a person allows it with --allow-credential-like on the command that writes it";

#[test]
fn a_password_line_added_by_hand_to_an_entry_gives_secret_without_its_value() {
    let project = Project::new();
    decide(&project);
    let changed = format!("{}{CREDENTIAL_LINE}\n", text_of(&project, "DEC-001"));
    write_entry(&project, "DEC-001", &changed);

    let line = line_of(&changed, CREDENTIAL_LINE);
    let stderr = problems(&project);
    assert_eq!(
        stderr,
        format!(
            "error: {}:{line}: DEC-001 SECRET {SECRET_MESSAGE}\nDOSSIER: 1 problems\n",
            shown(&project.entry_file("DEC-001"))
        )
    );
    assert!(!stderr.contains(CREDENTIAL_VALUE), "{stderr}");
}

#[test]
fn a_password_line_that_a_person_allowed_is_not_reported() {
    let project = Project::new();
    project
        .command("anna", NOW)
        .env("DOSSIER_ANSWERS", "")
        .args(["found", CREDENTIAL_LINE, "--allow-credential-like"])
        .assert()
        .success();
    decide(&project);
    let changed = format!("{}{CREDENTIAL_LINE}\n", text_of(&project, "DEC-001"));
    write_entry(&project, "DEC-001", &changed);

    assert_eq!(project.stdout("anna", &["check"]), OK);
}

#[test]
fn a_password_line_in_a_file_block_gives_secret_with_no_id() {
    let project = Project::new();
    let text = format!(
        "<!-- dossier-format: 1 -->\n# Files of T-001\n\n## results/run1.csv\n\n- role: result\n- type: file\n{CREDENTIAL_LINE}\n- history: 2026-11-20T10:00:00+01:00 ben: attached\n"
    );
    project.write("DOSSIER/files/T-001.md", &text);

    let line = line_of(&text, CREDENTIAL_LINE);
    let stderr = problems(&project);
    assert_eq!(
        stderr,
        format!(
            "error: DOSSIER/files/T-001.md:{line}: - SECRET {SECRET_MESSAGE}\nDOSSIER: 1 problems\n"
        )
    );
    assert!(!stderr.contains(CREDENTIAL_VALUE), "{stderr}");
}
