//! Runs the built program for the screen of `status`: the project's tags and tasks from todo (or
//! one line without it), who works on what, what is next, the cuts, `--milestone` and the JSON
//! data (R-CTX-16).
//! Each test runs in its own temporary project folder with the clock fixed; the names and texts
//! are invented.

mod common;
#[path = "support/status.rs"]
mod support;

use common::Project;
use predicates::str::contains;
use serde_json::Value;
use support::{LIST, NOW, project_with_entries, with_todo};

/// The answer of todo when the task list cannot be read (invented).
const REFUSED: &str = r#"{"schema":"todo.list.v1","ok":false,"error":{"code":"REFUSED","message":"no TODO.md in this folder"},"warnings":[]}"#;

/// The arguments of each call the stand-in got, one line per call, from calls.txt. The batch
/// file's `echo` leaves a space at the end of each line, so the ends are trimmed.
fn todo_calls(project: &Project) -> Vec<String> {
    project
        .read("calls.txt")
        .lines()
        .map(|line| line.trim_end().to_string())
        .collect()
}

#[test]
fn without_todo_the_screen_has_the_todo_line_a_decision_and_the_drafts_count() {
    let project = project_with_entries();
    let stdout = project.stdout("anna", &["status"]);
    assert_eq!(
        stdout,
        "Project P-001\n\
         tasks: todo is not installed\n\
         ## Decisions in force\n\
         DEC-001 · Use transient runs for the last three speedline points (anna, 2026-11-20)\n\
         ## Newest findings\n\
         none\n\
         ## Unsettled\n\
         1 draft waiting\n"
    );
}

#[test]
fn with_a_stand_in_todo_the_screen_shows_the_tasks_who_works_on_what_what_waits_and_what_is_next() {
    let project = project_with_entries();
    with_todo(&project, LIST, 0);
    let stdout = project.stdout("anna", &["status"]);
    assert_eq!(
        stdout,
        "Project P-001\n\
         ## Tasks\n\
         T-130 · Context work · 2/5 done\n\
         open 3, claimed 1, blocked 1, done 2\n\
         ## Working now\n\
         T-201 · Cut the speedline runs (ben-codex)\n\
         ## Waiting\n\
         T-202 · Get the mesh from the customer (blocked)\n\
         Q-001 · Is the wall function valid here? (question)\n\
         ## Decisions in force\n\
         DEC-001 · Use transient runs for the last three speedline points (anna, 2026-11-20)\n\
         ## Newest findings\n\
         none\n\
         ## Unsettled\n\
         1 draft waiting\n\
         ## Next\n\
         T-209 · Tidy the old notes\n\
         T-203 · Write the status tests\n\
         T-204 · Write the milestone tests\n\
         T-205 · Write the cut tests\n\
         T-206 · Write the JSON tests\n"
    );
}

#[test]
fn the_tags_line_names_the_kinds_that_have_values_and_leaves_out_the_rest() {
    let project = Project::new();
    let settings = project
        .read("DOSSIER/dossier.toml")
        .replace("machine = []", "machine = [\"test rig\"]")
        .replace("software = []", "software = [\"Solver Z\", \"Mesher Y\"]");
    project.write("DOSSIER/dossier.toml", &settings);
    let stdout = project.stdout("anna", &["status"]);
    assert_eq!(
        stdout,
        "Project P-001\n\
         tags: machine test rig; software Solver Z, Mesher Y\n\
         tasks: todo is not installed\n\
         ## Decisions in force\n\
         none\n\
         ## Newest findings\n\
         none\n\
         ## Unsettled\n\
         nothing waiting\n"
    );
}

#[test]
fn a_failed_task_list_call_leaves_its_parts_out_and_the_questions_still_show() {
    let project = Project::new();
    with_todo(&project, REFUSED, 1);
    let stdout = project.stdout("anna", &["status"]);
    assert_eq!(
        stdout,
        "Project P-001\n\
         ## Tasks\n\
         T-130 · Context work · 2/5 done\n\
         open 3, claimed 1, blocked 1, done 2\n\
         ## Waiting\n\
         Q-001 · Is the wall function valid here? (question)\n\
         ## Decisions in force\n\
         none\n\
         ## Newest findings\n\
         none\n\
         ## Unsettled\n\
         nothing waiting\n"
    );
}

#[test]
fn milestone_limits_the_task_parts_to_the_tasks_of_that_milestone() {
    let project = Project::new();
    with_todo(&project, LIST, 0);
    let stdout = project.stdout("anna", &["status", "--milestone", "T-130"]);
    assert_eq!(
        stdout,
        "Project P-001\n\
         ## Tasks\n\
         T-130 · Context work · 2/5 done\n\
         ## Working now\n\
         T-201 · Cut the speedline runs (ben-codex)\n\
         ## Waiting\n\
         T-202 · Get the mesh from the customer (blocked)\n\
         Q-001 · Is the wall function valid here? (question)\n\
         ## Decisions in force\n\
         none\n\
         ## Newest findings\n\
         none\n\
         ## Unsettled\n\
         nothing waiting\n\
         ## Next\n\
         T-203 · Write the status tests\n\
         T-204 · Write the milestone tests\n\
         T-205 · Write the cut tests\n\
         T-206 · Write the JSON tests\n\
         T-207 · Review the status code\n"
    );
}

#[test]
fn the_task_parts_are_cut_to_the_lines_of_the_settings() {
    let project = Project::new();
    with_todo(&project, LIST, 0);
    let settings = project
        .read("DOSSIER/dossier.toml")
        .replace("status_lines = 60", "status_lines = 18");
    project.write("DOSSIER/dossier.toml", &settings);
    let stdout = project.stdout("anna", &["status"]);
    assert_eq!(
        stdout,
        "Project P-001\n\
         ## Tasks\n\
         T-130 · Context work · 2/5 done\n\
         open 3, claimed 1, blocked 1, done 2\n\
         ## Working now\n\
         T-201 · Cut the speedline runs (ben-codex)\n\
         ## Waiting\n\
         T-202 · Get the mesh from the customer (blocked)\n\
         1 more: todo list\n\
         ## Decisions in force\n\
         none\n\
         ## Newest findings\n\
         none\n\
         ## Unsettled\n\
         nothing waiting\n\
         ## Next\n\
         T-209 · Tidy the old notes\n\
         4 more: todo list\n"
    );
    assert_eq!(stdout.lines().count(), 18);
}

#[test]
fn milestone_keeps_only_the_entries_of_that_task() {
    let project = Project::new();
    project
        .run(
            "anna",
            &[
                "decide",
                "Keep the rig",
                "--reason",
                "It is calibrated.",
                "--task",
                "T-042",
            ],
        )
        .success();
    project
        .run(
            "anna",
            &[
                "decide",
                "Use another rule",
                "--reason",
                "It is simpler.",
                "--task",
                "T-043",
            ],
        )
        .success();
    let stdout = project.stdout("anna", &["status", "--milestone", "t-042"]);
    assert!(
        stdout.contains("DEC-001 · Keep the rig (anna, 2026-11-20)\n"),
        "{stdout}"
    );
    assert!(!stdout.contains("DEC-002"), "{stdout}");
    assert!(
        !stdout.contains("open "),
        "the counts are for the whole project: {stdout}"
    );
}

#[test]
fn the_screen_is_cut_to_the_lines_of_the_settings_and_says_what_is_left_out() {
    let project = Project::new();
    for number in 1..=3 {
        let title = format!("Decision number {number}");
        project
            .run("anna", &["decide", title.as_str(), "--reason", "A reason."])
            .success();
    }
    let settings = project
        .read("DOSSIER/dossier.toml")
        .replace("status_lines = 60", "status_lines = 9");
    project.write("DOSSIER/dossier.toml", &settings);

    let stdout = project.stdout("anna", &["status"]);
    assert_eq!(
        stdout,
        "Project P-001\n\
         tasks: todo is not installed\n\
         ## Decisions in force\n\
         DEC-003 · Decision number 3 (anna, 2026-11-20)\n\
         2 more: dossier list\n\
         ## Newest findings\n\
         none\n\
         ## Unsettled\n\
         nothing waiting\n"
    );
    assert_eq!(stdout.lines().count(), 9);
}

#[test]
fn json_returns_the_same_parts_as_data() {
    let project = project_with_entries();
    let stdout = project.stdout("anna", &["status", "--json"]);
    let value: Value = serde_json::from_str(stdout.trim()).expect("one JSON object");
    assert_eq!(value["schema"], "dossier.status.v1");
    assert_eq!(value["ok"], true);
    assert_eq!(value["data"]["code"], "P-001");
    assert_eq!(value["data"]["tasks"], Value::Null);
    assert_eq!(value["data"]["working"], Value::Null);
    assert_eq!(value["data"]["waiting"], Value::Null);
    assert_eq!(value["data"]["next"], Value::Null);
    assert_eq!(value["data"]["decisions"], serde_json::json!(["DEC-001"]));
    assert_eq!(value["data"]["investigations"], serde_json::json!([]));
    assert_eq!(value["data"]["findings"], serde_json::json!([]));
    assert_eq!(
        value["data"]["unsettled"],
        serde_json::json!({
            "drafts": 1,
            "open_assumptions": 0,
            "assumptions_without_settle_by": 0,
            "changed_lessons": 0,
            "lessons_owing_a_check": 0,
            "contradictions": []
        })
    );
}

#[test]
fn json_gives_working_waiting_and_next_as_task_ids() {
    let project = project_with_entries();
    with_todo(&project, LIST, 0);
    let stdout = project.stdout("anna", &["status", "--json"]);
    let value: Value = serde_json::from_str(stdout.trim()).expect("one JSON object");
    assert_eq!(value["data"]["tasks"]["counts"]["claimed"], 1);
    assert_eq!(value["data"]["working"], serde_json::json!(["T-201"]));
    assert_eq!(
        value["data"]["waiting"],
        serde_json::json!(["T-202", "Q-001"])
    );
    assert_eq!(
        value["data"]["next"],
        serde_json::json!(["T-209", "T-203", "T-204", "T-205", "T-206"])
    );
}

#[test]
fn without_a_milestone_todo_is_asked_for_the_whole_list_and_the_questions() {
    let project = Project::new();
    with_todo(&project, LIST, 0);
    project.stdout("anna", &["status"]);
    let calls = todo_calls(&project);
    assert!(calls.iter().any(|call| call == "list --json"), "{calls:?}");
    assert!(
        calls
            .iter()
            .any(|call| call == "list --kind question --json"),
        "{calls:?}"
    );
}

#[test]
fn with_a_milestone_todo_is_asked_for_its_list_and_its_questions() {
    let project = Project::new();
    with_todo(&project, LIST, 0);
    project.stdout("anna", &["status", "--milestone", "t-130"]);
    let calls = todo_calls(&project);
    assert!(
        calls
            .iter()
            .any(|call| call == "list --milestone T-130 --json"),
        "{calls:?}"
    );
    assert!(
        calls
            .iter()
            .any(|call| call == "list --kind question --milestone T-130 --json"),
        "{calls:?}"
    );
}

/// Runs `status` as anna with SSH_CONNECTION set to `value`, as an ssh session sets it, and
/// returns the standard output.
fn status_over_ssh(project: &Project, value: &str, args: &[&str]) -> String {
    let stdout = project
        .command("anna", "2026-11-20T10:00:00+01:00")
        .env("SSH_CONNECTION", value)
        .args(args)
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    String::from_utf8(stdout).expect("the standard output is UTF-8")
}

#[test]
fn over_ssh_the_first_line_names_the_project_folder_on_the_server() {
    let project = Project::new();
    let root = project.root().display().to_string();
    let expected = format!("Project P-001 on the server in {root}");
    let session = "192.0.2.10 50722 192.0.2.20 22";

    let screen = status_over_ssh(&project, session, &["status"]);
    assert_eq!(screen.lines().next(), Some(expected.as_str()), "{screen}");

    let since = status_over_ssh(&project, session, &["status", "--since", "2026-11-01"]);
    assert_eq!(since.lines().next(), Some(expected.as_str()), "{since}");

    // An empty SSH_CONNECTION is not a server session.
    let local = status_over_ssh(&project, "", &["status"]);
    assert_eq!(local.lines().next(), Some("Project P-001"), "{local}");
}

#[test]
fn a_values_file_that_cannot_be_read_is_a_warning_and_the_rest_of_the_screen_shows() {
    let project = project_with_entries();
    project.write(
        "DOSSIER/values.md",
        "<!-- dossier-format: 2 -->\n# Values of P-001\n",
    );
    project
        .command("anna", NOW)
        .arg("status")
        .assert()
        .success()
        .stderr(contains("warning: values.md"))
        .stdout(contains("## Decisions in force\nDEC-001 ·"));
}
