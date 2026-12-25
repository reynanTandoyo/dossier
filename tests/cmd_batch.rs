//! Runs the built program for `batch`: a file of JSON lines runs one command per line in one
//! process; the agent of the batch is used for a line that has none; a bad line runs nothing; a
//! command that fails stops the batch after the lines before it; `--from -` reads standard input;
//! and the commands `batch` and `edit` are refused. Each test runs in its own temporary project
//! folder with the clock fixed by `common::Project` (2026-11-20T10:00:00+01:00).

mod common;

use common::Project;
use dossier::entry::Entry;
use predicates::str::contains;
use serde_json::{Value, json};

/// Invented text for the entries the tests write.
const FIRST: &str = "Use the transient runs for the last three points.";
const SECOND: &str = "Keep the coarse mesh for the first sweep of the study.";
const REASON: &str = "An invented reason: steady runs converged where the transient run stalled.";

/// The lines of a batch file: each command as one JSON array.
fn file_of(commands: &[Value]) -> String {
    let mut text = String::new();
    for command in commands {
        text.push_str(&command.to_string());
        text.push('\n');
    }
    text
}

/// A `decide` line for `text` that stands next to the other decisions.
fn decide(text: &str) -> Value {
    json!(["decide", text, "--reason", REASON, "--besides"])
}

/// The value of the field `name` of the entry with `id`, None when it has none.
fn field_of(project: &Project, id: &str, name: &str) -> Option<String> {
    let text = std::fs::read_to_string(project.entry_file(id)).expect("the entry file is read");
    Entry::parse(&text)
        .expect("the file is an entry")
        .field(name)
}

/// The number of lines in the journal, one per change.
fn journal_lines(project: &Project) -> usize {
    project.read("DOSSIER/.state/journal.jsonl").lines().count()
}

/// Whether an entry file for `id` exists in the dossier.
fn has_entry(project: &Project, id: &str) -> bool {
    let prefix = format!("{id}-");
    let Ok(folders) = std::fs::read_dir(project.root().join("DOSSIER")) else {
        return false;
    };
    folders
        .flatten()
        .filter(|folder| folder.path().is_dir())
        .filter_map(|folder| std::fs::read_dir(folder.path()).ok())
        .flat_map(|files| files.flatten())
        .any(|file| file.file_name().to_string_lossy().starts_with(&prefix))
}

#[test]
fn two_decide_lines_and_a_link_line_all_run_and_the_entries_are_linked() {
    let project = Project::new();
    project.write(
        "batch.jsonl",
        &file_of(&[
            decide(FIRST),
            decide(SECOND),
            json!(["link", "DEC-001", "DEC-002"]),
        ]),
    );

    project
        .run("anna", &["batch", "--from", "batch.jsonl"])
        .success()
        .stdout(contains("link: DEC-001 and DEC-002: linked\n"))
        .stdout(contains("3 lines done\n"));

    assert_eq!(
        field_of(&project, "DEC-001", "related").as_deref(),
        Some("DEC-002")
    );
    assert_eq!(
        field_of(&project, "DEC-002", "related").as_deref(),
        Some("DEC-001")
    );
}

#[test]
fn the_agent_of_the_batch_is_used_when_a_line_has_none() {
    let project = Project::new();
    project.write("batch.jsonl", &file_of(&[decide(FIRST)]));

    // The program's own name for the run is ben; the batch names anna.
    project
        .run(
            "ben",
            &["--agent", "anna", "batch", "--from", "batch.jsonl"],
        )
        .success();

    let text = std::fs::read_to_string(project.entry_file("DEC-001")).expect("the entry is read");
    assert!(text.contains("anna"), "the history names anna: {text}");
    assert!(!text.contains("ben"), "the history does not name ben");
}

#[test]
fn a_line_with_its_own_agent_keeps_it() {
    let project = Project::new();
    let line = json!([
        "decide",
        FIRST,
        "--reason",
        REASON,
        "--besides",
        "--agent",
        "ben"
    ]);
    project.write("batch.jsonl", &file_of(&[line]));

    project
        .run(
            "anna",
            &["--agent", "anna", "batch", "--from", "batch.jsonl"],
        )
        .success();

    let text = std::fs::read_to_string(project.entry_file("DEC-001")).expect("the entry is read");
    assert!(text.contains("ben"), "the history names ben: {text}");
}

#[test]
fn a_bad_json_line_runs_nothing() {
    let project = Project::new();
    let mut text = file_of(&[decide(FIRST)]);
    text.push('\n');
    text.push_str("not json\n");
    project.write("batch.jsonl", &text);
    let journal = journal_lines(&project);

    project
        .run("anna", &["batch", "--from", "batch.jsonl"])
        .code(4)
        .stderr(contains("line 3: not a JSON array of strings"));

    assert!(!has_entry(&project, "DEC-001"), "line 1 did not run");
    assert_eq!(journal_lines(&project), journal);
}

#[test]
fn a_line_that_is_json_but_not_an_array_of_strings_runs_nothing() {
    let project = Project::new();
    project.write("batch.jsonl", "[\"where\"]\n[\"set\", 5]\n");

    project
        .run("anna", &["batch", "--from", "batch.jsonl"])
        .code(4)
        .stderr(contains("line 2: not a JSON array of strings"));
}

#[test]
fn a_line_clap_refuses_runs_nothing() {
    let project = Project::new();
    project.write(
        "batch.jsonl",
        &file_of(&[decide(FIRST), json!(["link", "DEC-001"])]),
    );

    project
        .run("anna", &["batch", "--from", "batch.jsonl"])
        .code(2)
        .stderr(contains("line 2: "));

    assert!(!has_entry(&project, "DEC-001"), "line 1 did not run");
}

#[test]
fn an_unknown_id_in_line_two_stops_after_line_one() {
    let project = Project::new();
    project.write(
        "batch.jsonl",
        &file_of(&[
            decide(FIRST),
            json!(["link", "DEC-001", "DEC-099"]),
            decide(SECOND),
        ]),
    );

    project
        .run("anna", &["batch", "--from", "batch.jsonl"])
        .code(1)
        .stderr(contains("line 2 (link): "))
        .stderr(contains("1 of 3 lines done before it, none after it ran"));

    assert!(has_entry(&project, "DEC-001"), "line 1 ran");
    assert!(!has_entry(&project, "DEC-002"), "line 3 did not run");
}

#[test]
fn from_dash_reads_standard_input() {
    let project = Project::new();
    let text = file_of(&[decide(FIRST), decide(SECOND)]);

    project
        .command("anna", "2026-11-20T10:00:00+01:00")
        .args(["batch", "--from", "-"])
        .write_stdin(text)
        .assert()
        .success()
        .stdout(contains("2 lines done\n"));

    assert!(has_entry(&project, "DEC-001"));
    assert!(has_entry(&project, "DEC-002"));
}

#[test]
fn a_missing_file_is_not_found() {
    let project = Project::new();

    project
        .run("anna", &["batch", "--from", "missing.jsonl"])
        .code(1)
        .stderr(contains("missing.jsonl"));
}

#[test]
fn json_gives_the_done_count_and_a_result_per_line() {
    let project = Project::new();
    project.write(
        "batch.jsonl",
        &file_of(&[
            decide(FIRST),
            decide(SECOND),
            json!(["link", "DEC-001", "DEC-002"]),
        ]),
    );

    let output = project
        .run("anna", &["--json", "batch", "--from", "batch.jsonl"])
        .success()
        .get_output()
        .stdout
        .clone();
    let value: Value = serde_json::from_slice(&output).expect("one JSON line");

    assert_eq!(value["data"]["done"], 3);
    let results = value["data"]["results"].as_array().expect("an array");
    assert_eq!(results.len(), 3);
    assert_eq!(results[2]["line"], 3);
    assert_eq!(results[2]["command"], "link");
}

/// The one error line of a batch whose second line is `line`; nothing of the batch was written.
fn refused_second_line(line: Value) -> String {
    let project = Project::new();
    project.write("batch.jsonl", &file_of(&[decide(FIRST), line]));
    let output = project
        .run("anna", &["batch", "--from", "batch.jsonl"])
        .code(2)
        .get_output()
        .clone();
    let text = String::from_utf8(output.stderr).expect("UTF-8");
    assert_eq!(text.matches('\n').count(), 1, "one line: {text:?}");
    assert!(text.starts_with("error: line 2: "), "{text}");
    assert!(!has_entry(&project, "DEC-001"), "line 1 did not run");
    text
}

#[test]
fn a_line_with_a_missing_or_an_unknown_option_names_it() {
    let text = refused_second_line(json!(["decide", "x", "--topic", "process"]));
    assert!(text.contains("not provided: --reason <REASON>;"), "{text}");
    let text = refused_second_line(json!(["decide", "x", "--evidence", "y"]));
    assert!(text.contains("'--evidence'"), "{text}");
    assert!(text.contains("--reason <REASON>"), "{text}");
}

#[test]
fn a_batch_line_is_refused() {
    let project = Project::new();
    project.write(
        "batch.jsonl",
        &file_of(&[decide(FIRST), json!(["batch", "--from", "other.jsonl"])]),
    );

    project
        .run("anna", &["batch", "--from", "batch.jsonl"])
        .code(2)
        .stderr(contains("line 2: batch cannot run in a batch"));

    assert!(!has_entry(&project, "DEC-001"), "line 1 did not run");
}

#[test]
fn an_edit_line_is_refused() {
    let project = Project::new();
    project.write("batch.jsonl", &file_of(&[json!(["edit", "DEC-001"])]));

    project
        .run("anna", &["batch", "--from", "batch.jsonl"])
        .code(2)
        .stderr(contains("line 1: edit cannot run in a batch"));
}

/// Every file under the DOSSIER folder of the project, by path relative to it, with its bytes;
/// the lock file is left out, since it holds the name of its last holder and a time.
fn dossier_files(project: &Project) -> std::collections::BTreeMap<String, Vec<u8>> {
    fn walk(base: &std::path::Path, folder: &std::path::Path, out: &mut Vec<(String, Vec<u8>)>) {
        for entry in std::fs::read_dir(folder).expect("a folder").flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(base, &path, out);
            } else {
                let relative = path
                    .strip_prefix(base)
                    .expect("inside the base")
                    .to_string_lossy()
                    .replace('\\', "/");
                out.push((relative, std::fs::read(&path).expect("a file")));
            }
        }
    }
    let base = project.root().join("DOSSIER");
    let mut files = Vec::new();
    walk(&base, &base, &mut files);
    files
        .into_iter()
        .filter(|(relative, _)| !relative.ends_with("write.lock"))
        .collect()
}

/// The commands of a mixed batch: new entries, a new tag, links between entries made earlier in
/// the same batch, a change of a field and a link of another type.
fn mixed_commands() -> Vec<Value> {
    vec![
        json!([
            "found",
            "The seal near the pump leaks",
            "--topic",
            "pumps",
            "--tags",
            "seal, pump"
        ]),
        json!([
            "found",
            "The valve near the rotor sticks",
            "--topic",
            "pumps",
            "--tags",
            "valve"
        ]),
        json!([
            "found",
            "The gasket near the flange wears",
            "--topic",
            "pumps",
            "--tags",
            "gasket, seal"
        ]),
        decide(FIRST),
        json!(["link", "FND-001", "DEC-001"]),
        json!(["set", "FND-002", "--field", "tags=valve, rotor"]),
        json!(["link", "FND-001", "FND-003", "--as", "refines"]),
        json!([
            "found",
            "The bearing near the shaft whines",
            "--topic",
            "pumps",
            "--tags",
            "bearing"
        ]),
        json!(["link", "FND-004", "FND-002"]),
        json!(["link", "FND-004", "FND-002"]),
    ]
}

#[test]
fn a_batch_writes_exactly_what_the_same_commands_write_one_by_one() {
    let batch = Project::new();
    let single = Project::new();
    let commands = mixed_commands();
    batch.write("batch.jsonl", &file_of(&commands));

    batch
        .run("anna", &["batch", "--from", "batch.jsonl"])
        .success()
        .stdout(contains("10 lines done\n"));
    for command in &commands {
        let words: Vec<String> = command
            .as_array()
            .expect("an array")
            .iter()
            .map(|word| word.as_str().expect("a word").to_string())
            .collect();
        let words: Vec<&str> = words.iter().map(String::as_str).collect();
        single.run("anna", &words).success();
    }

    let from_batch = dossier_files(&batch);
    let from_single = dossier_files(&single);
    assert_eq!(
        from_batch.keys().collect::<Vec<_>>(),
        from_single.keys().collect::<Vec<_>>()
    );
    for (path, bytes) in &from_batch {
        assert_eq!(
            String::from_utf8_lossy(bytes),
            String::from_utf8_lossy(&from_single[path]),
            "{path}"
        );
    }
    // The second link of the same pair changed nothing; the entries made in the batch are linked.
    assert_eq!(
        field_of(&batch, "FND-004", "related").as_deref(),
        Some("FND-002")
    );
    assert_eq!(
        field_of(&batch, "FND-002", "tags").as_deref(),
        Some("valve, rotor")
    );
}

#[test]
fn a_batch_after_another_process_wrote_sees_its_entries() {
    // The batch reads the dossier when its first line runs; a change that a second program makes
    // between two batches is part of the next one, and the IDs go on after it.
    let project = Project::new();
    project.write(
        "first.jsonl",
        &file_of(&[json!(["found", "The seal leaks", "--topic", "pumps"])]),
    );
    project
        .run("anna", &["batch", "--from", "first.jsonl"])
        .success();
    project
        .run("anna", &["found", "The valve sticks", "--topic", "pumps"])
        .success()
        .stdout(contains("FND-002"));
    project.write(
        "second.jsonl",
        &file_of(&[
            json!(["found", "The rotor wobbles", "--topic", "pumps"]),
            json!(["link", "FND-001", "FND-002"]),
            json!(["link", "FND-002", "FND-003"]),
        ]),
    );
    project
        .run("anna", &["batch", "--from", "second.jsonl"])
        .success()
        .stdout(contains("found: FND-003"))
        .stdout(contains("3 lines done\n"));
}
