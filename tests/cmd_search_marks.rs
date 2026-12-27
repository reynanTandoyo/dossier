//! Runs the built program for the marks of a result of `search`: changed after approval, due for
//! review, and the state of an investigation.
//! Each test runs in its own temporary project folder with the clock fixed; the names and texts
//! are invented.

mod common;
#[path = "support/search.rs"]
mod support;

use common::Project;
use std::fs;
use support::LATER;

#[test]
fn an_approved_lesson_changed_by_hand_is_marked() {
    let project = Project::new();
    project
        .run(
            "anna",
            &[
                "learn",
                "Steady runs overpredict the stall margin",
                "--valid-for",
                "Transonic front stages",
                "--evidence",
                "Report section 4.2",
                "--confidence",
                "measured",
            ],
        )
        .success();

    let heading = "LES-001  Steady runs overpredict the stall margin  — \
        # LES-001 · Steady runs overpredict the stall margin";
    assert_eq!(
        project.stdout("", &["search", "stall"]),
        format!("{heading}\n1 match\n")
    );

    let path = project.entry_file("LES-001");
    let mut text = fs::read_to_string(&path).expect("the lesson file");
    text.push_str("\nChecked again by hand.\n");
    fs::write(&path, text).expect("the lesson file is changed");

    let marked = "LES-001  [changed after approval] Steady runs overpredict the stall margin  — \
        # LES-001 · Steady runs overpredict the stall margin\n\
        1 match\n";
    assert_eq!(project.stdout("", &["search", "stall"]), marked);
}

#[test]
fn a_review_date_before_the_day_of_the_run_marks_the_result_as_due() {
    let project = Project::new();
    project
        .run("anna", &["found", "Stall seen at the lowest mass flow"])
        .success();
    project
        .run("anna", &["set", "FND-001", "--field", "review=2026-11-20"])
        .success();

    // On the day of the review date the entry is not yet due.
    let plain = "FND-001  Stall seen at the lowest mass flow  — \
        # FND-001 · Stall seen at the lowest mass flow\n\
        1 match\n";
    assert_eq!(project.stdout("", &["search", "stall"]), plain);

    // The next day it is.
    project
        .run_at("", LATER, &["search", "stall"])
        .success()
        .stdout(
            "FND-001  [due for review] Stall seen at the lowest mass flow  — \
        # FND-001 · Stall seen at the lowest mass flow\n\
        1 match\n",
        );
}

#[test]
fn the_marks_of_a_result_come_in_the_order_show_gives_them() {
    let project = Project::new();
    project.write(
        "DOSSIER/findings/FND-001-stall-marks.md",
        "<!-- dossier-format: 1 -->\n# FND-001 · Stall seen in the rig\n\n- kind: finding\n- status: approved\n- created: 2026-11-10T09:00:00+01:00\n- author: anna\n- review: 2026-11-19\n- imported: yes\n- rests-on: ASM-001\n\n## Observation\n\nAn invented observation.\n",
    );
    project.write(
        "DOSSIER/findings/FND-002-stall-draft.md",
        "<!-- dossier-format: 1 -->\n# FND-002 · Stall draft\n\n- kind: finding\n- status: draft\n- created: 2026-11-10T09:00:00+01:00\n- author: anna\n- imported: yes\n\n## Observation\n\nAn invented observation.\n",
    );

    assert_eq!(
        project.stdout("", &["search", "stall", "--drafts"]),
        "FND-001  [due for review] [imported] [rests on ASM-001] Stall seen in the rig  — # FND-001 · Stall seen in the rig\nFND-002  [draft] [imported] Stall draft  — # FND-002 · Stall draft\n2 matches\n"
    );
}

#[test]
fn an_approved_how_to_changed_by_hand_is_marked_in_search() {
    let project = Project::new();
    project
        .run(
            "anna",
            &[
                "add",
                "howto",
                "--title",
                "Export the rig mesh",
                "--field",
                "software=MeshTool 2.4",
                "--section",
                "Purpose=Export the mesh of an invented test rig.",
                "--section",
                "Steps=Open the invented rig file, then export the mesh.",
            ],
        )
        .success();
    assert_eq!(
        project.stdout("", &["search", "mesh"]),
        "HOW-001  Export the rig mesh  — # HOW-001 · Export the rig mesh\n1 match\n"
    );

    let howto = project.entry_file("HOW-001");
    let text = fs::read_to_string(&howto).expect("the how-to file");
    let changed = text.replace("export the mesh.\n", "export the mesh twice.\n");
    assert_ne!(changed, text, "the steps are in the file");
    fs::write(&howto, changed).expect("the how-to is changed by hand");

    assert_eq!(
        project.stdout("", &["search", "mesh"]),
        "HOW-001  [changed after approval] Export the rig mesh  — # HOW-001 · Export the rig mesh\n1 match\n"
    );
}

#[test]
fn a_tool_whose_script_changed_since_approval_is_marked_in_search() {
    let project = Project::new();
    project.write("scripts/count.py", "print('invented count')\n");
    let checksum = dossier::filesum::checksum(&project.root().join("scripts/count.py"))
        .expect("the checksum of the script");
    let recorded = format!("checksum={checksum}");
    project
        .run(
            "anna",
            &[
                "add",
                "tool",
                "--title",
                "Count solver warnings",
                "--field",
                "type=script",
                "--field",
                "location=scripts/count.py",
                "--field",
                &recorded,
                "--section",
                "Purpose=Counts the warnings in an invented solver log.",
            ],
        )
        .success();
    assert_eq!(
        project.stdout("", &["search", "warnings"]),
        "TOOL-001  Count solver warnings  — # TOOL-001 · Count solver warnings\n1 match\n"
    );

    project.write(
        "scripts/count.py",
        "print('invented count, edited by hand')\n",
    );
    assert_eq!(
        project.stdout("", &["search", "warnings"]),
        "TOOL-001  [file changed since approval] Count solver warnings  — # TOOL-001 · Count solver warnings\n1 match\n"
    );
}

/// The problem of the investigations that the state-mark tests open with `problem`.
const PROBLEM: &str = "The density residual grows from iteration 40 on.";

#[test]
fn an_investigation_is_marked_open_and_then_solved() {
    let project = Project::new();
    project.run("anna", &["problem", PROBLEM]).success();

    let open = "INV-001  [open] The density residual grows from iteration 40 on.  — \
        # INV-001 · The density residual grows from iteration 40 on.\n\
        1 match\n";
    assert_eq!(project.stdout("", &["search", "residual"]), open);

    project
        .run(
            "anna",
            &["solved", "INV-001", "The outlet flux had the wrong sign"],
        )
        .success();

    let solved = "INV-001  [solved] The density residual grows from iteration 40 on.  — \
        # INV-001 · The density residual grows from iteration 40 on.\n\
        1 match\n";
    assert_eq!(project.stdout("", &["search", "residual"]), solved);
}

#[test]
fn an_investigation_given_up_is_marked_given_up() {
    let project = Project::new();
    project.run("anna", &["problem", PROBLEM]).success();
    project
        .run(
            "anna",
            &[
                "gave-up",
                "INV-001",
                "--reason",
                "The rig is booked for another test.",
            ],
        )
        .success();

    let given_up = "INV-001  [given up] The density residual grows from iteration 40 on.  — \
        # INV-001 · The density residual grows from iteration 40 on.\n\
        1 match\n";
    assert_eq!(project.stdout("", &["search", "residual"]), given_up);
}

#[test]
fn an_assumption_with_its_own_state_gets_no_investigation_mark() {
    let project = Project::new();
    project
        .run(
            "anna",
            &[
                "assume",
                "Seal leakage is negligible",
                "--reason",
                "The bearing housing is sealed",
            ],
        )
        .success();

    assert_eq!(
        project.stdout("", &["search", "leakage"]),
        "ASM-001  Seal leakage is negligible  — # ASM-001 · Seal leakage is negligible\n1 match\n"
    );
}
