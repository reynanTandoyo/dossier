//! A command line that cannot be read gives one line that names its cause (R-OUT-8).

mod common;

use clap::CommandFactory;
use common::Project;

/// The one line on standard error of a refused command line; standard output is empty.
fn refused(project: &Project, args: &[&str]) -> String {
    let output = project.run("anna", args).code(2).get_output().clone();
    assert!(output.stdout.is_empty(), "{args:?}: output on stdout");
    let text = String::from_utf8(output.stderr).expect("UTF-8");
    assert_eq!(text.matches('\n').count(), 1, "{args:?}: {text:?}");
    assert!(text.starts_with("error: "), "{args:?}: {text:?}");
    text
}

#[test]
fn the_call_of_issue_5_names_the_unknown_option_and_the_missing_one() {
    let project = Project::new();
    let text = refused(
        &project,
        &["decide", "x", "--topic", "process", "--evidence", "y"],
    );
    assert!(text.contains("'--evidence'"), "{text}");
    assert!(text.contains("--reason <REASON>"), "{text}");
}

#[test]
fn a_missing_option_a_missing_word_and_a_misspelled_command_are_named() {
    let project = Project::new();
    let text = refused(&project, &["decide", "x", "--topic", "process"]);
    assert!(text.contains("not provided: --reason <REASON>;"), "{text}");
    let text = refused(&project, &["link", "DEC-001"]);
    assert!(text.contains("not provided: <B>;"), "{text}");
    let text = refused(&project, &["decid", "x"]);
    assert!(text.contains("'decide'"), "{text}");
}

#[test]
fn with_json_the_error_is_one_object_on_standard_output() {
    let project = Project::new();
    for (args, schema, cause) in [
        (
            vec!["decide", "x", "--evidence", "y", "--json"],
            "dossier.decide.v1",
            "'--evidence'",
        ),
        (vec!["--json", "decid", "x"], "dossier.usage.v1", "'decid'"),
    ] {
        let output = project.run("anna", &args).code(2).get_output().clone();
        assert!(output.stderr.is_empty(), "{args:?}: output on stderr");
        let value: serde_json::Value =
            serde_json::from_slice(&output.stdout).expect("one JSON object");
        assert_eq!(value["ok"], false);
        assert_eq!(value["schema"], schema);
        assert_eq!(value["error"]["code"], "USAGE");
        let message = value["error"]["message"].as_str().expect("a message");
        assert!(message.contains(cause), "{message}");
    }
}

#[test]
fn every_command_names_an_unknown_option_in_one_line() {
    let project = Project::new();
    let cli = dossier::cli::Cli::command();
    // `todo` passes every option on to the todo program.
    for command in cli.get_subcommands().filter(|c| c.get_name() != "todo") {
        let text = refused(&project, &[command.get_name(), "--no-such-option"]);
        assert!(text.contains("--no-such-option"), "{text}");
    }
}

#[test]
fn help_and_version_are_printed_as_text() {
    let project = Project::new();
    project.run("anna", &["decide", "--help"]).success();
    project.run("anna", &["--version"]).success();
    project.run("anna", &["people"]).code(2);
}

/// The values that the help of `command` lists for its argument `id`.
fn listed(command: &str, id: &str) -> Vec<String> {
    let cli = dossier::cli::Cli::command();
    let command = cli.find_subcommand(command).expect("the command");
    // `tool` has the option on its subcommand `add`.
    let command = command.find_subcommand("add").unwrap_or(command);
    let arg = command
        .get_arguments()
        .find(|arg| arg.get_id() == id)
        .expect("the argument");
    let names = arg.get_value_names().expect("a value name");
    let values: Vec<String> = names[0].split('|').map(str::to_string).collect();
    assert!(values.len() > 1, "{id}: {values:?}");
    values
}

#[test]
fn every_listed_value_is_a_value_the_command_takes() {
    let learn = [
        "learn",
        "x",
        "--valid-for",
        "v",
        "--evidence",
        "e",
        "--confidence",
    ];
    let tool = [
        "tool",
        "add",
        "--title",
        "t",
        "--section",
        "Purpose=p",
        "--type",
    ];
    let cases: [(&str, &str, &[&str]); 5] = [
        ("learn", "confidence", &learn),
        ("tool", "tool_type", &tool),
        ("link", "as_type", &["link", "FND-001", "FND-002", "--as"]),
        ("promote", "as_kind", &["promote", "FND-001", "--as"]),
        (
            "received",
            "role",
            &["received", "a.md", "--from", "x", "--task", "T-1", "--role"],
        ),
    ];
    for (command, id, args) in cases {
        // What the command says about a value, with the value itself taken out.
        let answer = |value: &str| {
            let project = Project::new();
            project.write("a.md", "invented\n");
            project.stdout("anna", &["found", "One."]);
            project.stdout("anna", &["found", "Two."]);
            let mut args = args.to_vec();
            args.push(value);
            let output = project.run("anna", &args).get_output().clone();
            let text = String::from_utf8_lossy(&output.stderr).replace(value, "VALUE");
            assert!(!text.contains("; usage: "), "{args:?}: {text}");
            text
        };
        let refused = answer("nonsense");
        assert!(!refused.is_empty(), "{command} takes any value");
        for value in listed(command, id) {
            assert_ne!(answer(&value), refused, "{command}: {value}");
        }
    }
}
