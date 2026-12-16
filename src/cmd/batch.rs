//! The `batch` command (issue #2): runs many commands from one file of JSON lines in a single
//! process, so that a migration of thousands of `link`, `found`, `value set` or `set` calls does
//! not start one process, and read the whole dossier, for each of them.
//!
//! The file has one command per line: a JSON array of the words of the command without the
//! program name, such as `["link", "DEC-012", "FND-007"]`. Blank lines are skipped. The whole
//! file is read, and every line is checked (JSON, then the command line itself), before any line
//! runs, so a bad file runs nothing. `--from -` reads standard input.
//!
//! The lines run in order. Each command takes the lock and writes its own transaction exactly as
//! it does alone, with its history lines and its journal lines. The entries are read once for the
//! whole batch (`store::trust_snapshot`) and each change is put into what was read, so a line does
//! not go through every entry of the dossier again; a change that another program makes between
//! two lines is noticed by the journal, a file edited by hand is not. The global options of the batch
//! (`--agent`, `--dossier`, `--project`, `--team`, `--dry-run`) fill in what a line leaves out.
//! The commands `batch` and `edit` are refused in a batch.
//!
//! The batch stops at the first line whose command fails and returns that error with the number
//! of lines that were done; the lines before it stay written and the lines after it do not run.
//! A dossier on a server is reached over ssh: the file has to be on the server too.

use crate::cli::{Cli, Command, Global, run_command};
use crate::error::{Code, Error, Result};
use crate::output::Output;
use crate::store;
use clap::Parser;
use serde_json::json;
use std::io::Read;

/// The arguments of `batch`.
#[derive(clap::Args, Debug)]
pub struct Args {
    /// A file of JSON lines, one command per line as an array of its words, such as
    /// ["link", "DEC-012", "FND-007"]; - reads standard input
    #[arg(long, value_name = "file")]
    pub from: String,
}

/// One checked line: its number in the file and its parsed command line.
struct Line {
    number: usize,
    cli: Cli,
}

/// The text of the input: standard input for `-`, else the file.
fn read_input(from: &str) -> Result<String> {
    if from == "-" {
        let mut text = String::new();
        std::io::stdin()
            .read_to_string(&mut text)
            .map_err(|error| Error::new(Code::Io, format!("standard input: {error}")))?;
        return Ok(text);
    }
    std::fs::read_to_string(from).map_err(|error| {
        let code = if error.kind() == std::io::ErrorKind::NotFound {
            Code::NotFound
        } else {
            Code::Io
        };
        Error::new(code, format!("{from}: {error}"))
    })
}

/// The words of every line that is not blank, with the line's number; the first line that is not
/// a JSON array of strings is a `Code::Parse` error.
fn words_of(text: &str) -> Result<Vec<(usize, Vec<String>)>> {
    let mut lines = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let number = index + 1;
        if line.trim().is_empty() {
            continue;
        }
        let words: Vec<String> = serde_json::from_str(line.trim_start_matches('\u{feff}'))
            .map_err(|_| {
                Error::new(
                    Code::Parse,
                    format!("line {number}: not a JSON array of strings"),
                )
            })?;
        lines.push((number, words));
    }
    Ok(lines)
}

/// The name of a command that a batch refuses, None for every other command.
fn refused(command: &Command) -> Option<&'static str> {
    match command {
        Command::Batch(_) => Some("batch"),
        Command::Edit(_) => Some("edit"),
        _ => None,
    }
}

/// Parses one line as a command line, fills in the global options the line leaves out from the
/// batch's, and refuses a command that cannot run in a batch.
fn parse_line(number: usize, words: &[String], g: &Global) -> Result<Cli> {
    let mut argv = vec!["dossier".to_string()];
    argv.extend(words.iter().cloned());
    let mut cli = Cli::try_parse_from(argv).map_err(|error| {
        let message = error.to_string();
        let first = message.lines().next().unwrap_or("");
        let first = first.strip_prefix("error: ").unwrap_or(first);
        Error::new(Code::Usage, format!("line {number}: {first}"))
    })?;
    if let Some(name) = refused(&cli.command) {
        return Err(Error::new(
            Code::Usage,
            format!("line {number}: {name} cannot run in a batch"),
        ));
    }
    let own = &mut cli.global;
    if own.agent.is_none() {
        own.agent = g.agent.clone();
    }
    if own.dossier.is_none() {
        own.dossier = g.dossier.clone();
    }
    if own.project.is_none() {
        own.project = g.project.clone();
    }
    own.team |= g.team;
    own.dry_run |= g.dry_run;
    Ok(cli)
}

/// The first line of a text.
fn first_line(text: &str) -> &str {
    text.lines().next().unwrap_or("")
}

/// Runs `batch`: reads and checks the whole file, then runs its commands in order through
/// `run_command`, each as it would run alone. Stops at the first command that fails: the error has
/// its code and says how many lines were done. The text has one line per command, `<command>:
/// <first line of its text>`, then `<N> lines done`; the data is `{"done": N, "results": [{"line",
/// "command", "data"}]}`; a warning of a command is passed on as `line <n>: <warning>`.
pub fn run(args: &Args, g: &Global) -> Result<Output> {
    let text = read_input(&args.from)?;
    let mut lines = Vec::new();
    for (number, words) in words_of(&text)? {
        lines.push(Line {
            number,
            cli: parse_line(number, &words, g)?,
        });
    }
    let total = lines.len();
    // The lines keep one snapshot of the entries instead of reading the dossier for each (issue #2).
    let _snapshot = store::trust_snapshot();
    let mut texts = Vec::new();
    let mut results = Vec::new();
    let mut warnings = Vec::new();
    for (done, line) in lines.iter().enumerate() {
        let (command, result) = run_command(&line.cli, &Ok(None));
        match result {
            Ok(output) => {
                texts.push(format!("{command}: {}", first_line(&output.text)));
                results.push(json!({
                    "line": line.number,
                    "command": command,
                    "data": output.data,
                }));
                for warning in output.warnings {
                    warnings.push(format!("line {}: {warning}", line.number));
                }
            }
            Err(error) => {
                return Err(Error::new(
                    error.code,
                    format!(
                        "line {} ({command}): {}; {done} of {total} lines done before it, none after it ran",
                        line.number, error.message
                    ),
                ));
            }
        }
    }
    texts.push(format!("{total} lines done"));
    let mut output = Output::with(texts.join("\n"), json!({"done": total, "results": results}));
    output.warnings = warnings;
    Ok(output)
}
