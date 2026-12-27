//! Helpers that several files of the `check` tests share: entries changed by hand and the parts
//! of the output of the `check` tests.

#![allow(dead_code)]

use crate::common::Project;
use std::fs;
use std::path::Path;

/// Invented text for a decision, a lesson and a finding.
pub const DECISION: &str = "Use the transient runs for the last three points.";

pub const REASON: &str =
    "Steady runs converged where the transient run already showed rotating stall.";

pub const STATEMENT: &str =
    "Steady runs with a mixing-plane interface overpredict the stall margin.";

pub const VALID_FOR: &str = "An invented test rig with a tip Mach number above 1.1.";

pub const EVIDENCE: &str = "An invented comparison of two speedlines, section 1.";

pub const OBSERVATION: &str = "The mass flow still oscillated with half the time step.";

/// The fixed clock of the team dossier's runs (the same as crate::common::Project's).
pub const NOW: &str = "2026-11-20T10:00:00+01:00";

/// The output of `check` when there is no problem.
pub const OK: &str = "DOSSIER: ok (0 problems)\n";

/// Records the decision DEC-001 by anna: approved.
pub fn decide(project: &Project) {
    project.stdout("anna", &["decide", DECISION, "--reason", REASON]);
}

/// Records a lesson with the statement STATEMENT as `agent`: approved for a person, a draft for
/// an LLM.
pub fn learn_by(project: &Project, agent: &str) {
    project.stdout(
        agent,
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
        ],
    );
}

/// The text of the entry file with `id`.
pub fn text_of(project: &Project, id: &str) -> String {
    fs::read_to_string(project.entry_file(id)).expect("the entry file")
}

/// Writes the entry file with `id` by hand, as a person would edit it.
pub fn write_entry(project: &Project, id: &str, text: &str) {
    fs::write(project.entry_file(id), text).expect("the entry is changed by hand");
}

/// The path that `check` prints for `file`: relative to the project folder, with `/`.
pub fn shown(file: &Path) -> String {
    let folder = file
        .parent()
        .and_then(Path::file_name)
        .and_then(|name| name.to_str())
        .expect("the kind folder");
    let name = file
        .file_name()
        .and_then(|name| name.to_str())
        .expect("the file name");
    format!("DOSSIER/{folder}/{name}")
}

/// The line number (1-based) of the first line of `text` that is exactly `line`.
pub fn line_of(text: &str, line: &str) -> usize {
    text.lines()
        .position(|candidate| candidate == line)
        .expect("the line is in the text")
        + 1
}

/// Runs `check` as anna, where it must find problems: asserts exit code 1 and returns the
/// standard error text.
pub fn problems(project: &Project) -> String {
    let stderr = project
        .run("anna", &["check"])
        .code(1)
        .get_output()
        .stderr
        .clone();
    String::from_utf8(stderr).expect("the standard error is UTF-8")
}

/// Records the approval of the entry `id` with the text `text`, as `approve` does for a person at
/// a terminal, which the tests cannot run.
pub fn record_approval(project: &Project, id: &str, text: &str) {
    let state = project.root().join("DOSSIER").join(".state");
    dossier::approval::record(&state, id, text.as_bytes()).expect("the approval is recorded");
}

/// The format line of version 1 (format.md §3).
pub const FORMAT_LINE: &str = "<!-- dossier-format: 1 -->";

/// Removes the format line of the entry `id` by hand, keeping every other byte, and returns the
/// text it had before.
pub fn remove_format_line_by_hand(project: &Project, id: &str) -> String {
    let original = text_of(project, id);
    let without = original.replacen(&format!("{FORMAT_LINE}\n"), "", 1);
    assert_ne!(without, original, "the format line is in the entry");
    write_entry(project, id, &without);
    original
}
