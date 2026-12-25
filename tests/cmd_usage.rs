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
