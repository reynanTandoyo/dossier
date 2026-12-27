//! Runs the built program for `show`: the file text as stored, the marks of the status on a first
//! line, the `--json` data, an unknown ID, and the state of an investigation.
//! Each test runs in its own temporary project folder with the clock fixed; the names and texts
//! are invented.

mod common;
#[path = "support/show.rs"]
mod support;

use common::Project;
use predicates::str::contains;
use serde_json::json;
use std::fs;
use support::{
    EVIDENCE, LESSON_TITLE, STATEMENT, VALID_FOR, hand_written_finding, learn_by, show_data,
    text_of,
};

/// The statement after the change a test makes to the approved lesson by hand.
const CHANGED_STATEMENT: &str =
    "Steady runs with a mixing-plane interface underpredict the stall margin.";

/// Invented text: why a proposal is turned down in the test that declines one.
const DECLINE_REASON: &str = "An invented reason: the inlet profile was not checked.";

/// The time of that declining: a day after the fixed clock of `common::Project`.
const DECLINED_AT: &str = "2026-11-21T09:30:00+01:00";

#[test]
fn an_approved_finding_prints_the_file_text_with_no_marks() {
    let project = Project::new();
    project.stdout(
        "anna",
        &[
            "found",
            "The oscillation stayed.",
            "--evidence",
            "Runs 12 and 13.",
        ],
    );

    let stored = text_of(&project, "FND-001");
    let stdout = project.stdout("anna", &["show", "FND-001"]);

    assert_eq!(stdout, stored);
    assert!(
        stdout.starts_with("<!-- dossier-format: 1 -->\n# FND-001 · The oscillation stayed.\n")
    );
}

#[test]
fn the_id_is_found_in_any_case_with_or_without_a_place_prefix_and_needs_no_name() {
    let project = Project::new();
    project.stdout("anna", &["found", "A finding."]);

    let stored = text_of(&project, "FND-001");
    for id in ["fnd-001", "P-001:FND-001", "p-001:fnd-001"] {
        assert_eq!(project.stdout("", &["show", id]), stored, "{id}");
    }
}

#[test]
fn a_draft_lesson_starts_with_the_draft_mark() {
    let project = Project::new();
    assert_eq!(
        learn_by(&project, "anna-claude"),
        "LES-001: added (draft, waiting for approval)\n"
    );

    let stdout = project.stdout("anna", &["show", "LES-001"]);

    assert_eq!(stdout, format!("[draft]\n{}", text_of(&project, "LES-001")));
    assert!(stdout.starts_with("[draft]\n<!-- dossier-format: 1 -->\n# LES-001 · "));
}

#[test]
fn json_gives_every_field_section_and_the_one_history_line_of_a_draft() {
    let project = Project::new();
    learn_by(&project, "anna-claude");

    let data = show_data(&project, "LES-001");

    assert_eq!(data["id"], "LES-001");
    assert_eq!(data["title"], LESSON_TITLE);
    assert_eq!(data["kind"], "lesson");
    assert_eq!(data["status"], "draft");
    assert_eq!(data["marks"], json!(["[draft]"]));
    assert_eq!(
        data["path"],
        "DOSSIER/lessons/LES-001-steady-mixing-plane-runs-overpredict-stall-margin.md"
    );
    assert_eq!(data["fields"]["author"], "anna");
    assert_eq!(data["fields"]["via"], "anna-claude");
    assert_eq!(data["fields"]["confidence"], "simulated");
    assert_eq!(data["fields"]["status"], "draft");
    assert_eq!(data["fields"]["created"], "2026-11-20T10:00:00+01:00");
    assert!(data["fields"]["approved"].is_null());
    assert_eq!(
        data["fields"]["history"],
        json!(["2026-11-20T10:00:00+01:00 anna via anna-claude: created"])
    );
    assert_eq!(data["sections"]["Statement"], STATEMENT);
    assert_eq!(data["sections"]["Valid for"], VALID_FOR);
    assert_eq!(data["sections"]["Evidence"], EVIDENCE);
}

#[test]
fn json_of_an_approved_finding_has_the_created_and_approved_history_lines() {
    let project = Project::new();
    project.stdout(
        "anna",
        &[
            "found",
            "The oscillation stayed.",
            "--evidence",
            "Runs 12 and 13.",
        ],
    );

    let data = show_data(&project, "FND-001");

    assert_eq!(data["kind"], "finding");
    assert_eq!(data["status"], "approved");
    assert_eq!(data["marks"], json!([]));
    assert_eq!(
        data["path"],
        "DOSSIER/findings/FND-001-the-oscillation-stayed.md"
    );
    assert_eq!(data["fields"]["author"], "anna");
    assert_eq!(
        data["fields"]["approved"],
        "2026-11-20T10:00:00+01:00 by anna"
    );
    assert_eq!(data["fields"]["valid-from"], "2026-11-20T10:00:00+01:00");
    assert_eq!(
        data["fields"]["history"],
        json!([
            "2026-11-20T10:00:00+01:00 anna: created",
            "2026-11-20T10:00:00+01:00 anna: approved",
        ])
    );
    assert_eq!(data["sections"]["Observation"], "The oscillation stayed.");
    assert_eq!(data["sections"]["Evidence"], "Runs 12 and 13.");
}

#[test]
fn an_approved_lesson_changed_by_hand_is_marked_changed_after_approval() {
    let project = Project::new();
    learn_by(&project, "anna");
    let original = text_of(&project, "LES-001");
    assert_eq!(project.stdout("anna", &["show", "LES-001"]), original);

    let changed = original.replace(
        "overpredict the stall margin",
        "underpredict the stall margin",
    );
    assert_ne!(changed, original);
    fs::write(project.entry_file("LES-001"), &changed).expect("the entry is changed by hand");

    let stdout = project.stdout("anna", &["show", "LES-001"]);
    assert_eq!(stdout, format!("[changed after approval]\n{changed}"));
    let data = show_data(&project, "LES-001");
    assert_eq!(data["marks"], json!(["[changed after approval]"]));
    assert_eq!(data["sections"]["Statement"], CHANGED_STATEMENT);
}

#[test]
fn the_status_marks_of_rejected_retired_and_superseded_entries() {
    let project = Project::new();
    project.write(
        "DOSSIER/findings/FND-001-rejected.md",
        &hand_written_finding("FND-001", "rejected", ""),
    );
    project.write(
        "DOSSIER/findings/FND-002-retired.md",
        &hand_written_finding("FND-002", "retired", ""),
    );
    project.write(
        "DOSSIER/findings/FND-003-superseded.md",
        &hand_written_finding("FND-003", "superseded", "- superseded-by: DEC-002\n"),
    );

    for (id, mark) in [
        ("FND-001", "[rejected]"),
        ("FND-002", "[retired]"),
        ("FND-003", "[superseded by DEC-002]"),
    ] {
        let text = text_of(&project, id);
        assert_eq!(
            project.stdout("anna", &["show", id]),
            format!("{mark}\n{text}"),
            "{id}"
        );
    }
    let data = show_data(&project, "FND-003");
    assert_eq!(data["marks"], json!(["[superseded by DEC-002]"]));
    assert_eq!(data["fields"]["superseded-by"], "DEC-002");
}

#[test]
fn a_proposal_starts_with_the_proposed_mark() {
    let project = Project::new();
    project.stdout(
        "anna",
        &[
            "propose",
            "Use the transient runs for the last three points.",
            "--reason",
            "Steady runs converged where the transient run already showed rotating stall.",
        ],
    );

    let text = text_of(&project, "DEC-001");
    assert_eq!(
        project.stdout("anna", &["show", "DEC-001"]),
        format!("[proposed]\n{text}")
    );
    let data = show_data(&project, "DEC-001");
    assert_eq!(data["status"], "proposed");
    assert_eq!(data["marks"], json!(["[proposed]"]));
}

#[test]
fn a_declined_proposal_starts_with_the_declined_mark() {
    let project = Project::new();
    project.stdout(
        "ben",
        &[
            "propose",
            "Use the transient runs.",
            "--reason",
            "Steady runs converged.",
        ],
    );
    project
        .command("ben", DECLINED_AT)
        .env("DOSSIER_ANSWERS", "")
        .args(["decline", "DEC-001", "--reason", DECLINE_REASON])
        .assert()
        .success()
        .stdout("DEC-001: declined\n");

    let text = text_of(&project, "DEC-001");
    assert_eq!(
        project.stdout("anna", &["show", "DEC-001"]),
        format!("[declined]\n{text}")
    );
    let data = show_data(&project, "DEC-001");
    assert_eq!(data["status"], "declined");
    assert_eq!(data["marks"], json!(["[declined]"]));
}

#[test]
fn an_entry_resting_on_wrong_assumptions_shows_the_rests_on_mark() {
    let project = Project::new();
    project.write(
        "DOSSIER/findings/FND-001-rests-on-two.md",
        &hand_written_finding("FND-001", "approved", "- rests-on: ASM-001, ASM-002\n"),
    );

    let text = text_of(&project, "FND-001");
    assert_eq!(
        project.stdout("anna", &["show", "FND-001"]),
        format!("[rests on ASM-001, ASM-002]\n{text}")
    );
    let data = show_data(&project, "FND-001");
    assert_eq!(data["marks"], json!(["[rests on ASM-001, ASM-002]"]));
    assert_eq!(data["fields"]["rests-on"], "ASM-001, ASM-002");
}

#[test]
fn a_proposal_resting_on_a_wrong_assumption_has_both_marks_in_order() {
    let project = Project::new();
    project.stdout(
        "anna",
        &[
            "propose",
            "Use the transient runs.",
            "--reason",
            "Steady runs converged.",
        ],
    );
    let original = text_of(&project, "DEC-001");
    let changed = original.replacen("- history: ", "- rests-on: ASM-001\n- history: ", 1);
    assert_ne!(changed, original);
    fs::write(project.entry_file("DEC-001"), &changed).expect("the entry is changed by hand");

    assert_eq!(
        project.stdout("anna", &["show", "DEC-001"]),
        format!("[proposed] [rests on ASM-001]\n{changed}")
    );
    let data = show_data(&project, "DEC-001");
    assert_eq!(data["marks"], json!(["[proposed]", "[rests on ASM-001]"]));
}

#[test]
fn a_broken_file_elsewhere_is_a_warning_and_the_entry_still_shows() {
    let project = Project::new();
    project.stdout("anna", &["found", "A finding."]);
    project.write(
        "DOSSIER/decisions/DEC-009-broken.md",
        "<!-- dossier-format: 1 -->\nthis file has no heading\n",
    );

    project
        .run("anna", &["show", "FND-001"])
        .success()
        .stdout(contains("# FND-001 · A finding."))
        .stderr(contains("warning:"))
        .stderr(contains("DEC-009-broken.md"));
}

#[test]
fn an_unknown_id_is_exit_1_and_as_json_names_not_found() {
    let project = Project::new();
    project.stdout("anna", &["found", "A finding."]);

    project
        .run("anna", &["show", "DEC-999"])
        .code(1)
        .stderr(contains("error: no entry DEC-999"));
    project
        .run("anna", &["show", "DEC-999", "--json"])
        .code(1)
        .stdout(contains("\"ok\":false"))
        .stdout(contains("\"code\":\"NOT_FOUND\""));
}

/// Invented text: the problem of the investigations that the state-mark tests open.
const INVESTIGATION_PROBLEM: &str =
    "An invented run stops with a negative pressure after 40 iterations.";

#[test]
fn an_open_investigation_shows_the_open_mark_and_a_solved_one_the_solved_mark() {
    let project = Project::new();
    assert_eq!(
        project.stdout("anna", &["problem", INVESTIGATION_PROBLEM]),
        "INV-001: added (open)\n"
    );

    let text = text_of(&project, "INV-001");
    assert_eq!(
        project.stdout("anna", &["show", "INV-001"]),
        format!("[open]\n{text}")
    );
    assert_eq!(show_data(&project, "INV-001")["marks"], json!(["[open]"]));

    assert_eq!(
        project.stdout(
            "anna",
            &["solved", "INV-001", "An invented fix: a smaller time step."],
        ),
        "INV-001: solved\n"
    );

    let text = text_of(&project, "INV-001");
    assert_eq!(
        project.stdout("anna", &["show", "INV-001"]),
        format!("[solved]\n{text}")
    );
    assert_eq!(show_data(&project, "INV-001")["marks"], json!(["[solved]"]));
}

#[test]
fn a_given_up_investigation_shows_the_given_up_mark() {
    let project = Project::new();
    project.stdout("anna", &["problem", INVESTIGATION_PROBLEM]);
    project.stdout(
        "anna",
        &[
            "gave-up",
            "INV-001",
            "--reason",
            "An invented reason: the time budget ran out.",
        ],
    );

    let text = text_of(&project, "INV-001");
    assert_eq!(
        project.stdout("anna", &["show", "INV-001"]),
        format!("[given up]\n{text}")
    );
    assert_eq!(
        show_data(&project, "INV-001")["marks"],
        json!(["[given up]"])
    );
}

#[test]
fn a_finding_with_a_state_field_gets_no_state_mark() {
    let project = Project::new();
    project.write(
        "DOSSIER/findings/FND-001-state-open.md",
        &hand_written_finding("FND-001", "approved", "- state: open\n"),
    );

    let text = text_of(&project, "FND-001");
    assert_eq!(project.stdout("anna", &["show", "FND-001"]), text);
    assert_eq!(show_data(&project, "FND-001")["marks"], json!([]));
}
