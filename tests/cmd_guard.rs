//! Runs the built program for `guard`: a Claude Code PreToolUse payload on standard input. Exit 2
//! with a message on standard error blocks an edit of a file inside a DOSSIER folder. The first
//! edit of a file in a session that entries in force bind is refused once too, with those entries
//! named; the next edit of it in that session goes through. Every other payload, and text that is
//! not a payload, exits 0 with nothing printed. The payloads are invented, and the program runs in
//! a temporary project folder (common::Project).

mod common;

use common::Project;
use predicates::str::{contains, is_empty, starts_with};
use serde_json::json;

/// The fixed clock of `common::Project`.
const NOW: &str = "2026-11-20T10:00:00+01:00";

/// A Claude Code PreToolUse payload for the Edit tool on `path`, as JSON text.
fn edit(path: &str) -> String {
    json!({
        "session_id": "invented-session",
        "hook_event_name": "PreToolUse",
        "tool_name": "Edit",
        "tool_input": {
            "file_path": path,
            "old_string": "invented old text",
            "new_string": "invented new text",
        },
    })
    .to_string()
}

/// Runs `guard` in the project folder with `payload` on standard input.
fn run_guard(project: &Project, payload: &str) -> assert_cmd::assert::Assert {
    project
        .command("", NOW)
        .arg("guard")
        .write_stdin(payload)
        .assert()
}

#[test]
fn an_edit_of_an_entry_file_is_blocked_with_exit_2() {
    let project = Project::new();
    run_guard(&project, &edit("DOSSIER/findings/FND-001-x.md"))
        .code(2)
        .stdout(is_empty())
        .stderr(starts_with(
            "DOSSIER/findings/FND-001-x.md is inside DOSSIER:",
        ));
}

#[test]
fn an_edit_of_a_file_outside_the_dossier_is_allowed() {
    let project = Project::new();
    run_guard(&project, &edit("README.md"))
        .success()
        .stdout(is_empty())
        .stderr(is_empty());
}

#[test]
fn text_that_is_not_a_payload_is_allowed() {
    let project = Project::new();
    run_guard(&project, "this is not a payload")
        .success()
        .stdout(is_empty());
}

#[test]
fn a_windows_path_with_spaces_and_non_ascii_letters_is_blocked() {
    let project = Project::new();
    run_guard(
        &project,
        &edit(r"C:\Projekte\Mein Ordner\DOSSIER\findings\FND-001-ä.md"),
    )
    .code(2)
    .stderr(starts_with(
        r"C:\Projekte\Mein Ordner\DOSSIER\findings\FND-001-ä.md is inside DOSSIER:",
    ));
}

#[test]
fn a_payload_that_starts_with_a_byte_order_mark_is_read() {
    let project = Project::new();
    run_guard(
        &project,
        &format!("\u{feff}{}", edit("DOSSIER/findings/FND-001-x.md")),
    )
    .code(2)
    .stderr(starts_with(
        "DOSSIER/findings/FND-001-x.md is inside DOSSIER:",
    ));
}

/// A Claude Code PreToolUse payload for the Edit tool on `path` in `session`, as JSON text; without
/// a session_id when `session` is None.
fn edit_in_session(path: &str, session: Option<&str>) -> String {
    let mut payload = json!({
        "hook_event_name": "PreToolUse",
        "tool_name": "Edit",
        "tool_input": {
            "file_path": path,
            "old_string": "invented old text",
            "new_string": "invented new text",
        },
    });
    if let Some(session) = session {
        payload["session_id"] = json!(session);
    }
    payload.to_string()
}

/// Makes the approved decision DEC-001 about the folder src/pump, as anna.
fn decide_about_pump(project: &Project) {
    project.stdout(
        "anna",
        &[
            "decide",
            "Keep the seal gap at 0.2 mm.",
            "--reason",
            "Invented tests leaked above it.",
            "--title",
            "Seal gap",
        ],
    );
    project.stdout("anna", &["set", "DEC-001", "--field", "code=src/pump"]);
}

#[test]
fn the_first_edit_of_a_bound_file_in_a_session_is_refused_with_its_entries() {
    let project = Project::new();
    decide_about_pump(&project);
    run_guard(
        &project,
        &edit_in_session("src/pump/seal.rs", Some("s1")),
    )
    .code(2)
    .stdout(is_empty())
    .stderr(starts_with(
        "Entries in force for src/pump/seal.rs; read them, then make your edit again (dossier show <ID> prints one in full):\n",
    ))
    .stderr(contains("DEC-001 · decision · Seal gap"))
    .stderr(contains("  Keep the seal gap at 0.2 mm."));
}

#[test]
fn the_refusal_names_the_approved_entry_linked_under_the_bound_decision() {
    let project = Project::new();
    decide_about_pump(&project);
    project.stdout(
        "anna",
        &[
            "found",
            "The seal leaks above 40 bar.",
            "--title",
            "Seal leak",
        ],
    );
    project.stdout("anna", &["link", "DEC-001", "FND-001"]);
    run_guard(&project, &edit_in_session("src/pump/seal.rs", Some("s1")))
        .code(2)
        .stdout(is_empty())
        .stderr(starts_with(
            "Entries in force for src/pump/seal.rs; read them, then make your edit again",
        ))
        .stderr(contains("DEC-001 · decision · Seal gap"))
        .stderr(contains(
            "  Keep the seal gap at 0.2 mm.\n  linked: FND-001 · Seal leak\n",
        ));
}

#[test]
fn the_same_edit_again_in_the_same_session_is_allowed_without_output() {
    let project = Project::new();
    decide_about_pump(&project);
    let payload = edit_in_session("src/pump/seal.rs", Some("s1"));
    run_guard(&project, &payload).code(2);
    run_guard(&project, &payload)
        .success()
        .stdout(is_empty())
        .stderr(is_empty());
}

#[test]
fn a_different_session_is_refused_again_for_the_same_file() {
    let project = Project::new();
    decide_about_pump(&project);
    run_guard(&project, &edit_in_session("src/pump/seal.rs", Some("s1"))).code(2);
    run_guard(&project, &edit_in_session("src/pump/seal.rs", Some("s2")))
        .code(2)
        .stdout(is_empty())
        .stderr(starts_with(
            "Entries in force for src/pump/seal.rs; read them, then make your edit again",
        ))
        .stderr(contains("DEC-001 · decision · Seal gap"));
}

#[test]
fn an_edit_without_a_session_is_allowed_without_output() {
    let project = Project::new();
    decide_about_pump(&project);
    run_guard(&project, &edit_in_session("src/pump/seal.rs", None))
        .success()
        .stdout(is_empty())
        .stderr(is_empty());
}

#[test]
fn an_edit_with_an_empty_session_is_allowed_without_output() {
    let project = Project::new();
    decide_about_pump(&project);
    run_guard(&project, &edit_in_session("src/pump/seal.rs", Some("")))
        .success()
        .stdout(is_empty())
        .stderr(is_empty());
}

#[test]
fn a_session_name_with_other_characters_counts_as_no_session() {
    let project = Project::new();
    decide_about_pump(&project);
    let payload = edit_in_session("src/pump/seal.rs", Some("a/b"));
    run_guard(&project, &payload)
        .success()
        .stdout(is_empty())
        .stderr(is_empty());
    run_guard(&project, &payload)
        .success()
        .stdout(is_empty())
        .stderr(is_empty());
}

#[test]
fn an_edit_of_a_file_that_nothing_points_to_is_allowed_without_output() {
    let project = Project::new();
    decide_about_pump(&project);
    run_guard(&project, &edit_in_session("src/valve/gate.rs", Some("s1")))
        .success()
        .stdout(is_empty())
        .stderr(is_empty());
}

#[test]
fn an_edit_outside_any_dossier_is_allowed_without_output() {
    let outside = tempfile::TempDir::new().expect("a temporary folder");
    assert_cmd::Command::cargo_bin("dossier")
        .expect("the dossier program is built")
        .current_dir(outside.path())
        .env("DOSSIER_NOW", "2026-11-20T10:00:00+01:00")
        .env(
            "DOSSIER_REGISTER",
            outside.path().join(".test").join("projects.toml"),
        )
        .arg("guard")
        .write_stdin(edit_in_session("src/pump/seal.rs", Some("s1")))
        .assert()
        .success()
        .stdout(is_empty())
        .stderr(is_empty());
}

#[test]
fn an_assumption_about_the_code_is_shown_before_the_first_edit_until_it_is_refuted() {
    let project = Project::new();
    project.write("src/model.rs", "// invented\n");
    project.stdout(
        "anna",
        &[
            "assume",
            "The factor in the model is 0.8.",
            "--title",
            "Factor of the model",
            "--reason",
            "It was not measured.",
            "--code",
            "src/model.rs",
        ],
    );
    let shown = "ASM-001 · assumption · Factor of the model\n  The factor in the model is 0.8.\n";
    assert_eq!(
        project.stdout("anna", &["which", "src/model.rs", "--binding"]),
        shown
    );
    run_guard(&project, &edit("src/model.rs"))
        .code(2)
        .stderr(contains(shown));
    run_guard(&project, &edit("src/model.rs")).success();

    project.stdout(
        "anna-claude",
        &[
            "refute",
            "ASM-001",
            "--by",
            "anna, on the rig",
            "--said-by",
            "anna",
        ],
    );
    assert_eq!(
        project.stdout("anna", &["which", "src/model.rs", "--binding"]),
        ""
    );
}
