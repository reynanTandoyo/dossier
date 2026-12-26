//! Usage errors: a command line that cannot be read gives one line that names its cause
//! (R-OUT-8). clap prints the cause first and a general hint last, over several lines, so a
//! reader who sees only the last line does not learn what was wrong.

use crate::cli::Cli;
use clap::CommandFactory;

/// The commands whose entry must name a topic when an LLM writes it (R-TOPIC-3) and that have an
/// argument clap requires.
const NEEDS_TOPIC: [&str; 6] = ["decide", "assume", "found", "learn", "howto", "problem"];

/// One line: the cause, a similar name if clap knows one, the usage and where the help is. When a
/// required argument is missing it also names what only an LLM must add (R-OUT-9), so that the next
/// try is not refused for that. `command` is the command of the line, None when it holds none;
/// `args` are the words of the line (`args[0]` is the program).
pub fn line(error: &clap::Error, command: Option<&str>, args: &[String]) -> String {
    let text = error.to_string();
    let mut line = cause(&text);
    if let Some(tip) = text
        .lines()
        .filter_map(|line| line.trim().strip_prefix("tip: "))
        .find(|tip| tip.contains("similar"))
    {
        line.push_str(&format!(" ({tip})"));
    }
    if let Some(usage) = text.lines().find_map(|line| line.strip_prefix("Usage: ")) {
        let usage = usage.trim().replacen("dossier.exe", "dossier", 1);
        line.push_str(&format!("; usage: {usage}"));
    }
    if let Some(command) = command
        && error.kind() == clap::error::ErrorKind::MissingRequiredArgument
    {
        let needed = llm_needs(command, args);
        if !needed.is_empty() {
            line.push_str(&format!("; an LLM also needs {}", needed.join(" ")));
        }
    }
    let help = match command {
        Some(command) => format!("dossier {command} --help"),
        None => "dossier --help".to_string(),
    };
    line.push_str(&format!("; help: {help}"));
    line
}

/// The options that `command` needs from an LLM and that the line does not have.
fn llm_needs(command: &str, args: &[String]) -> Vec<&'static str> {
    let has = |option: &str| {
        args.iter()
            .take_while(|word| *word != "--")
            .any(|word| word.split('=').next() == Some(option))
    };
    let mut needed = Vec::new();
    if command == "decide" && !has("--said-by") {
        needed.push("--said-by <PERSON>");
    }
    if NEEDS_TOPIC.contains(&command) && !has("--topic") {
        needed.push("--topic <TOPIC>");
    }
    needed
}

/// What was wrong: the lines before the first blank one, as one line. The list of all commands
/// is left out.
fn cause(text: &str) -> String {
    let mut lines = text
        .lines()
        .map(str::trim)
        .take_while(|line| !line.is_empty())
        .filter(|line| !line.starts_with("[subcommands:"));
    let first = lines.next().unwrap_or("");
    let first = first.strip_prefix("error: ").unwrap_or(first);
    let rest: Vec<&str> = lines.collect();
    if rest.is_empty() {
        return first.to_string();
    }
    let separator = if first.ends_with(':') { ", " } else { " " };
    format!("{first} {}", rest.join(separator))
}

/// The command of a command line (`args[0]` is the program), without parsing the line: the first
/// word that names a command and is not an option or the value of a global option.
pub fn command_name(args: &[String]) -> Option<String> {
    let cli = Cli::command();
    let takes_value = |word: &str| {
        word.strip_prefix("--").is_some_and(|name| {
            cli.get_arguments()
                .any(|arg| arg.get_long() == Some(name) && arg.get_action().takes_values())
        })
    };
    let mut words = args.iter().skip(1);
    while let Some(word) = words.next() {
        if word == "--" {
            return None;
        }
        if takes_value(word) {
            words.next();
        } else if let Some(command) = cli.find_subcommand(word) {
            return Some(command.get_name().to_string());
        }
    }
    None
}

/// Whether `--json` stands in the command line, before a `--`.
pub fn wants_json(args: &[String]) -> bool {
    args.iter()
        .skip(1)
        .take_while(|word| *word != "--")
        .any(|word| word == "--json")
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    fn words(line: &[&str]) -> Vec<String> {
        std::iter::once("dossier")
            .chain(line.iter().copied())
            .map(str::to_string)
            .collect()
    }

    /// The message for a command line that cannot be read.
    fn message(args: &[&str]) -> String {
        let args = words(args);
        let error = Cli::try_parse_from(&args).expect_err("a line that cannot be read");
        let text = line(&error, command_name(&args).as_deref(), &args);
        assert!(!text.contains(['\n', '\r']), "more than one line: {text:?}");
        text
    }

    #[test]
    fn a_missing_option_is_named() {
        assert_eq!(
            message(&["decide", "x"]),
            "the following required arguments were not provided: --reason <REASON>; \
             usage: dossier decide --reason <REASON> <DECISION>; \
             an LLM also needs --said-by <PERSON> --topic <TOPIC>; help: dossier decide --help"
        );
    }

    #[test]
    fn what_an_llm_must_add_is_named_unless_the_line_has_it() {
        let text = message(&["decide", "x", "--topic", "rig"]);
        assert!(
            text.contains("; an LLM also needs --said-by <PERSON>; help"),
            "{text}"
        );
        let text = message(&["decide", "x", "--topic=rig", "--said-by", "anna"]);
        assert!(!text.contains("an LLM"), "{text}");
        let text = message(&["learn", "x"]);
        assert!(
            text.contains("; an LLM also needs --topic <TOPIC>; help"),
            "{text}"
        );
        let text = message(&["link", "DEC-001"]);
        assert!(!text.contains("an LLM"), "{text}");
        let text = message(&["decide", "x", "--no-such-option"]);
        assert!(!text.contains("an LLM"), "{text}");
    }

    #[test]
    fn an_option_with_fixed_values_names_them() {
        let text = message(&["learn", "x"]);
        let values = "--confidence <measured|simulated|experience|guess>";
        assert_eq!(text.matches(values).count(), 2, "{text}");
        let text = message(&["add"]);
        assert!(
            text.contains("<decision|assumption|finding|lesson>"),
            "{text}"
        );
    }

    #[test]
    fn two_missing_arguments_are_both_named() {
        let text = message(&["decide"]);
        assert!(text.contains(": --reason <REASON>, <DECISION>;"), "{text}");
    }

    #[test]
    fn an_unknown_option_is_named_and_the_usage_names_the_missing_one() {
        let text = message(&["decide", "x", "--evidence", "y"]);
        assert!(
            text.starts_with("unexpected argument '--evidence' found; usage: "),
            "{text}"
        );
        assert!(text.contains("--reason <REASON>"), "{text}");
        assert!(!text.contains("as a value"), "{text}");
    }

    #[test]
    fn a_similar_option_and_a_similar_command_are_suggested() {
        let text = message(&["decide", "x", "--topc", "process", "--reason", "r"]);
        assert!(text.contains("'--topc' found (a similar"), "{text}");
        assert!(text.contains("'--topic'"), "{text}");
        let text = message(&["decid", "x"]);
        assert!(text.contains("'decid'"), "{text}");
        assert!(text.contains("'decide'"), "{text}");
        assert!(text.ends_with("; help: dossier --help"), "{text}");
    }

    #[test]
    fn a_line_without_a_command_does_not_list_every_command() {
        let text = message(&["--json"]);
        assert!(!text.contains("[subcommands"), "{text}");
    }

    #[test]
    fn a_word_with_a_line_break_stays_on_one_line() {
        message(&["link", "DEC-001", "DEC-002", "a\nb"]);
        message(&["link", "DEC-001", "DEC-002", "a\r\n\r\nb"]);
    }

    #[test]
    fn the_command_is_found_behind_global_options() {
        let name = |args: &[&str]| command_name(&words(args));
        assert_eq!(name(&["decide", "x"]).as_deref(), Some("decide"));
        assert_eq!(
            name(&["--agent", "list", "--json", "found", "x"]).as_deref(),
            Some("found")
        );
        assert_eq!(name(&["--agent=list", "found"]).as_deref(), Some("found"));
        assert_eq!(name(&["--", "decide"]), None);
        assert_eq!(name(&["decid"]), None);
        assert_eq!(name(&[]), None);
    }

    #[test]
    fn json_is_wanted_only_before_two_dashes() {
        assert!(wants_json(&words(&["decide", "x", "--json"])));
        assert!(!wants_json(&words(&["decide", "--", "--json"])));
        assert!(!wants_json(&words(&["decide", "x"])));
    }
}
