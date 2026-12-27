//! Runs the built program for `used`: one run is recorded as a usage record and its files are
//! attached to the task's file list, the model and each output with its role; a file attached
//! already is described again.
//! Each test runs in its own temporary project folder with the clock fixed; the names and texts
//! are invented.

mod common;
#[path = "support/used.rs"]
mod support;

use common::Project;
use dossier::blockfile::BlockFile;
use dossier::entry::{Kind, Status};
use dossier::hash::sha256_hex;
use support::{MODEL, RESULT, WHEN, entry_of, journal_of, list_journal, write_files};

const RESULT_LATER: &str = "time;value\n0;3\n";

/// The checksum of some text, as the list and the record keep it (format.md §18).
fn checksum_of(text: &str) -> String {
    format!("sha256:{}", sha256_hex(text.as_bytes()))
}

/// The file list of task T-001, parsed. Panics when the list does not exist.
fn list_of(project: &Project) -> BlockFile {
    BlockFile::parse(&project.read("DOSSIER/files/T-001.md")).expect("the file list parses")
}

#[test]
fn a_run_records_a_usage_record_and_attaches_the_model_and_the_output() {
    let project = Project::new();
    write_files(&project);

    let out = project.stdout(
        "anna",
        &[
            "used",
            "ExampleSolver",
            "--version",
            "2406",
            "--task",
            "T-001",
            "--model",
            "sim/m.sim",
            "--param",
            "p=1",
            "--output",
            "out.csv",
        ],
    );
    assert_eq!(out.trim_end(), "USE-001: run recorded");

    let entry = entry_of(&project, "USE-001");
    assert_eq!(entry.kind(), Some(Kind::Usage));
    assert_eq!(entry.status(), Some(Status::Approved));
    assert_eq!(entry.title(), "ExampleSolver 2406 run for T-001");
    assert_eq!(entry.field("author").as_deref(), Some("anna"));
    assert_eq!(entry.field("via"), None);
    assert_eq!(entry.field("software").as_deref(), Some("ExampleSolver"));
    assert_eq!(entry.field("version").as_deref(), Some("2406"));
    assert_eq!(entry.field("task").as_deref(), Some("T-001"));
    assert_eq!(entry.field("model").as_deref(), Some("sim/m.sim"));
    assert_eq!(entry.field("model-checksum"), Some(checksum_of(MODEL)));
    assert_eq!(entry.field("howto"), None);
    assert_eq!(entry.section("Parameters").as_deref(), Some("p = 1"));
    assert_eq!(entry.section("Outputs").as_deref(), Some("out.csv"));
    assert_eq!(entry.section("Deviations"), None);
    assert_eq!(
        entry.history(),
        vec![
            format!("{WHEN} anna: created"),
            format!("{WHEN} anna: approved"),
        ]
    );
    assert_eq!(
        journal_of(&project, "USE-001"),
        vec![("created".to_string(), "approved".to_string())]
    );

    let list = list_of(&project);
    assert_eq!(list.keys(), ["sim/m.sim", "out.csv"]);
    assert_eq!(list.field("sim/m.sim", "role").as_deref(), Some("model"));
    assert_eq!(list.field("sim/m.sim", "made-from"), None);
    assert_eq!(
        list.field("sim/m.sim", "checksum"),
        Some(checksum_of(MODEL))
    );
    assert_eq!(list.field("out.csv", "role").as_deref(), Some("result"));
    assert_eq!(
        list.field("out.csv", "made-from"),
        Some(format!("sim/m.sim@{}", checksum_of(MODEL)))
    );
    assert_eq!(list.field("out.csv", "checksum"), Some(checksum_of(RESULT)));
    assert_eq!(
        list.history("sim/m.sim"),
        vec![format!("{WHEN} anna: attached")]
    );
    assert_eq!(
        list.history("out.csv"),
        vec![format!("{WHEN} anna: attached")]
    );

    let journal = list_journal(&project);
    assert_eq!(journal.len(), 1);
    assert_eq!(journal[0].event, "attached");
    assert_eq!(journal[0].detail, "sim/m.sim, out.csv");
}

#[test]
fn a_run_by_an_llm_is_recorded_for_its_person_and_an_attached_output_is_described_again() {
    let project = Project::new();
    write_files(&project);
    project.stdout(
        "anna",
        &[
            "used",
            "ExampleSolver",
            "--version",
            "2406",
            "--task",
            "T-001",
            "--model",
            "sim/m.sim",
            "--output",
            "out.csv",
        ],
    );

    // The output is rewritten, and the same model is run again by the LLM of anna.
    project.write("out.csv", RESULT_LATER);
    let out = project.stdout(
        "anna-claude",
        &[
            "used",
            "ExampleSolver",
            "--version",
            "2406",
            "--task",
            "T-001",
            "--model",
            "sim/m.sim",
            "--output",
            "out.csv",
        ],
    );
    assert_eq!(out.trim_end(), "USE-002: run recorded");

    let entry = entry_of(&project, "USE-002");
    assert_eq!(entry.status(), Some(Status::Approved));
    assert_eq!(entry.field("author").as_deref(), Some("anna"));
    assert_eq!(entry.field("via").as_deref(), Some("anna-claude"));
    assert_eq!(
        entry.history(),
        vec![
            format!("{WHEN} anna via anna-claude: created"),
            format!("{WHEN} anna via anna-claude: approved"),
        ]
    );

    // The model is attached already: no second `attached` line for it, and the output is listed
    // once, with its new description and a `reattached` line.
    let list = list_of(&project);
    assert_eq!(list.keys(), ["sim/m.sim", "out.csv"]);
    assert_eq!(
        list.history("sim/m.sim"),
        vec![format!("{WHEN} anna: attached")]
    );
    assert_eq!(
        list.field("out.csv", "checksum"),
        Some(checksum_of(RESULT_LATER))
    );
    assert_eq!(
        list.field("out.csv", "made-from"),
        Some(format!("sim/m.sim@{}", checksum_of(MODEL)))
    );
    assert_eq!(
        list.history("out.csv"),
        vec![
            format!("{WHEN} anna: attached"),
            format!("{WHEN} anna via anna-claude: reattached"),
        ]
    );
    let journal = list_journal(&project);
    assert_eq!(journal.len(), 2);
    assert_eq!(journal[1].event, "reattached");
    assert_eq!(journal[1].detail, "out.csv");
}

#[test]
fn a_detached_output_is_attached_again_with_the_run_s_role_and_made_from() {
    let project = Project::new();
    write_files(&project);
    project.stdout(
        "anna",
        &[
            "attach", "T-001", "out.csv", "--role", "report", "--note", "old copy",
        ],
    );
    project.stdout("anna", &["detach", "T-001", "out.csv"]);

    project.stdout(
        "anna",
        &[
            "used",
            "ExampleSolver",
            "--version",
            "2406",
            "--task",
            "T-001",
            "--model",
            "sim/m.sim",
            "--output",
            "out.csv",
        ],
    );

    let list = list_of(&project);
    assert_eq!(list.field("out.csv", "detached"), None);
    assert_eq!(list.field("out.csv", "role").as_deref(), Some("result"));
    assert_eq!(list.field("out.csv", "note"), None);
    assert_eq!(
        list.field("out.csv", "made-from"),
        Some(format!("sim/m.sim@{}", checksum_of(MODEL)))
    );
    let history = list.history("out.csv");
    assert_eq!(
        history.last(),
        Some(&format!("{WHEN} anna: attached")),
        "the last line is the attach of the run"
    );
}

#[test]
fn a_run_without_a_model_attaches_its_outputs_without_a_made_from_entry() {
    let project = Project::new();
    write_files(&project);

    project.stdout(
        "anna",
        &[
            "used",
            "ExampleSolver",
            "--version",
            "2406",
            "--task",
            "T-001",
            "--output",
            "out.csv",
        ],
    );

    let entry = entry_of(&project, "USE-001");
    assert_eq!(entry.field("model"), None);
    assert_eq!(entry.field("model-checksum"), None);
    assert_eq!(entry.section("Outputs").as_deref(), Some("out.csv"));
    assert_eq!(entry.section("Parameters"), None);

    let list = list_of(&project);
    assert_eq!(list.keys(), ["out.csv"]);
    assert_eq!(list.field("out.csv", "role").as_deref(), Some("result"));
    assert_eq!(list.field("out.csv", "made-from"), None);
}

#[test]
fn a_changed_model_that_is_attached_already_is_described_again() {
    let project = Project::new();
    write_files(&project);
    let run = [
        "used",
        "ExampleSolver",
        "--version",
        "2406",
        "--task",
        "T-001",
        "--model",
        "sim/m.sim",
        "--output",
        "out.csv",
    ];
    project.stdout("anna", &run);
    project.write("sim/m.sim", "invented model data, second version\n");

    project.stdout("anna", &run);

    let list = list_of(&project);
    assert_eq!(
        list.field("sim/m.sim", "checksum"),
        Some(checksum_of("invented model data, second version\n"))
    );
    assert!(
        list.history("sim/m.sim")
            .iter()
            .any(|line| line.ends_with("reattached"))
    );
    let entry = entry_of(&project, "USE-002");
    assert_eq!(
        entry.field("model-checksum"),
        list.field("sim/m.sim", "checksum")
    );
}
