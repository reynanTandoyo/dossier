//! Runs the built program for `check --fix`: fields moved by hand are put back in order, and an
//! approved entry keeps its checksum.
//! Each test runs in its own temporary project folder with the clock fixed; the names and texts
//! are invented.

mod common;
#[path = "support/check.rs"]
mod support;

use common::Project;
use support::{
    EVIDENCE, NOW, OK, STATEMENT, VALID_FOR, decide, learn_by, problems, record_approval,
    remove_format_line_by_hand, shown, text_of, write_entry,
};

/// Moves the line that starts with `moved` of the entry `id` by hand to just after the line that
/// starts with `anchor`, each line whole with its own ending. Returns the text before the move.
fn move_line_after(project: &Project, id: &str, moved: &str, anchor: &str) -> String {
    let original = text_of(project, id);
    let mut lines: Vec<String> = original.split_inclusive('\n').map(str::to_string).collect();
    let from = lines
        .iter()
        .position(|line| line.starts_with(moved))
        .expect("the moved line is in the entry");
    let line = lines.remove(from);
    let to = lines
        .iter()
        .position(|line| line.starts_with(anchor))
        .expect("the anchor line is in the entry");
    lines.insert(to + 1, line);
    write_entry(project, id, &lines.concat());
    original
}

/// The history line that `check --fix` adds for fields put in order, as anna at the fixed time.
fn field_order_history() -> String {
    format!("- history: {NOW} anna: fixed — field order\n")
}

#[test]
fn check_fix_puts_back_a_field_moved_by_hand_below_the_one_after_it() {
    let project = Project::new();
    decide(&project);
    let original = move_line_after(&project, "DEC-001", "- created:", "- author:");
    // The order of the fields is not a problem for `check`: it reports nothing.
    assert_eq!(project.stdout("anna", &["check"]), OK);

    let stdout = project.stdout("anna", &["check", "--fix"]);
    let file = project.entry_file("DEC-001");
    assert_eq!(
        stdout,
        format!("{}: fields put in order\n{OK}", shown(&file))
    );

    // The only other change is the history line of the repair; every other line is as it was.
    let text = text_of(&project, "DEC-001");
    assert!(text.contains(&field_order_history()), "{text}");
    assert_eq!(text.replacen(&field_order_history(), "", 1), original);
    assert_eq!(project.stdout("anna", &["check"]), OK);
}

#[test]
fn check_fix_keeps_an_unknown_field_at_its_place_among_the_known_ones() {
    let project = Project::new();
    decide(&project);
    let canonical = text_of(&project, "DEC-001");
    let with_unknown = canonical.replacen(
        "- status: approved\n",
        "- status: approved\n- zeta: kept by hand\n",
        1,
    );
    write_entry(&project, "DEC-001", &with_unknown);
    move_line_after(&project, "DEC-001", "- created:", "- author:");

    project.stdout("anna", &["check", "--fix"]);

    // The known fields are in order again; the unknown key stays between `status` and the rest.
    let text = text_of(&project, "DEC-001");
    let expected = canonical.replacen(
        "- status: approved\n",
        "- status: approved\n- zeta: kept by hand\n",
        1,
    );
    assert_eq!(text.replacen(&field_order_history(), "", 1), expected);
}

#[test]
fn check_fix_keeps_the_history_lines_where_they_are() {
    let project = Project::new();
    decide(&project);
    let canonical = text_of(&project, "DEC-001");
    let created = format!("- history: {NOW} anna: created\n");
    // The first history line is moved up under `kind` by hand, and `created` below `author`.
    let moved_up = |text: &str| {
        text.replacen(&created, "", 1).replacen(
            "- kind: decision\n",
            &format!("- kind: decision\n{created}"),
            1,
        )
    };
    write_entry(&project, "DEC-001", &moved_up(&canonical));
    move_line_after(&project, "DEC-001", "- created:", "- author:");

    project.stdout("anna", &["check", "--fix"]);

    // The history line keeps its text and its place; only the fields around it moved back.
    let text = text_of(&project, "DEC-001");
    assert_eq!(
        text.replacen(&field_order_history(), "", 1),
        moved_up(&canonical)
    );
}

#[test]
fn check_fix_does_not_write_an_entry_whose_fields_are_in_order() {
    let project = Project::new();
    decide(&project);
    let before = text_of(&project, "DEC-001");
    let records = project.entry_journal().len();

    assert_eq!(project.stdout("anna", &["check", "--fix"]), OK);

    assert_eq!(text_of(&project, "DEC-001"), before);
    assert_eq!(project.entry_journal().len(), records);
}

#[test]
fn check_fix_keeps_the_crlf_endings_of_moved_fields() {
    let project = Project::new();
    decide(&project);
    let crlf = text_of(&project, "DEC-001").replace('\n', "\r\n");
    write_entry(&project, "DEC-001", &crlf);
    move_line_after(&project, "DEC-001", "- created:", "- author:");

    project.stdout("anna", &["check", "--fix"]);

    let text = text_of(&project, "DEC-001");
    assert!(
        !text.replace("\r\n", "").contains('\n'),
        "a bare LF in {text:?}"
    );
    let history = field_order_history().replace('\n', "\r\n");
    assert_eq!(text.replacen(&history, "", 1), crlf);
}

#[test]
fn check_fix_puts_back_the_fields_of_an_approved_lesson_and_it_is_unchanged_again() {
    let project = Project::new();
    learn_by(&project, "anna");
    move_line_after(&project, "LES-001", "- created:", "- author:");
    // The approved text is no longer the text that was approved, so `check` reports it.
    let stderr = problems(&project);
    assert!(
        stderr.contains("LES-001 CHANGED approved lesson changed after approval"),
        "{stderr}"
    );

    let stdout = project.stdout("anna", &["check", "--fix"]);
    let file = project.entry_file("LES-001");
    assert_eq!(
        stdout,
        format!("{}: fields put in order\n{OK}", shown(&file))
    );
    assert_eq!(project.stdout("anna", &["check"]), OK);
}

#[test]
fn check_fix_puts_in_order_the_approval_fields_an_approved_llm_lesson_got_after_its_tags() {
    let project = Project::new();
    project.stdout(
        "ben-codex",
        &[
            "learn",
            STATEMENT,
            "--valid-for",
            VALID_FOR,
            "--evidence",
            EVIDENCE,
            "--confidence",
            "simulated",
            "--title",
            "Steady mixing-plane runs overpredict stall margin",
            "--tags",
            "rig",
        ],
    );
    // Approval adds `approved` and `valid-from` before the history lines, after the tags. Neither
    // is part of the approval checksum, so the order can be put right without a change.
    project
        .command("anna", NOW)
        .env("DOSSIER_ANSWERS", "a")
        .args(["approve", "LES-001"])
        .assert()
        .success();

    let stdout = project.stdout("anna", &["check", "--fix"]);
    let file = project.entry_file("LES-001");
    assert_eq!(
        stdout,
        format!("{}: fields put in order\n{OK}", shown(&file))
    );
    assert_eq!(project.stdout("anna", &["check"]), OK);
}

#[test]
fn check_fix_leaves_an_approved_entry_in_its_order_when_the_new_order_would_change_it() {
    let project = Project::new();
    learn_by(&project, "anna");
    // `machine` is written above `status`, which is out of order, and the approval records that
    // text. `machine` is not a metadata field (D70), so its place counts in the checksum.
    let original = text_of(&project, "LES-001");
    let out_of_order = original.replacen(
        "- status: approved\n",
        "- machine: lab\n- status: approved\n",
        1,
    );
    assert_ne!(out_of_order, original);
    write_entry(&project, "LES-001", &out_of_order);
    record_approval(&project, "LES-001", &out_of_order);
    let before = text_of(&project, "LES-001");
    assert_eq!(project.stdout("anna", &["check"]), OK);

    // Moving `machine` into its place would make the approved lesson read as changed: it stays.
    let output = project
        .run("anna", &["check", "--fix"])
        .code(0)
        .get_output()
        .clone();
    assert_eq!(
        String::from_utf8(output.stdout).expect("the standard output is UTF-8"),
        OK
    );
    let stderr = String::from_utf8(output.stderr).expect("the standard error is UTF-8");
    assert!(
        stderr.contains(
            "fields not put in order, because the approved entry would then show as changed"
        ),
        "{stderr}"
    );
    assert_eq!(text_of(&project, "LES-001"), before);
    assert_eq!(project.stdout("anna", &["check"]), OK);
}

#[test]
fn check_fix_leaves_an_approved_lesson_without_a_format_line_as_it_is() {
    let project = Project::new();
    learn_by(&project, "anna");
    // The approval is recorded for the text without a format line, so adding one would change it.
    remove_format_line_by_hand(&project, "LES-001");
    record_approval(&project, "LES-001", &text_of(&project, "LES-001"));
    let without = text_of(&project, "LES-001");
    assert_eq!(project.stdout("anna", &["check"]), OK);

    let output = project
        .run("anna", &["check", "--fix"])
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
            "warning: {}: format line not added, because the approved entry would then show as changed\n",
            shown(&project.entry_file("LES-001"))
        )
    );
    assert_eq!(text_of(&project, "LES-001"), without);
    assert_eq!(project.stdout("anna", &["check"]), OK);
}

#[test]
fn check_fix_leaves_an_approved_lesson_with_both_repairs_as_it_is() {
    let project = Project::new();
    learn_by(&project, "anna");
    // The fields are out of order and there is no format line; the approval records that text.
    move_line_after(&project, "LES-001", "- created:", "- author:");
    remove_format_line_by_hand(&project, "LES-001");
    record_approval(&project, "LES-001", &text_of(&project, "LES-001"));
    let before = text_of(&project, "LES-001");
    assert_eq!(project.stdout("anna", &["check"]), OK);

    let output = project
        .run("anna", &["check", "--fix"])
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
            "warning: {}: fields not put in order and format line not added, because the approved entry would then show as changed\n",
            shown(&project.entry_file("LES-001"))
        )
    );
    assert_eq!(text_of(&project, "LES-001"), before);
    assert_eq!(project.stdout("anna", &["check"]), OK);
}

#[test]
fn check_fix_puts_back_the_format_line_of_an_approved_lesson_and_it_is_unchanged_again() {
    let project = Project::new();
    learn_by(&project, "anna");
    remove_format_line_by_hand(&project, "LES-001");
    // The approved text had the format line, so the text without it reads as changed.
    assert!(
        problems(&project).contains("LES-001 CHANGED approved lesson changed after approval"),
        "the entry reads as changed"
    );

    let stdout = project.stdout("anna", &["check", "--fix"]);
    let file = project.entry_file("LES-001");
    assert_eq!(stdout, format!("{}: format line added\n{OK}", shown(&file)));
    assert_eq!(project.stdout("anna", &["check"]), OK);
}
