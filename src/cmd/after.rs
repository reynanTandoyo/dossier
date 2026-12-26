//! The `after` command (docs/design.md section 14, R-AGENT-5): a Claude Code hook runs it after a
//! `todo` command, and it prints the dossier's context for that moment. It never fails: every
//! error ends as no output and exit 0. Its text comes from running this program again in the
//! current folder.

use crate::cli::Global;
use crate::cmd::review_task;
use crate::config;
use crate::error::Result;
use crate::find;
use crate::hooks::{self, Found, TodoEvent};
use crate::output::Output;
use crate::role::{self, Role};
use serde_json::Value;
use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};

/// The arguments of `after`: none.
#[derive(clap::Args, Debug)]
pub struct Args {}

/// Runs `after`: reads the Claude Code payload from standard input and, when it holds a todo
/// event, prints the event's text as `hooks::context` gives it. Any other input, and an event
/// with no text, prints nothing and succeeds. In a worker session (R-AGENT-6) a Done or Stuck
/// event has no text, so nothing is printed for it; see `text_of`.
pub fn run(_args: &Args, _g: &Global) -> Result<Output> {
    let payload = read_payload();
    let Some(Found { event, folder }) = hooks::todo_event(&payload) else {
        return Ok(Output::text(""));
    };
    let text = text_of(&event, folder.as_deref());
    if text.is_empty() {
        return Ok(Output::text(""));
    }
    Ok(Output::text(hooks::context(&text)))
}

/// Standard input as text. A read error, or input that is not UTF-8, counts as empty.
fn read_payload() -> String {
    let mut payload = String::new();
    if std::io::stdin().read_to_string(&mut payload).is_err() {
        payload.clear();
    }
    payload
}

/// The text of an event (design.md section 14): the parts that ran, each without its trailing
/// line breaks, joined with one empty line. Empty when no part gives text. In a worker session
/// (R-AGENT-6) Done and Stuck give no text, because a worker records nothing and the planner
/// reviews the task; Claimed gives its text in every session. `folder` is the folder the command
/// changed to before the event; None for the current one.
fn text_of(event: &TodoEvent, folder: Option<&Path>) -> String {
    if role::current() == Role::Worker && !matches!(event, TodoEvent::Claimed(_)) {
        return String::new();
    }
    let parts = match event {
        TodoEvent::Claimed(id) => vec![own(folder, &["brief", "--task", id.as_str()])],
        TodoEvent::Done(id) => vec![
            done_text(folder, id),
            usage_reminder(folder, id),
            open_investigations(folder, id),
        ],
        TodoEvent::Stuck(id) => vec![Some(stuck_text(id))],
    };
    parts
        .into_iter()
        .flatten()
        .map(|part| part.trim_end().to_string())
        .filter(|part| !part.is_empty())
        .collect::<Vec<String>>()
        .join("\n\n")
}

/// The standard output of this program run with `args` in `folder`, else in the current folder,
/// with standard input empty and standard error captured. None unless it started and ended with
/// exit 0.
fn own(folder: Option<&Path>, args: &[&str]) -> Option<String> {
    let program = std::env::current_exe().ok()?;
    let mut command = Command::new(program);
    if let Some(folder) = folder {
        command.current_dir(folder);
    }
    let output = command.args(args).stdin(Stdio::null()).output().ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).into_owned())
}

/// The `data` member of the JSON standard output of this program run with `args`. None unless the
/// run ends with exit 0 and its output is JSON with that member.
fn data_of(folder: Option<&Path>, args: &[&str]) -> Option<Value> {
    let text = own(folder, args)?;
    let mut value: Value = serde_json::from_str(&text).ok()?;
    value.get_mut("data").map(Value::take)
}

/// The lines for a finished task (R-AGENT-5): its title with the entries recorded for it, the
/// commands for a lesson and for a dead end, and where the full text and the drafting rules are.
/// None when `review-task` does not answer.
fn done_text(folder: Option<&Path>, id: &str) -> Option<String> {
    let data = data_of(folder, &["review-task", id, "--json"])?;
    let title = data
        .get("todo")
        .and_then(|todo| todo.get("title"))
        .and_then(Value::as_str)
        .unwrap_or_default();
    let recorded: Vec<String> = data
        .get("entries")
        .and_then(Value::as_array)
        .map(|entries| entries.iter().filter_map(id_of).collect())
        .unwrap_or_default();
    let recorded = if recorded.is_empty() {
        "nothing yet".to_string()
    } else {
        recorded.join(", ")
    };
    let [lesson, dead_end] = review_task::example_commands(id);
    Some(format!(
        "{id} is done: {title}. Recorded for it: {recorded}\n\
         Something learned that would change a later project? {lesson}\n\
         Something that did not work? {dead_end}\n\
         Task text and drafting rules: dossier review-task {id}"
    ))
}

/// The reminder that a finished task has no usage record: given when `list --kind usage` answers
/// with an empty `data` for the task. None when it does not answer, when the task has a record, or
/// when the dossier found from the current folder is a code project (R-CODE-5), which has no
/// simulation runs to record.
fn usage_reminder(folder: Option<&Path>, id: &str) -> Option<String> {
    if in_code_project(folder) {
        return None;
    }
    let data = data_of(
        folder,
        &["list", "--kind", "usage", "--task", id, "--all", "--json"],
    )?;
    data.as_array()?.is_empty().then(|| {
        format!(
            "No usage record for {id}: if software was used, record it with dossier used <software> --version <v> --task {id}"
        )
    })
}

/// Whether the dossier found from `folder`, else from the current folder, is a code project
/// (format.md §19). False when no dossier is found or its settings do not load.
fn in_code_project(folder: Option<&Path>) -> bool {
    folder
        .map(Path::to_path_buf)
        .or_else(|| std::env::current_dir().ok())
        .and_then(|cwd| find::find(&cwd, None).ok())
        .and_then(|dossier| config::load(&dossier).ok())
        .is_some_and(|cfg| cfg.code_project)
}

/// The lines for the investigations of a finished task that are still open (design.md section 15,
/// R-INV-9): one for each open investigation whose `task` is the task, then one for each other
/// open investigation that has an attempt naming the task. Each investigation is named once.
/// None when there is none.
fn open_investigations(folder: Option<&Path>, id: &str) -> Option<String> {
    let mut chosen = list_ids(
        folder,
        &[
            "list",
            "--kind",
            "investigation",
            "--task",
            id,
            "--state",
            "open",
            "--json",
        ],
    );
    let open = list_ids(
        folder,
        &[
            "list",
            "--kind",
            "investigation",
            "--state",
            "open",
            "--json",
        ],
    );
    for attempted in attempted_ids(folder, id) {
        if open.contains(&attempted) && !chosen.contains(&attempted) {
            chosen.push(attempted);
        }
    }
    (!chosen.is_empty()).then(|| {
        chosen
            .iter()
            .map(|investigation| open_line(investigation))
            .collect::<Vec<String>>()
            .join("\n")
    })
}

/// The `id` of each row of the listing run with `args`, in the order it gives. Empty when the run
/// fails or its data is not an array.
fn list_ids(folder: Option<&Path>, args: &[&str]) -> Vec<String> {
    data_of(folder, args)
        .as_ref()
        .and_then(Value::as_array)
        .map(|rows| rows.iter().filter_map(id_of).collect())
        .unwrap_or_default()
}

/// The IDs of the investigations that have an attempt naming `task`: the rows of its history that
/// have an attempt number, in the order of the history (a row may repeat an ID). Empty when
/// `history` fails.
fn attempted_ids(folder: Option<&Path>, task: &str) -> Vec<String> {
    data_of(folder, &["history", task, "--json"])
        .as_ref()
        .and_then(|data| data.get("entries"))
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter(|row| row.get("attempt").is_some_and(Value::is_number))
                .filter_map(id_of)
                .collect()
        })
        .unwrap_or_default()
}

/// The `id` text of a row of a listing or of the history, when it has one.
fn id_of(row: &Value) -> Option<String> {
    row.get("id")?.as_str().map(str::to_string)
}

/// The line that asks for the result of an open investigation (design.md section 15).
fn open_line(id: &str) -> String {
    format!(
        "{id} is still open: record the result with dossier tried {id} \"<what was tried>\" --worked, --failed or --unclear, or close it with dossier solved {id} \"<what solved it>\""
    )
}

/// The text for a task that was given back: what to record, so that the planner finds it.
fn stuck_text(id: &str) -> String {
    format!(
        "{id} was given back. Record what was missing or did not work, so that the planner finds it: dossier found \"<what was tried>\" --dead-end --task {id}, or dossier assume \"<what was assumed>\" --reason \"<why>\" --task {id}, or open an investigation: dossier problem \"<what goes wrong>\" --task {id}"
    )
}
