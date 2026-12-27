//! Helpers that several files of the `status` tests share: the stand-in for todo, the projects
//! and the JSON data of the `status` tests.

#![allow(dead_code)]

use crate::common::Project;
use serde_json::Value;

/// The summary of todo with one milestone (invented). Its counts are the whole project's.
pub const SUMMARY: &str = r#"{"schema":"todo.summary.v1","ok":true,"data":{"milestones":[{"id":"T-130","title":"Context work","priority":"P0","status":"open","progress":{"done":2,"total":5}}],"counts":{"open":3,"claimed":1,"blocked":1,"done":2,"dropped":0,"total":7,"questions":1,"ideas":0}},"warnings":[]}"#;

/// The task list of todo without a milestone (invented, as todo's `list --json` gives it: its
/// tasks have no milestone field): one claimed, one blocked, and seven ready tasks, the first of
/// them of another milestone.
pub const LIST: &str = r#"{"schema":"todo.list.v1","ok":true,"data":{"tasks":[{"id":"T-201","title":"Cut the speedline runs","status":"claimed","owner":"ben-codex","ready":false,"priority":"P0"},{"id":"T-202","title":"Get the mesh from the customer","status":"blocked","owner":null,"ready":false,"priority":"P0"},{"id":"T-209","title":"Tidy the old notes","status":"open","owner":null,"ready":true,"priority":"P2"},{"id":"T-203","title":"Write the status tests","status":"open","owner":null,"ready":true,"priority":"P1"},{"id":"T-204","title":"Write the milestone tests","status":"open","owner":null,"ready":true,"priority":"P1"},{"id":"T-205","title":"Write the cut tests","status":"open","owner":null,"ready":true,"priority":"P1"},{"id":"T-206","title":"Write the JSON tests","status":"open","owner":null,"ready":true,"priority":"P1"},{"id":"T-207","title":"Review the status code","status":"open","owner":null,"ready":true,"priority":"P2"},{"id":"T-208","title":"Update the status help","status":"open","owner":null,"ready":true,"priority":"P2"}]},"warnings":[]}"#;

/// The task list of todo for `list --milestone T-130` (invented): the same tasks as LIST below
/// that milestone, without T-209, which belongs to another one.
pub const LIST_T130: &str = r#"{"schema":"todo.list.v1","ok":true,"data":{"tasks":[{"id":"T-201","title":"Cut the speedline runs","status":"claimed","owner":"ben-codex","ready":false,"priority":"P0"},{"id":"T-202","title":"Get the mesh from the customer","status":"blocked","owner":null,"ready":false,"priority":"P0"},{"id":"T-203","title":"Write the status tests","status":"open","owner":null,"ready":true,"priority":"P1"},{"id":"T-204","title":"Write the milestone tests","status":"open","owner":null,"ready":true,"priority":"P1"},{"id":"T-205","title":"Write the cut tests","status":"open","owner":null,"ready":true,"priority":"P1"},{"id":"T-206","title":"Write the JSON tests","status":"open","owner":null,"ready":true,"priority":"P1"},{"id":"T-207","title":"Review the status code","status":"open","owner":null,"ready":true,"priority":"P2"},{"id":"T-208","title":"Update the status help","status":"open","owner":null,"ready":true,"priority":"P2"}]},"warnings":[]}"#;

/// The open questions of todo (invented): one question.
pub const QUESTIONS: &str = r#"{"schema":"todo.list.v1","ok":true,"data":{"tasks":[{"id":"Q-001","title":"Is the wall function valid here?","status":"open","owner":null,"ready":false,"priority":"P1"}]},"warnings":[]}"#;

/// The stand-in for todo. It answers `--version` with exit 0, and appends the arguments of every
/// other call to calls.txt in the project folder. `list --kind question` gives QUESTIONS,
/// `list --milestone <id>` gives LIST_T130, `list` gives `list` (and exits with `list_exit`), and
/// any other call gives SUMMARY.
pub fn todo_stand_in(list: &str, list_exit: u8) -> (String, String) {
    let windows = [
        "@echo off".to_string(),
        "if \"%~1\"==\"--version\" exit /b 0".to_string(),
        "echo %* >> calls.txt".to_string(),
        "if \"%~1\"==\"list\" if \"%~2\"==\"--kind\" goto question".to_string(),
        "if \"%~1\"==\"list\" if \"%~2\"==\"--milestone\" goto milestone".to_string(),
        "if \"%~1\"==\"list\" goto list".to_string(),
        format!("echo {SUMMARY}"),
        "exit /b 0".to_string(),
        ":question".to_string(),
        format!("echo {QUESTIONS}"),
        "exit /b 0".to_string(),
        ":milestone".to_string(),
        format!("echo {LIST_T130}"),
        "exit /b 0".to_string(),
        ":list".to_string(),
        format!("echo {list}"),
        format!("exit /b {list_exit}"),
    ]
    .join("\r\n")
        + "\r\n";
    let unix = [
        "#!/bin/sh".to_string(),
        "if [ \"$1\" = \"--version\" ]; then exit 0; fi".to_string(),
        "echo \"$@\" >> calls.txt".to_string(),
        "if [ \"$1\" = \"list\" ] && [ \"$2\" = \"--kind\" ]; then".to_string(),
        format!("  printf '%s\\n' '{QUESTIONS}'; exit 0"),
        "fi".to_string(),
        "if [ \"$1\" = \"list\" ] && [ \"$2\" = \"--milestone\" ]; then".to_string(),
        format!("  printf '%s\\n' '{LIST_T130}'; exit 0"),
        "fi".to_string(),
        "if [ \"$1\" = \"list\" ]; then".to_string(),
        format!("  printf '%s\\n' '{list}'; exit {list_exit}"),
        "fi".to_string(),
        format!("printf '%s\\n' '{SUMMARY}'"),
    ]
    .join("\n")
        + "\n";
    (windows, unix)
}

/// Writes the stand-in of `todo_stand_in` into the project.
pub fn with_todo(project: &Project, list: &str, list_exit: u8) {
    let (windows, unix) = todo_stand_in(list, list_exit);
    project.write_stand_in("todo", &windows, &unix);
}

/// Runs `status` (or any command) as `agent` at `now` and returns the standard output.
pub fn out_at(project: &Project, agent: &str, now: &str, args: &[&str]) -> String {
    let stdout = project
        .run_at(agent, now, args)
        .success()
        .get_output()
        .stdout
        .clone();
    String::from_utf8(stdout).expect("the standard output is UTF-8")
}

/// A project with a decision by anna (task T-042) and a draft note by ben, both recorded at the
/// fixed clock of the project (2026-11-20T10:00).
pub fn project_with_entries() -> Project {
    let project = Project::new();
    project
        .run(
            "anna",
            &[
                "decide",
                "Use transient runs for the last three speedline points",
                "--reason",
                "Steady runs converged where rotating stall already shows.",
                "--task",
                "T-042",
            ],
        )
        .success();
    project
        .run(
            "ben",
            &[
                "found",
                "The mass flow still oscillates with half the time step",
                "--later",
            ],
        )
        .success();
    project
}

/// The fixed clock of `common::Project`.
pub const NOW: &str = "2026-11-20T10:00:00+01:00";

/// The data of `status --json` run as anna with the arguments given.
pub fn status_data(project: &Project, args: &[&str]) -> Value {
    let mut all = vec!["status", "--json"];
    all.extend_from_slice(args);
    let stdout = project.stdout("anna", &all);
    let value: Value = serde_json::from_str(stdout.trim()).expect("one JSON object");
    value["data"].clone()
}

/// A project where DEC-001 (task T-042) and the file data/model.sim of T-042 rest on ASM-001, which
/// anna refutes at the fixed clock: the assumption affects T-042 and has no task of its own.
pub fn project_resting_on_a_wrong_assumption() -> Project {
    let project = Project::new();
    project.write("data/model.sim", "model\n");
    project.stdout(
        "anna",
        &["attach", "T-042", "data/model.sim", "--role", "model"],
    );
    project.stdout(
        "anna",
        &[
            "assume",
            "The inlet profile is uniform",
            "--reason",
            "No measured profile was delivered.",
            "--affects",
            "T-042",
        ],
    );
    project.stdout(
        "anna",
        &[
            "decide",
            "Use transient runs for the last three speedline points",
            "--reason",
            "Steady runs converged where rotating stall already shows.",
            "--task",
            "T-042",
        ],
    );
    project
        .command("anna", "2026-11-20T10:00:00+01:00")
        .env("DOSSIER_ANSWERS", "")
        .args([
            "refute",
            "ASM-001",
            "--by",
            "anna, from the rig measurements",
        ])
        .assert()
        .success();
    project
}

/// `status --json` as anna, parsed.
pub fn status_json(project: &Project) -> Value {
    let stdout = project.stdout("anna", &["status", "--json"]);
    serde_json::from_str(stdout.trim()).expect("one JSON object")
}
