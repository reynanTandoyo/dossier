//! Runs the built program for the open investigations in `brief` with their attempts and their
//! place in the cut (R-INV-5), and what would settle an open assumption.
//! Each test runs in its own temporary project folder with the clock fixed; the names and texts
//! are invented.

mod common;
#[path = "support/brief.rs"]
mod support;

use common::Project;
use support::{batch, brief, project_with_entries};

/// Opens an investigation as anna with the title `title`; its problem is invented.
fn open_investigation(project: &Project, title: &str) {
    batch(project, "anna", [problem(title)]);
}

/// The command that opens the investigation of `open_investigation`.
fn problem(title: &str) -> Vec<String> {
    let text = "The density residual grows after 40 iterations.";
    ["problem", text, "--title", title]
        .map(str::to_string)
        .to_vec()
}

/// Records one attempt of the investigation `id` as anna: the hypothesis `text` and a verdict flag.
fn try_it(project: &Project, id: &str, text: &str, verdict: &str) {
    project.run("anna", &["tried", id, text, verdict]).success();
}

#[test]
fn an_open_investigation_is_listed_with_its_attempts_and_its_last_one() {
    let project = Project::new();
    open_investigation(&project, "Residual blows up");
    try_it(
        &project,
        "INV-001",
        "The CFL number is too high",
        "--failed",
    );
    try_it(
        &project,
        "INV-001",
        "The mesh is too coarse at the leading edge",
        "--failed",
    );

    let text = brief(&project, &[], None);

    assert_eq!(
        text.lines().collect::<Vec<&str>>(),
        vec![
            "Project P-001",
            "## Open investigations",
            "INV-001 · Residual blows up — 2 attempts, last: 2. failed: The mesh is too coarse at the leading edge",
        ],
        "{text}"
    );
}

#[test]
fn a_solved_or_given_up_investigation_is_left_out_and_one_without_an_attempt_says_so() {
    let project = Project::new();
    open_investigation(&project, "Solved one");
    try_it(
        &project,
        "INV-001",
        "The flux has the wrong sign",
        "--worked",
    );
    project
        .run(
            "anna",
            &["solved", "INV-001", "The outlet flux had the wrong sign."],
        )
        .success();
    open_investigation(&project, "Given up one");
    project
        .run(
            "anna",
            &["gave-up", "INV-002", "--reason", "No data to test it with."],
        )
        .success();
    open_investigation(&project, "Open one");

    let text = brief(&project, &[], None);

    assert_eq!(
        text.lines().collect::<Vec<&str>>(),
        vec![
            "Project P-001",
            "## Open investigations",
            "INV-003 · Open one — no attempt yet",
        ],
        "{text}"
    );
}

#[test]
fn the_open_investigations_come_after_the_open_assumptions_and_before_the_findings() {
    let project = project_with_entries();
    open_investigation(&project, "Residual blows up");

    let text = brief(&project, &[], None);

    let position = |heading: &str| {
        text.lines()
            .position(|line| line == heading)
            .unwrap_or_else(|| panic!("no {heading} in:\n{text}"))
    };
    assert!(
        position("## Open assumptions") < position("## Open investigations"),
        "{text}"
    );
    assert!(
        position("## Open investigations") < position("## Findings"),
        "{text}"
    );
}

#[test]
fn the_json_data_names_the_open_investigations_only() {
    let project = Project::new();
    open_investigation(&project, "Residual blows up");
    try_it(
        &project,
        "INV-001",
        "The CFL number is too high",
        "--failed",
    );
    open_investigation(&project, "Solved one");
    project
        .run(
            "anna",
            &["solved", "INV-002", "The flux had the wrong sign."],
        )
        .success();

    let text = brief(&project, &["--json"], None);

    let envelope: serde_json::Value = serde_json::from_str(text.trim()).expect("one JSON line");
    assert_eq!(
        envelope["data"]["investigations"],
        serde_json::json!(["INV-001"]),
        "{text}"
    );
}

#[test]
fn a_brief_without_open_investigations_has_no_such_heading() {
    let project = project_with_entries();

    let text = brief(&project, &[], None);
    assert!(!text.contains("## Open investigations"), "{text}");

    let envelope: serde_json::Value =
        serde_json::from_str(brief(&project, &["--json"], None).trim()).expect("one JSON line");
    assert_eq!(
        envelope["data"]["investigations"],
        serde_json::json!([]),
        "{envelope}"
    );
}

#[test]
fn open_investigations_are_cut_before_the_proposals_and_the_cut_is_said() {
    let project = Project::new();
    let titles = (1..=60).map(|number| format!("Investigation {number}"));
    batch(&project, "anna", titles.map(|title| problem(&title)));
    project
        .run(
            "ben-codex",
            &[
                "propose",
                "Mesh the blades with 1 mm cells.",
                "--reason",
                "The tip gap needs fine cells.",
                "--title",
                "Blade mesh size",
            ],
        )
        .success();

    let text = brief(&project, &[], None);

    // 60 investigations and 1 proposal make 64 lines with the project line and the two headings.
    // Five investigations are cut, the oldest, and the left-out line takes the place of one of them.
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 60, "{text}");
    assert_eq!(
        lines.last(),
        Some(&"5 entries left out: dossier list"),
        "{text}"
    );
    assert!(lines.contains(&"DEC-001 · Blade mesh size (ben)"), "{text}");
    assert!(
        lines.contains(&"INV-060 · Investigation 60 — no attempt yet"),
        "{text}"
    );
    assert!(
        lines.contains(&"INV-006 · Investigation 6 — no attempt yet"),
        "{text}"
    );
    assert!(!text.contains("INV-005 ·"), "{text}");
}

/// Sets the settle-by field of the entry `id` as anna.
fn set_settle_by(project: &Project, id: &str, text: &str) {
    let field = format!("settle-by={text}");
    project
        .run("anna", &["set", id, "--field", field.as_str()])
        .success();
}

#[test]
fn an_open_assumption_with_settle_by_says_what_would_settle_it() {
    let project = Project::new();
    project
        .run(
            "anna",
            &[
                "assume",
                "The inlet profile is uniform.",
                "--reason",
                "No measured profile was delivered.",
                "--title",
                "Uniform inlet profile",
            ],
        )
        .success();
    set_settle_by(&project, "ASM-001", "the rig test in March");

    let text = brief(&project, &[], None);

    assert!(
        text.lines().any(
            |line| line == "ASM-001 · Uniform inlet profile — settle by: the rig test in March"
        ),
        "{text}"
    );
}

#[test]
fn an_open_assumption_without_settle_by_is_printed_as_before() {
    let project = Project::new();
    project
        .run(
            "anna",
            &[
                "assume",
                "The inlet profile is uniform.",
                "--reason",
                "No measured profile was delivered.",
                "--title",
                "Uniform inlet profile",
            ],
        )
        .success();

    let text = brief(&project, &[], None);

    assert!(
        text.lines()
            .any(|line| line == "ASM-001 · Uniform inlet profile"),
        "{text}"
    );
    assert!(!text.contains("settle by"), "{text}");
}
