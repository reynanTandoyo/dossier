//! Runs the built program for what a digest covers on the screen of `status`, what would settle
//! an assumption, owed checks and contradictions (R-CTX-16 to R-CTX-19).
//! Each test runs in its own temporary project folder with the clock fixed; the names and texts
//! are invented.

mod common;
#[path = "support/status.rs"]
mod support;

use common::Project;
use serde_json::json;
use support::status_data;

/// A decision of anna for `task` (invented text); `standing` adds `standing: yes`, which keeps it
/// out of any digest (format.md §32).
fn decision_for(project: &Project, title: &str, task: &str, standing: bool) {
    let mut args = vec![
        "add",
        "decision",
        "--title",
        title,
        "--section",
        "Decision=Invented decision text.",
        "--section",
        "Reason=Invented reason.",
        "--task",
        task,
    ];
    if standing {
        args.extend(["--field", "standing=yes"]);
    }
    project.stdout("anna", &args);
}

/// A digest of `agent` for `milestone` whose `tasks` field is `tasks` (invented Summary).
fn digest_for(project: &Project, agent: &str, title: &str, milestone: &str, tasks: &str) {
    let milestone_field = format!("milestone={milestone}");
    let tasks_field = format!("tasks={tasks}");
    project.stdout(
        agent,
        &[
            "add",
            "digest",
            "--title",
            title,
            "--field",
            &milestone_field,
            "--field",
            &tasks_field,
            "--section",
            "Summary=Invented summary of the milestone.",
        ],
    );
}

#[test]
fn a_digest_in_force_replaces_the_decisions_and_findings_it_covers_and_a_standing_decision_stays() {
    let project = Project::new();
    decision_for(
        &project,
        "Use transient runs for the speedline",
        "T-056",
        false,
    );
    decision_for(&project, "Keep the inlet at the rig values", "T-056", true);
    project.stdout(
        "anna",
        &[
            "found",
            "The speedline is flat at the last point",
            "--task",
            "T-057",
        ],
    );
    project.stdout("anna", &["found", "The mesh has no inlet layer"]);
    digest_for(
        &project,
        "anna",
        "Milestone T-056 digests",
        "T-056",
        "T-056, T-057",
    );

    assert_eq!(
        project.stdout("anna", &["status"]),
        "Project P-001\n\
         tasks: todo is not installed\n\
         ## Digests\n\
         DIG-001 · T-056 · Milestone T-056 digests\n\
         2 entries of T-056 are summed up in DIG-001: dossier show DIG-001\n\
         ## Decisions in force\n\
         DEC-002 · Keep the inlet at the rig values (anna, 2026-11-20)\n\
         ## Newest findings\n\
         FND-002 · The mesh has no inlet layer (anna, 2026-11-20)\n\
         ## Unsettled\n\
         nothing waiting\n"
    );
    let data = status_data(&project, &[]);
    assert_eq!(data["digests"], json!(["DIG-001"]));
    assert_eq!(data["decisions"], json!(["DEC-002"]));
    assert_eq!(data["findings"], json!(["FND-002"]));
}

#[test]
fn milestone_lists_only_the_digest_of_that_milestone() {
    let project = Project::new();
    decision_for(
        &project,
        "Use the coarse mesh for the screening",
        "T-040",
        false,
    );
    decision_for(
        &project,
        "Use transient runs for the speedline",
        "T-056",
        false,
    );
    digest_for(
        &project,
        "anna",
        "Milestone T-040 digests",
        "T-040",
        "T-040",
    );
    digest_for(
        &project,
        "anna",
        "Milestone T-056 digests",
        "T-056",
        "T-056, T-057",
    );

    assert_eq!(
        project.stdout("anna", &["status"]),
        "Project P-001\n\
         tasks: todo is not installed\n\
         ## Digests\n\
         DIG-002 · T-056 · Milestone T-056 digests\n\
         1 entry of T-056 is summed up in DIG-002: dossier show DIG-002\n\
         DIG-001 · T-040 · Milestone T-040 digests\n\
         1 entry of T-040 is summed up in DIG-001: dossier show DIG-001\n\
         ## Decisions in force\n\
         none\n\
         ## Newest findings\n\
         none\n\
         ## Unsettled\n\
         nothing waiting\n"
    );
    assert_eq!(
        project.stdout("anna", &["status", "--milestone", "t-056"]),
        "Project P-001\n\
         tasks: todo is not installed\n\
         ## Digests\n\
         DIG-002 · T-056 · Milestone T-056 digests\n\
         1 entry of T-056 is summed up in DIG-002: dossier show DIG-002\n\
         ## Decisions in force\n\
         none\n\
         ## Newest findings\n\
         none\n\
         ## Unsettled\n\
         nothing waiting\n"
    );
    assert_eq!(
        status_data(&project, &["--milestone", "T-056"])["digests"],
        json!(["DIG-002"])
    );
}

#[test]
fn a_draft_digest_is_not_listed_and_covers_nothing() {
    let project = Project::new();
    decision_for(
        &project,
        "Use transient runs for the speedline",
        "T-056",
        false,
    );
    digest_for(
        &project,
        "ben-codex",
        "Milestone T-056 digests",
        "T-056",
        "T-056",
    );

    assert_eq!(
        project.stdout("anna", &["status"]),
        "Project P-001\n\
         tasks: todo is not installed\n\
         ## Decisions in force\n\
         DEC-001 · Use transient runs for the speedline (anna, 2026-11-20)\n\
         ## Newest findings\n\
         none\n\
         ## Unsettled\n\
         1 draft waiting\n"
    );
    let data = status_data(&project, &[]);
    assert_eq!(data["digests"], json!([]));
    assert_eq!(data["decisions"], json!(["DEC-001"]));
}

/// A lesson by anna (LES-001) whose check is owed: `check` names an invented test and
/// `check-state` is `owed`.
fn owed_lesson(project: &Project) {
    project.stdout(
        "anna",
        &[
            "learn",
            "The pump seal leaks above four bar",
            "--valid-for",
            "The invented test rig with water at 20 C",
            "--evidence",
            "Invented rig report of March",
            "--confidence",
            "measured",
        ],
    );
    project.stdout(
        "anna",
        &[
            "set",
            "LES-001",
            "--field",
            "check=tests/pump.rs::seal",
            "--field",
            "check-state=owed",
        ],
    );
}

/// Two decisions by anna, DEC-001 and DEC-002 (invented titles), with DEC-001 naming DEC-002 in
/// `contradicts`.
fn contradicting_decisions(project: &Project) {
    project.stdout(
        "anna",
        &[
            "decide",
            "Use the transient runs",
            "--reason",
            "Steady runs converged where rotating stall already shows.",
        ],
    );
    project.stdout(
        "anna",
        &[
            "decide",
            "Keep the mesh coarse near the hub",
            "--reason",
            "The hub flow is steady there.",
        ],
    );
    project.stdout(
        "anna",
        &["set", "DEC-001", "--field", "contradicts=DEC-002"],
    );
}

#[test]
fn an_open_assumption_shows_what_settles_it_and_one_that_names_nothing_is_counted() {
    let project = Project::new();
    project.stdout(
        "anna",
        &[
            "assume",
            "The wall function is valid",
            "--reason",
            "It was used in the last project.",
        ],
    );
    project.stdout(
        "ben",
        &[
            "assume",
            "The inlet profile is uniform",
            "--reason",
            "No measured profile was delivered.",
        ],
    );
    project.stdout(
        "anna",
        &[
            "set",
            "ASM-001",
            "--field",
            "settle-by=the rig test in March",
        ],
    );

    let stdout = project.stdout("anna", &["status"]);
    assert!(
        stdout.contains(
            "## Open assumptions\n\
             ASM-001 · The wall function is valid — settle by: the rig test in March\n\
             ASM-002 · The inlet profile is uniform\n"
        ),
        "{stdout}"
    );
    assert!(
        stdout.ends_with(
            "## Unsettled\n\
             2 open assumptions\n\
             1 open assumption names nothing that would settle it\n"
        ),
        "{stdout}"
    );
}

#[test]
fn a_lesson_whose_check_is_owed_is_counted_until_the_check_is_checked() {
    let project = Project::new();
    owed_lesson(&project);

    let stdout = project.stdout("anna", &["status"]);
    assert!(
        stdout.ends_with(
            "## Unsettled\n\
             1 lesson owes a check: dossier list --kind lesson --where check-state=owed\n"
        ),
        "{stdout}"
    );

    project.stdout(
        "anna",
        &["set", "LES-001", "--field", "check-state=checked"],
    );
    let stdout = project.stdout("anna", &["status"]);
    assert!(
        stdout.ends_with("## Unsettled\nnothing waiting\n"),
        "{stdout}"
    );
}

#[test]
fn two_approved_entries_that_contradict_each_other_are_listed_until_one_is_retired() {
    let project = Project::new();
    contradicting_decisions(&project);

    let stdout = project.stdout("anna", &["status"]);
    assert!(
        stdout.ends_with("## Unsettled\nDEC-001 and DEC-002 contradict each other\n"),
        "{stdout}"
    );

    project.stdout(
        "anna",
        &[
            "retire",
            "DEC-002",
            "--reason",
            "The hub flow was measured.",
        ],
    );
    let stdout = project.stdout("anna", &["status"]);
    assert!(
        stdout.ends_with("## Unsettled\nnothing waiting\n"),
        "{stdout}"
    );
}

#[test]
fn json_gives_the_settle_count_the_owed_checks_and_the_contradicting_pairs() {
    let project = Project::new();
    project.stdout(
        "anna",
        &[
            "assume",
            "The inlet profile is uniform",
            "--reason",
            "No measured profile was delivered.",
        ],
    );
    owed_lesson(&project);
    contradicting_decisions(&project);

    let data = status_data(&project, &[]);
    assert_eq!(data["unsettled"]["open_assumptions"], json!(1));
    assert_eq!(data["unsettled"]["assumptions_without_settle_by"], json!(1));
    assert_eq!(data["unsettled"]["lessons_owing_a_check"], json!(1));
    assert_eq!(
        data["unsettled"]["contradictions"],
        json!([["DEC-001", "DEC-002"]])
    );
}
