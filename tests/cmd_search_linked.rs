//! Runs the built program for the lines after a result of `search`: its linked entries by type,
//! and the `revisit if:` condition of a dead end.
//! Each test runs in its own temporary project folder with the clock fixed; the names and texts
//! are invented.

mod common;
#[path = "support/search.rs"]
mod support;

use common::Project;
use support::result_ids;

/// DEC-001 holds the word `speedline` and is linked (`link`) to the finding FND-001 and to DEC-002.
/// DEC-001 supersedes DEC-002 (`supersede`), so DEC-002 is superseded; it holds no word of the
/// search.
fn decision_with_links(project: &Project) {
    project
        .run(
            "anna",
            &[
                "decide",
                "Use transient runs for the last three speedline points",
                "--reason",
                "Steady runs converged where the transient run already showed stall.",
            ],
        )
        .success();
    project
        .run(
            "anna",
            &[
                "found",
                "Mass flow still oscillated by 0.4 percent at half the time step",
                "--evidence",
                "Runs 12 and 13, monitor plots in results.",
            ],
        )
        .success();
    project
        .run(
            "anna",
            &[
                "decide",
                "Use steady runs for the first three points",
                "--reason",
                "Steady runs converged early in the range.",
            ],
        )
        .success();
    project
        .run("anna", &["link", "DEC-001", "FND-001"])
        .success();
    project
        .run("anna", &["supersede", "DEC-002", "--by", "DEC-001"])
        .success();
    // `supersede` does not link the two; the link is what puts DEC-002 under DEC-001.
    project
        .run("anna", &["link", "DEC-001", "DEC-002"])
        .success();
}

#[test]
fn a_result_is_followed_by_its_linked_entries_and_not_by_a_superseded_one() {
    let project = Project::new();
    decision_with_links(&project);

    // FND-001 holds no search word, so it is not a result of its own; DEC-002 is superseded.
    let stdout = project.stdout("", &["search", "speedline"]);
    assert_eq!(result_ids(&stdout), ["DEC-001"], "{stdout}");
    let expected = "DEC-001  Use transient runs for the last three speedline points  — # DEC-001 · Use transient runs for the last three speedline points\n\
        \x20 linked: FND-001 · Mass flow still oscillated by 0.4 percent at half the time step\n\
        1 match\n";
    assert_eq!(stdout, expected);
}

#[test]
fn full_prints_the_linked_lines_after_the_whole_entry() {
    let project = Project::new();
    decision_with_links(&project);

    let stdout = project.stdout("", &["search", "--full", "speedline"]);
    assert!(
        stdout.ends_with(
            "  linked: FND-001 · Mass flow still oscillated by 0.4 percent at half the time step\n1 match\n"
        ),
        "{stdout}"
    );
}

#[test]
fn json_gives_each_result_its_linked_entries() {
    let project = Project::new();
    decision_with_links(&project);

    let stdout = project.stdout("", &["--json", "search", "speedline"]);
    let value: serde_json::Value = serde_json::from_str(&stdout).expect("one JSON line");
    let expected = serde_json::json!([
        {
            "id": "DEC-001",
            "title": "Use transient runs for the last three speedline points",
            "status": "approved",
            "line": "# DEC-001 · Use transient runs for the last three speedline points",
            "match": "all",
            "place": "project",
            "linked": [
                {
                    "id": "FND-001",
                    "title": "Mass flow still oscillated by 0.4 percent at half the time step",
                    "type": "related",
                },
            ],
            "revisit_if": null,
        },
    ]);
    assert_eq!(value["data"], expected);
}

#[test]
fn a_result_without_links_has_no_linked_line_and_an_empty_list() {
    let project = Project::new();
    project
        .run(
            "anna",
            &[
                "decide",
                "Use transient runs for the last three speedline points",
                "--reason",
                "Steady runs converged where the transient run already showed stall.",
            ],
        )
        .success();

    let text = project.stdout("", &["search", "speedline"]);
    assert!(!text.contains("linked:"), "{text}");
    let json = project.stdout("", &["--json", "search", "speedline"]);
    let value: serde_json::Value = serde_json::from_str(&json).expect("one JSON line");
    assert_eq!(value["data"][0]["linked"], serde_json::json!([]), "{json}");
}

#[test]
fn similar_shows_the_linked_entries_under_each_similar_entry() {
    let project = Project::new();
    project
        .run(
            "anna",
            &[
                "decide",
                "Use transient runs for the last three speedline points",
                "--reason",
                "Steady runs converged where the transient run already showed stall.",
            ],
        )
        .success();
    project
        .run(
            "anna",
            &[
                "decide",
                "Transient runs at high speed",
                "--reason",
                "Steady runs converged early in the range.",
            ],
        )
        .success();
    project
        .run(
            "anna",
            &[
                "found",
                "Mass flow still oscillated by 0.4 percent at half the time step",
                "--evidence",
                "Monitor plots in results.",
            ],
        )
        .success();
    project
        .run("anna", &["link", "DEC-002", "FND-001"])
        .success();

    let stdout = project.stdout("", &["search", "--similar", "DEC-001"]);
    let expected = "DEC-002  Transient runs at high speed  — word match\n\
        \x20 linked: FND-001 · Mass flow still oscillated by 0.4 percent at half the time step\n\
        1 match\n";
    assert_eq!(stdout, expected);
}

#[test]
fn a_dead_end_shows_its_revisit_condition_before_its_linked_line() {
    let project = Project::new();
    project
        .run(
            "anna",
            &[
                "decide",
                "Keep the current mesh for the rig runs",
                "--reason",
                "Finer meshes did not change the outlet pressure.",
            ],
        )
        .success();
    project
        .run(
            "anna",
            &[
                "found",
                "Refining the inlet mesh did not move the outlet pressure",
                "--dead-end",
                "--evidence",
                "Runs 14 and 15, pressure plots in results.",
            ],
        )
        .success();
    project
        .run(
            "anna",
            &[
                "set",
                "FND-001",
                "--field",
                "revisit-if=the mesh is rebuilt",
            ],
        )
        .success();
    project
        .run("anna", &["link", "FND-001", "DEC-001"])
        .success();

    let stdout = project.stdout("", &["search", "inlet"]);
    let expected = "FND-001  Refining the inlet mesh did not move the outlet pressure  — # FND-001 · Refining the inlet mesh did not move the outlet pressure\n\
        \x20 revisit if: the mesh is rebuilt\n\
        \x20 linked: DEC-001 · Keep the current mesh for the rig runs\n\
        1 match\n";
    assert_eq!(stdout, expected);

    let json = project.stdout("", &["--json", "search", "inlet"]);
    let value: serde_json::Value = serde_json::from_str(&json).expect("one JSON line");
    assert_eq!(
        value["data"][0]["revisit_if"], "the mesh is rebuilt",
        "{json}"
    );
    // DEC-001 has no revisit-if field: its result says so with null.
    let json = project.stdout("", &["--json", "search", "rig"]);
    let value: serde_json::Value = serde_json::from_str(&json).expect("one JSON line");
    assert_eq!(value["data"][0]["id"], "DEC-001", "{json}");
    assert_eq!(
        value["data"][0]["revisit_if"],
        serde_json::Value::Null,
        "{json}"
    );
}

#[test]
fn a_contradicting_link_is_shown_before_a_plain_link_and_json_gives_both_types() {
    let project = Project::new();
    project
        .run(
            "anna",
            &[
                "decide",
                "Use transient runs for the last three speedline points",
                "--reason",
                "Steady runs converged where the transient run already showed stall.",
            ],
        )
        .success();
    project
        .run(
            "anna",
            &[
                "found",
                "Mass flow still oscillated by 0.4 percent at half the time step",
                "--evidence",
                "Runs 12 and 13, monitor plots in results.",
            ],
        )
        .success();
    project
        .run(
            "anna",
            &[
                "decide",
                "Use steady runs for the first three points",
                "--reason",
                "Steady runs converged early in the range.",
            ],
        )
        .success();
    project
        .run("anna", &["link", "DEC-001", "FND-001"])
        .success();
    project
        .run(
            "anna",
            &["set", "DEC-001", "--field", "contradicts=DEC-002"],
        )
        .success();

    let stdout = project.stdout("", &["search", "speedline"]);
    let expected = "DEC-001  Use transient runs for the last three speedline points  — # DEC-001 · Use transient runs for the last three speedline points\n\
        \x20 contradicts: DEC-002 · Use steady runs for the first three points\n\
        \x20 linked: FND-001 · Mass flow still oscillated by 0.4 percent at half the time step\n\
        1 match\n";
    assert_eq!(stdout, expected);

    let json = project.stdout("", &["--json", "search", "speedline"]);
    let value: serde_json::Value = serde_json::from_str(&json).expect("one JSON line");
    assert_eq!(
        value["data"][0]["linked"],
        serde_json::json!([
            {
                "id": "DEC-002",
                "title": "Use steady runs for the first three points",
                "type": "contradicts",
            },
            {
                "id": "FND-001",
                "title": "Mass flow still oscillated by 0.4 percent at half the time step",
                "type": "related",
            },
        ]),
        "{json}"
    );
}
