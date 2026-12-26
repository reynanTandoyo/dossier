//! Runs the built program for `help <command>`: the description and the examples of a command of
//! the first group, a command without examples, the JSON data, and an unknown topic. `help` needs
//! no dossier, so each test runs in an empty temporary folder.

use assert_cmd::Command;
use clap::Parser;
use dossier::cli::Cli;
use dossier::cmd::help::{COMMANDS, GROUPS};
use predicates::str::{contains, starts_with};
use serde_json::Value;
use std::path::Path;

/// `dossier help <args>` run in `folder`.
fn help(folder: &Path, args: &[&str]) -> assert_cmd::assert::Assert {
    Command::cargo_bin("dossier")
        .unwrap()
        .current_dir(folder)
        .arg("help")
        .args(args)
        .assert()
}

#[test]
fn help_decide_prints_the_description_and_three_example_lines() {
    let folder = tempfile::tempdir().unwrap();
    let output = help(folder.path(), &["decide"])
        .success()
        .get_output()
        .stdout
        .clone();
    let text = String::from_utf8(output).expect("the standard output is UTF-8");
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 6, "{text}");
    assert_eq!(lines[0], "decide: Records a decision and reason");
    assert_eq!(lines[1], "Examples (PowerShell):");
    assert_eq!(lines[4], "Example (Linux shell):");
    for example in [lines[2], lines[3], lines[5]] {
        assert!(
            example.trim_start().starts_with("dossier decide"),
            "{example}"
        );
    }
}

#[test]
fn help_of_a_command_without_examples_prints_only_its_description() {
    let folder = tempfile::tempdir().unwrap();
    help(folder.path(), &["guard"])
        .success()
        .stdout("guard: Blocks edits inside dossier folders\n");
}

#[test]
fn help_takeover_prints_the_description_and_three_example_lines() {
    let folder = tempfile::tempdir().unwrap();
    let output = help(folder.path(), &["takeover"])
        .success()
        .get_output()
        .stdout
        .clone();
    let text = String::from_utf8(output).expect("the standard output is UTF-8");
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 6, "{text}");
    assert_eq!(lines[0], "takeover: Takes over a task");
    assert_eq!(lines[1], "Examples (PowerShell):");
    assert_eq!(lines[4], "Example (Linux shell):");
    for example in [lines[2], lines[3], lines[5]] {
        assert!(
            example.trim_start().starts_with("dossier takeover"),
            "{example}"
        );
    }
}

#[test]
fn help_handover_prints_the_description_and_three_example_lines() {
    let folder = tempfile::tempdir().unwrap();
    let output = help(folder.path(), &["handover"])
        .success()
        .get_output()
        .stdout
        .clone();
    let text = String::from_utf8(output).expect("the standard output is UTF-8");
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 6, "{text}");
    assert_eq!(lines[0], "handover: Gives a task back");
    assert_eq!(lines[1], "Examples (PowerShell):");
    assert_eq!(lines[4], "Example (Linux shell):");
    for example in [lines[2], lines[3], lines[5]] {
        assert!(
            example.trim_start().starts_with("dossier handover"),
            "{example}"
        );
    }
}

#[test]
fn help_checked_prints_the_description_and_three_example_lines() {
    let folder = tempfile::tempdir().unwrap();
    let output = help(folder.path(), &["checked"])
        .success()
        .get_output()
        .stdout
        .clone();
    let text = String::from_utf8(output).expect("the standard output is UTF-8");
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 6, "{text}");
    assert_eq!(lines[0], "checked: Confirms a lesson's check");
    assert_eq!(lines[1], "Examples (PowerShell):");
    assert_eq!(lines[4], "Example (Linux shell):");
    for example in [lines[2], lines[3], lines[5]] {
        assert!(
            example.trim_start().starts_with("dossier checked"),
            "{example}"
        );
    }
}

#[test]
fn help_sweep_prints_the_description_and_three_example_lines() {
    let folder = tempfile::tempdir().unwrap();
    let output = help(folder.path(), &["sweep"])
        .success()
        .get_output()
        .stdout
        .clone();
    let text = String::from_utf8(output).expect("the standard output is UTF-8");
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 6, "{text}");
    assert_eq!(lines[0], "sweep: Lists look-alike entries");
    assert_eq!(lines[1], "Examples (PowerShell):");
    assert_eq!(lines[4], "Example (Linux shell):");
    for example in [lines[2], lines[3], lines[5]] {
        assert!(
            example.trim_start().starts_with("dossier sweep"),
            "{example}"
        );
    }
}

#[test]
fn help_report_prints_the_description_and_three_example_lines() {
    let folder = tempfile::tempdir().unwrap();
    let output = help(folder.path(), &["report"])
        .success()
        .get_output()
        .stdout
        .clone();
    let text = String::from_utf8(output).expect("the standard output is UTF-8");
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 6, "{text}");
    assert_eq!(lines[0], "report: Writes an overview page");
    assert_eq!(lines[1], "Examples (PowerShell):");
    assert_eq!(lines[4], "Example (Linux shell):");
    for example in [lines[2], lines[3], lines[5]] {
        assert!(
            example.trim_start().starts_with("dossier report"),
            "{example}"
        );
    }
}

#[test]
fn help_names_check_prints_the_description_and_three_example_lines() {
    let folder = tempfile::tempdir().unwrap();
    let output = help(folder.path(), &["names-check"])
        .success()
        .get_output()
        .stdout
        .clone();
    let text = String::from_utf8(output).expect("the standard output is UTF-8");
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 6, "{text}");
    assert_eq!(lines[0], "names-check: Checks a commit for names");
    assert_eq!(lines[1], "Examples (PowerShell):");
    assert_eq!(lines[4], "Example (Linux shell):");
    for example in [lines[2], lines[3], lines[5]] {
        assert!(
            example.trim_start().starts_with("dossier names-check"),
            "{example}"
        );
    }
}

#[test]
fn help_prune_prints_the_description_and_three_example_lines() {
    let folder = tempfile::tempdir().unwrap();
    let output = help(folder.path(), &["prune"])
        .success()
        .get_output()
        .stdout
        .clone();
    let text = String::from_utf8(output).expect("the standard output is UTF-8");
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 6, "{text}");
    assert_eq!(lines[0], "prune: Removes copies no longer kept");
    assert_eq!(lines[1], "Examples (PowerShell):");
    assert_eq!(lines[4], "Example (Linux shell):");
    for example in [lines[2], lines[3], lines[5]] {
        assert!(
            example.trim_start().starts_with("dossier prune"),
            "{example}"
        );
    }
}

#[test]
fn help_batch_prints_the_description_and_three_example_lines() {
    let folder = tempfile::tempdir().unwrap();
    let output = help(folder.path(), &["batch"])
        .success()
        .get_output()
        .stdout
        .clone();
    let text = String::from_utf8(output).expect("the standard output is UTF-8");
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 6, "{text}");
    assert_eq!(lines[0], "batch: Runs many commands at once");
    assert_eq!(lines[1], "Examples (PowerShell):");
    assert_eq!(lines[4], "Example (Linux shell):");
    for example in [lines[2], lines[3], lines[5]] {
        assert!(
            example.trim_start().starts_with("dossier batch"),
            "{example}"
        );
    }
}

#[test]
fn help_retag_prints_the_description_and_three_example_lines() {
    let folder = tempfile::tempdir().unwrap();
    let output = help(folder.path(), &["retag"])
        .success()
        .get_output()
        .stdout
        .clone();
    let text = String::from_utf8(output).expect("the standard output is UTF-8");
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 6, "{text}");
    assert_eq!(lines[0], "retag: Renames a tag everywhere");
    assert_eq!(lines[1], "Examples (PowerShell):");
    assert_eq!(lines[4], "Example (Linux shell):");
    for example in [lines[2], lines[3], lines[5]] {
        assert!(
            example.trim_start().starts_with("dossier retag"),
            "{example}"
        );
    }
}

#[test]
fn help_as_json_gives_the_command_description_and_its_three_examples() {
    let folder = tempfile::tempdir().unwrap();
    let output = help(folder.path(), &["decide", "--json"])
        .success()
        .get_output()
        .stdout
        .clone();
    let value: Value = serde_json::from_slice(&output).expect("the output is JSON");
    assert_eq!(value["schema"], "dossier.help.v1");
    assert_eq!(value["data"]["command"], "decide");
    assert_eq!(
        value["data"]["description"],
        "Records a decision and reason"
    );
    let examples = value["data"]["examples"].as_array().expect("an array");
    assert_eq!(examples.len(), 3);
    for example in examples {
        assert!(example.as_str().unwrap_or("").starts_with("dossier decide"));
    }
}

#[test]
fn help_nosuch_is_a_usage_error() {
    let folder = tempfile::tempdir().unwrap();
    help(folder.path(), &["nosuch"])
        .code(2)
        .stderr(contains("unknown help topic 'nosuch'"));
}

#[test]
fn help_overview_holds_no_line_that_mentions_a_terminal() {
    let folder = tempfile::tempdir().unwrap();
    let output = help(folder.path(), &[])
        .success()
        .get_output()
        .stdout
        .clone();
    let text = String::from_utf8(output).expect("the standard output is UTF-8");
    assert!(text.lines().count() > 0, "{text}");
    for line in text.lines() {
        assert!(!line.to_lowercase().contains("terminal"), "{line}");
    }
}

#[test]
fn help_approve_starts_with_its_description_without_a_terminal() {
    let folder = tempfile::tempdir().unwrap();
    help(folder.path(), &["approve"])
        .success()
        .stdout(starts_with("approve: Approves drafts"));
}

/// The words of a command line as a shell reads them, for the single quotes the examples use: a
/// quoted part keeps its spaces and the quotes are dropped.
fn shell_words(line: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut word = String::new();
    let mut in_word = false;
    let mut quoted = false;
    for c in line.chars() {
        match c {
            '\'' => {
                quoted = !quoted;
                in_word = true;
            }
            ' ' if !quoted => {
                if in_word {
                    words.push(std::mem::take(&mut word));
                    in_word = false;
                }
            }
            _ => {
                word.push(c);
                in_word = true;
            }
        }
    }
    if in_word {
        words.push(word);
    }
    words
}

#[test]
fn help_learn_second_example_parses_when_the_statement_starts_with_dashes() {
    let folder = tempfile::tempdir().unwrap();
    let output = help(folder.path(), &["learn", "--json"])
        .success()
        .get_output()
        .stdout
        .clone();
    let value: Value = serde_json::from_slice(&output).expect("the output is JSON");
    let example = value["data"]["examples"][1]
        .as_str()
        .expect("a second example");
    assert!(example.contains(" -- '--restart"), "{example}");
    let cli = Cli::try_parse_from(shell_words(example)).expect("the example parses");
    let dossier::cli::Command::Learn(args) = cli.command else {
        panic!("not a learn command: {example}");
    };
    assert_eq!(
        args.statement,
        "--restart keeps the residual history only with the same partitioning"
    );
    assert_eq!(args.valid_for, "ExampleSolver 2406 restarts");
    assert_eq!(args.evidence, "Runs 31 and 32");
    assert_eq!(args.confidence, "measured");
}

/// The commands of `parent` and below, each with the words that lead to it.
fn all_commands(parent: &clap::Command, path: &str, found: &mut Vec<(String, String)>) {
    for command in parent.get_subcommands() {
        let path = format!("{path} {}", command.get_name());
        let about = command
            .get_about()
            .map(ToString::to_string)
            .unwrap_or_default();
        found.push((path.clone(), about));
        all_commands(command, &path, found);
    }
}

#[test]
fn every_command_says_what_it_does() {
    let mut found = Vec::new();
    all_commands(&dossier::cli::command(), "dossier", &mut found);
    assert!(found.len() > COMMANDS.len(), "{}", found.len());
    for (path, about) in found {
        assert!(!about.is_empty(), "{path} has no description");
        assert!(
            !about.starts_with("The arguments of") && !about.starts_with("The options of"),
            "{path}: {about}"
        );
    }
}

#[test]
fn every_command_is_in_the_table_and_in_exactly_one_group() {
    let cli = dossier::cli::command();
    let mut names: Vec<&str> = cli.get_subcommands().map(clap::Command::get_name).collect();
    let mut listed: Vec<&str> = COMMANDS.iter().map(|(name, _)| *name).collect();
    let mut grouped: Vec<&str> = GROUPS
        .iter()
        .flat_map(|(_, names)| *names)
        .copied()
        .collect();
    names.sort_unstable();
    listed.sort_unstable();
    grouped.sort_unstable();
    assert_eq!(names, listed);
    assert_eq!(names, grouped);
}

#[test]
fn the_option_and_the_command_give_the_same_grouped_list() {
    let folder = tempfile::tempdir().unwrap();
    let list = help(folder.path(), &[])
        .success()
        .get_output()
        .stdout
        .clone();
    let list = String::from_utf8(list).expect("UTF-8");
    assert!(list.starts_with("Every day:\n  status "), "{list}");
    let output = assert_cmd::Command::cargo_bin("dossier")
        .expect("the dossier program is built")
        .arg("--help")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let output = String::from_utf8(output).expect("UTF-8");
    assert!(
        output.starts_with("Keeps what a team learns and decides in its projects\n"),
        "{output}"
    );
    assert!(output.contains(list.trim_end()), "{output}");
    assert!(output.contains("--dry-run"), "{output}");
}

#[test]
fn the_help_of_a_command_starts_with_its_description() {
    for option in ["-h", "--help"] {
        assert_cmd::Command::cargo_bin("dossier")
            .expect("the dossier program is built")
            .args(["decide", option])
            .assert()
            .success()
            .stdout(starts_with("Records a decision and reason\n"));
    }
}
