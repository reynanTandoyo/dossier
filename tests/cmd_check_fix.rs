//! Runs the built program for `check --fix`: a file is renamed back to its ID and title, and a
//! format line removed by hand is put back.
//! Each test runs in its own temporary project folder with the clock fixed; the names and texts
//! are invented.

mod common;
#[path = "support/check.rs"]
mod support;

use common::Project;
use std::fs;
use std::path::PathBuf;
use support::{
    FORMAT_LINE, NOW, OBSERVATION, OK, decide, learn_by, remove_format_line_by_hand, shown,
    text_of, write_entry,
};

/// The title of the finding that `titled_finding` records, so that its file is
/// FND-001-mass-flow-oscillates.md.
const TITLE: &str = "Mass flow oscillates";

/// Records the finding FND-001 by ben, titled TITLE.
fn titled_finding(project: &Project) {
    project.stdout(
        "ben",
        &[
            "found",
            OBSERVATION,
            "--evidence",
            "Runs 12 and 13.",
            "--title",
            TITLE,
        ],
    );
}

/// Renames the file of `id` by hand to `name`, in the same folder, and returns the new path.
fn rename_by_hand(project: &Project, id: &str, name: &str) -> PathBuf {
    let file = project.entry_file(id);
    let renamed = file.with_file_name(name);
    fs::rename(&file, &renamed).expect("the file is renamed");
    renamed
}

#[test]
fn check_fix_renames_a_file_back_to_its_id_and_title() {
    let project = Project::new();
    titled_finding(&project);
    let wrong = rename_by_hand(&project, "FND-001", "FND-001-wrong.md");

    // A plain check reports nothing here (the ID is right) and changes nothing.
    assert_eq!(project.stdout("anna", &["check"]), OK);
    assert!(wrong.exists());

    let stdout = project.stdout("anna", &["check", "--fix"]);
    let right = project.entry_file("FND-001");
    assert_eq!(
        stdout,
        format!(
            "fixed: {} renamed to {}\n{}",
            shown(&wrong),
            shown(&right),
            OK
        )
    );
    assert!(!wrong.exists());
    assert_eq!(
        right.file_name().and_then(|name| name.to_str()),
        Some("FND-001-mass-flow-oscillates.md")
    );
    assert_eq!(project.stdout("anna", &["check"]), OK);
}

#[test]
fn check_fix_records_the_repair_in_the_history_and_the_journal() {
    let project = Project::new();
    titled_finding(&project);
    rename_by_hand(&project, "FND-001", "FND-001-wrong.md");

    project.stdout("anna", &["check", "--fix"]);

    let text = text_of(&project, "FND-001");
    assert!(
        text.contains("- history: 2026-11-20T10:00:00+01:00 anna: fixed — file name\n"),
        "{text}"
    );
    let records = project.entry_journal();
    let last = records.last().expect("the repair is in the journal");
    assert_eq!(last.id, "FND-001");
    assert_eq!(last.name, "anna");
    assert_eq!(last.command, "check");
    assert_eq!(last.event, "fixed");
    assert_eq!(last.detail, "file name");
}

#[test]
fn check_fix_with_a_dry_run_renames_nothing() {
    let project = Project::new();
    titled_finding(&project);
    let wrong = rename_by_hand(&project, "FND-001", "FND-001-wrong.md");
    let right = project
        .root()
        .join("DOSSIER/findings/FND-001-mass-flow-oscillates.md");

    let output = project
        .run("anna", &["check", "--fix", "--dry-run"])
        .code(0)
        .get_output()
        .clone();

    assert_eq!(
        String::from_utf8(output.stdout).expect("the standard output is UTF-8"),
        OK
    );
    assert_eq!(
        String::from_utf8(output.stderr).expect("the standard error is UTF-8"),
        format!(
            "warning: dry run: would rename {} to {}\n",
            shown(&wrong),
            shown(&right)
        )
    );
    assert!(wrong.exists());
    assert!(!right.exists());
}

#[test]
fn check_fix_without_a_name_is_a_usage_error_and_changes_nothing() {
    let project = Project::new();
    titled_finding(&project);
    let wrong = rename_by_hand(&project, "FND-001", "FND-001-wrong.md");

    let stderr = project
        .run("", &["check", "--fix"])
        .code(2)
        .get_output()
        .stderr
        .clone();
    let stderr = String::from_utf8(stderr).expect("the standard error is UTF-8");
    assert!(stderr.contains("needs a name"), "{stderr}");
    assert!(wrong.exists());
}

#[test]
fn check_fix_leaves_a_file_alone_when_its_right_name_is_taken() {
    let project = Project::new();
    titled_finding(&project);
    let wrong = rename_by_hand(&project, "FND-001", "FND-001-wrong.md");
    project.write(
        "DOSSIER/findings/FND-001-mass-flow-oscillates.md",
        "<!-- dossier-format: 1 -->\nthis file has no heading\n",
    );

    let stderr = project
        .run("anna", &["check", "--fix"])
        .code(1)
        .get_output()
        .stderr
        .clone();
    assert_eq!(
        String::from_utf8(stderr).expect("the standard error is UTF-8"),
        "error: DOSSIER/findings/FND-001-mass-flow-oscillates.md:2: - PARSE no heading\nDOSSIER: 1 problems\n"
    );
    assert!(wrong.exists());
}

#[test]
fn check_fix_renames_an_approved_lesson_without_a_changed_mark() {
    let project = Project::new();
    learn_by(&project, "anna");
    let wrong = rename_by_hand(&project, "LES-001", "LES-001-wrong.md");

    let stdout = project.stdout("anna", &["check", "--fix"]);
    let right = project.entry_file("LES-001");
    assert_eq!(
        stdout,
        format!(
            "fixed: {} renamed to {}\n{}",
            shown(&wrong),
            shown(&right),
            OK
        )
    );
    assert_eq!(project.stdout("anna", &["check"]), OK);
}

#[test]
fn check_fix_puts_back_a_format_line_removed_by_hand() {
    let project = Project::new();
    decide(&project);
    let original = remove_format_line_by_hand(&project, "DEC-001");
    // A file without a format line is read as version 1, so a plain check is still ok.
    assert_eq!(project.stdout("anna", &["check"]), OK);

    let stdout = project.stdout("anna", &["check", "--fix"]);
    let file = project.entry_file("DEC-001");
    assert_eq!(stdout, format!("{}: format line added\n{OK}", shown(&file)));

    // The only other change is the history line of the repair; every other byte is as it was.
    let text = text_of(&project, "DEC-001");
    let history = format!("- history: {NOW} anna: fixed — format line\n");
    assert!(
        text.starts_with(&format!("{FORMAT_LINE}\n# DEC-001")),
        "{text}"
    );
    assert_eq!(text.replacen(&history, "", 1), original);
    assert_eq!(project.stdout("anna", &["check"]), OK);
}

#[test]
fn check_fix_records_the_format_line_in_the_history_and_the_journal() {
    let project = Project::new();
    decide(&project);
    remove_format_line_by_hand(&project, "DEC-001");

    project.stdout("anna", &["check", "--fix"]);

    let text = text_of(&project, "DEC-001");
    assert!(
        text.contains("- history: 2026-11-20T10:00:00+01:00 anna: fixed — format line\n"),
        "{text}"
    );
    let records = project.entry_journal();
    let last = records.last().expect("the repair is in the journal");
    assert_eq!(last.id, "DEC-001");
    assert_eq!(last.name, "anna");
    assert_eq!(last.command, "check");
    assert_eq!(last.event, "fixed");
    assert_eq!(last.detail, "format line");
}

#[test]
fn check_fix_gives_a_crlf_format_line_to_an_entry_saved_with_crlf() {
    let project = Project::new();
    decide(&project);
    let crlf = text_of(&project, "DEC-001").replace('\n', "\r\n");
    write_entry(
        &project,
        "DEC-001",
        &crlf.replacen(&format!("{FORMAT_LINE}\r\n"), "", 1),
    );

    project.stdout("anna", &["check", "--fix"]);

    let text = text_of(&project, "DEC-001");
    assert!(
        text.starts_with(&format!("{FORMAT_LINE}\r\n# DEC-001")),
        "{text}"
    );
    assert!(
        !text.replace("\r\n", "").contains('\n'),
        "a bare LF in {text:?}"
    );
    let history = format!("- history: {NOW} anna: fixed — format line\r\n");
    assert_eq!(text.replacen(&history, "", 1), crlf);
    assert_eq!(project.stdout("anna", &["check"]), OK);
}

#[test]
fn check_fix_keeps_a_byte_order_mark_at_the_very_start() {
    let project = Project::new();
    decide(&project);
    let original = remove_format_line_by_hand(&project, "DEC-001");
    write_entry(
        &project,
        "DEC-001",
        &format!("\u{feff}{}", text_of(&project, "DEC-001")),
    );

    project.stdout("anna", &["check", "--fix"]);

    let text = text_of(&project, "DEC-001");
    let history = format!("- history: {NOW} anna: fixed — format line\n");
    assert!(
        text.starts_with(&format!("\u{feff}{FORMAT_LINE}\n# DEC-001")),
        "{text}"
    );
    assert_eq!(text.matches('\u{feff}').count(), 1, "{text}");
    assert_eq!(
        text.replacen(&history, "", 1),
        format!("\u{feff}{original}")
    );
}

#[test]
fn check_fix_with_a_dry_run_adds_no_format_line() {
    let project = Project::new();
    decide(&project);
    remove_format_line_by_hand(&project, "DEC-001");
    let without = text_of(&project, "DEC-001");
    let file = project.entry_file("DEC-001");

    let output = project
        .run("anna", &["check", "--fix", "--dry-run"])
        .code(0)
        .get_output()
        .clone();

    assert_eq!(
        String::from_utf8(output.stdout).expect("the standard output is UTF-8"),
        OK
    );
    assert_eq!(
        String::from_utf8(output.stderr).expect("the standard error is UTF-8"),
        format!("warning: dry run: would write {}\n", shown(&file))
    );
    assert_eq!(text_of(&project, "DEC-001"), without);
}

#[test]
fn check_fix_renames_and_adds_a_format_line_in_one_repair() {
    let project = Project::new();
    titled_finding(&project);
    remove_format_line_by_hand(&project, "FND-001");
    let wrong = rename_by_hand(&project, "FND-001", "FND-001-wrong.md");

    let stdout = project.stdout("anna", &["check", "--fix"]);
    let right = project.entry_file("FND-001");
    assert_eq!(
        stdout,
        format!(
            "fixed: {} renamed to {}\n{}: format line added\n{OK}",
            shown(&wrong),
            shown(&right),
            shown(&right)
        )
    );
    assert!(!wrong.exists());

    let text = text_of(&project, "FND-001");
    assert!(
        text.starts_with(&format!("{FORMAT_LINE}\n# FND-001")),
        "{text}"
    );
    assert!(text.contains(&format!("- history: {NOW} anna: fixed — file name\n")));
    assert!(text.contains(&format!("- history: {NOW} anna: fixed — format line\n")));
    let records = project.entry_journal();
    let last = records.last().expect("the repair is in the journal");
    assert_eq!(last.id, "FND-001");
    assert_eq!(last.event, "fixed");
    assert_eq!(last.detail, "file name, format line");
    assert_eq!(project.stdout("anna", &["check"]), OK);
}
