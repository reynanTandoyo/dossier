//! Runs the built program for `agents`, `help agents`, `help worker` and `help planner`: the rules
//! block in AGENTS.md, and the rules text. No dossier is needed; each test runs in its own
//! temporary folder. In a project,
//! writing the block is recorded in the journal with who and when (D29).

mod common;

use assert_cmd::Command;
use common::Project;
use predicates::str::{contains, starts_with};
use std::path::Path;

/// The fixed clock of the journal tests (25 characters, with a T).
const WHEN: &str = "2026-11-21T09:30:00+01:00";

/// The skill file, relative to the folder the program runs in.
const SKILL: &str = ".claude/skills/dossier/SKILL.md";

/// The program run in `folder` with `args`, not yet checked.
fn dossier(folder: &Path, args: &[&str]) -> assert_cmd::assert::Assert {
    Command::cargo_bin("dossier")
        .unwrap()
        .current_dir(folder)
        .args(args)
        .assert()
}

/// The text of AGENTS.md in `folder`.
fn agents_md(folder: &Path) -> String {
    std::fs::read_to_string(folder.join("AGENTS.md")).unwrap()
}

/// The journal records of the dossier of `project`, oldest first.
fn journal_of(project: &Project) -> Vec<dossier::journal::Record> {
    dossier::journal::read(&project.root().join("DOSSIER").join(".state")).unwrap()
}

/// A code project: `init --code P-002 --code-project` run in a temporary folder of its own.
fn code_project() -> Project {
    let project = Project {
        dir: tempfile::tempdir().unwrap(),
    };
    project
        .run("anna", &["init", "--code", "P-002", "--code-project"])
        .success();
    project
}

#[test]
fn help_agents_prints_the_heading_of_the_rules() {
    let folder = tempfile::tempdir().unwrap();
    dossier(folder.path(), &["help", "agents"])
        .success()
        .stdout(starts_with("# Working with the dossier\n"));
}

#[test]
fn help_agents_prints_at_most_eight_lines() {
    let folder = tempfile::tempdir().unwrap();
    let output = dossier(folder.path(), &["help", "agents"])
        .success()
        .get_output()
        .stdout
        .clone();
    let text = String::from_utf8(output).expect("the standard output is UTF-8");
    assert!(
        text.lines().count() <= 8,
        "help agents prints {} lines; the limit is 8",
        text.lines().count()
    );
}

#[test]
fn help_planner_tells_the_llm_to_give_a_topic_and_a_code_pointer() {
    let folder = tempfile::tempdir().unwrap();
    dossier(folder.path(), &["help", "planner"])
        .success()
        .stdout(contains("`--topic`"))
        .stdout(contains("`--code`"));
}

#[test]
fn help_planner_tells_the_llm_to_give_tags_and_to_reuse_them() {
    let folder = tempfile::tempdir().unwrap();
    dossier(folder.path(), &["help", "planner"])
        .success()
        .stdout(contains("two to five tags with `--tags`"))
        .stdout(contains("Reuse the tags already in use"))
        .stdout(contains("dossier topics --tags"));
}

#[test]
fn help_planner_tells_the_llm_that_a_tag_may_be_a_search_word_the_text_lacks() {
    let folder = tempfile::tempdir().unwrap();
    dossier(folder.path(), &["help", "planner"])
        .success()
        .stdout(contains("word that people would search with"));
}

#[test]
fn help_planner_tells_the_llm_to_revisit_settle_check_sweep_and_link() {
    let folder = tempfile::tempdir().unwrap();
    dossier(folder.path(), &["help", "planner"])
        .success()
        .stdout(contains("--revisit-if"))
        .stdout(contains("--settle-by"))
        .stdout(contains("--check"))
        .stdout(contains("dossier checked"))
        .stdout(contains("dossier sweep"))
        .stdout(contains("--as refines|contradicts|distinct"));
}

#[test]
fn help_planner_tells_the_llm_to_run_the_report_for_an_overview() {
    let folder = tempfile::tempdir().unwrap();
    dossier(folder.path(), &["help", "planner"])
        .success()
        .stdout(contains("dossier report --html --open"));
}

#[test]
fn help_planner_tells_the_llm_to_run_names_check_before_a_commit() {
    let folder = tempfile::tempdir().unwrap();
    dossier(folder.path(), &["help", "planner"])
        .success()
        .stdout(contains("dossier names-check"))
        .stdout(contains("--install-hook"));
}

#[test]
fn help_planner_tells_the_llm_to_add_an_agreed_topic_with_said_by() {
    let folder = tempfile::tempdir().unwrap();
    dossier(folder.path(), &["help", "planner"])
        .success()
        .stdout(contains("topics add"))
        .stdout(contains("--said-by"));
}

#[test]
fn help_planner_tells_the_llm_to_hand_over_and_to_take_over_with_said_by() {
    let folder = tempfile::tempdir().unwrap();
    dossier(folder.path(), &["help", "planner"])
        .success()
        .stdout(contains("dossier handover"))
        .stdout(contains("dossier takeover"))
        .stdout(contains("--said-by"));
}

#[test]
fn help_planner_tells_the_llm_to_run_its_persons_decision_with_said_by() {
    let folder = tempfile::tempdir().unwrap();
    let output = dossier(folder.path(), &["help", "planner"])
        .success()
        .get_output()
        .stdout
        .clone();
    let text = String::from_utf8(output).expect("the standard output is UTF-8");
    assert!(text.contains("dossier approve <ID> --said-by <person>"));
    assert!(text.contains("never ask your person to type a dossier command"));
    assert!(!text.contains("Never approve, reject, retire or remove"));
}

#[test]
fn help_agents_as_json_gives_the_rules_text() {
    let folder = tempfile::tempdir().unwrap();
    dossier(folder.path(), &["help", "agents", "--json"])
        .success()
        .stdout(contains("\"schema\":\"dossier.help.v1\""))
        .stdout(contains("\"rules\":\"# Working with the dossier"));
}

#[test]
fn help_worker_prints_the_worker_text_in_at_most_seven_lines() {
    let folder = tempfile::tempdir().unwrap();
    let output = dossier(folder.path(), &["help", "worker"])
        .success()
        .get_output()
        .stdout
        .clone();
    let text = String::from_utf8(output).expect("the standard output is UTF-8");
    assert!(text.starts_with("# Worker rules (dossier help worker)\n"));
    assert!(
        text.lines().count() <= 7,
        "help worker prints {} lines; the limit is 7",
        text.lines().count()
    );
}

#[test]
fn help_planner_in_an_empty_folder_holds_decide_used_and_the_worker_marker() {
    let folder = tempfile::tempdir().unwrap();
    dossier(folder.path(), &["help", "planner"])
        .success()
        .stdout(starts_with("# Planner rules (dossier help planner)\n"))
        .stdout(contains("dossier decide"))
        .stdout(contains("dossier used"))
        .stdout(contains("DOSSIER_ROLE=worker"));
}

#[test]
fn help_planner_in_a_code_project_holds_decide_and_leaves_out_runs_and_confidential_terms() {
    let project = code_project();
    let text = project.stdout("anna", &["help", "planner"]);
    assert!(text.contains("dossier decide"));
    assert!(!text.contains("dossier used"));
    assert!(!text.contains("confidential"));
}

#[test]
fn help_planner_as_json_gives_the_rules_in_its_data() {
    let folder = tempfile::tempdir().unwrap();
    let output = dossier(folder.path(), &["help", "planner", "--json"])
        .success()
        .get_output()
        .stdout
        .clone();
    let value: serde_json::Value = serde_json::from_slice(&output).expect("the output is JSON");
    assert!(value["data"]["rules"].is_string());
}

#[test]
fn check_fails_before_install_and_names_the_command() {
    let folder = tempfile::tempdir().unwrap();
    dossier(folder.path(), &["agents", "check"])
        .code(1)
        .stderr(contains("run: dossier agents install --yes"));
    assert!(!folder.path().join("AGENTS.md").exists());
}

#[test]
fn install_without_yes_changes_nothing() {
    let folder = tempfile::tempdir().unwrap();
    dossier(folder.path(), &["agents", "install"])
        .success()
        .stdout(contains(
            "would write the rules block to AGENTS.md; add --yes",
        ));
    assert!(!folder.path().join("AGENTS.md").exists());
}

#[test]
fn install_with_dry_run_writes_nothing() {
    let folder = tempfile::tempdir().unwrap();
    dossier(folder.path(), &["agents", "install", "--yes", "--dry-run"])
        .success()
        .stdout(contains(
            "dry run: would write the rules block to AGENTS.md",
        ));
    assert!(!folder.path().join("AGENTS.md").exists());
}

#[test]
fn install_with_yes_writes_the_block_and_check_then_succeeds() {
    let folder = tempfile::tempdir().unwrap();
    dossier(folder.path(), &["agents", "install", "--yes"])
        .success()
        .stdout(contains("AGENTS.md: rules block written"));
    assert!(agents_md(folder.path()).contains("<!-- dossier:begin -->"));
    assert!(agents_md(folder.path()).contains("<!-- dossier:end -->"));
    dossier(folder.path(), &["agents", "check"])
        .success()
        .stdout(contains("AGENTS.md: rules block is current"));
}

#[test]
fn check_as_json_reports_current() {
    let folder = tempfile::tempdir().unwrap();
    dossier(folder.path(), &["agents", "install", "--yes"]).success();
    dossier(folder.path(), &["agents", "check", "--json"])
        .success()
        .stdout(contains("\"current\":true"));
}

#[test]
fn a_line_written_before_install_is_still_there_afterwards() {
    let folder = tempfile::tempdir().unwrap();
    std::fs::write(
        folder.path().join("AGENTS.md"),
        "# Project\n\nKeep this line.\n",
    )
    .unwrap();
    dossier(folder.path(), &["agents", "install", "--yes"]).success();
    let text = agents_md(folder.path());
    assert!(text.starts_with("# Project\n\nKeep this line.\n"));
    assert!(text.contains("<!-- dossier:begin -->"));
    dossier(folder.path(), &["agents", "check"]).success();
}

#[test]
fn installing_twice_changes_nothing_the_second_time() {
    let folder = tempfile::tempdir().unwrap();
    dossier(folder.path(), &["agents", "install", "--yes"]).success();
    let once = agents_md(folder.path());
    dossier(folder.path(), &["agents", "install", "--yes"]).success();
    assert_eq!(agents_md(folder.path()), once);
}

#[test]
fn agents_without_an_action_is_a_usage_error() {
    let folder = tempfile::tempdir().unwrap();
    dossier(folder.path(), &["agents"]).code(2);
}

#[test]
fn unknown_help_topic_is_a_usage_error() {
    let folder = tempfile::tempdir().unwrap();
    dossier(folder.path(), &["help", "nothing"])
        .code(2)
        .stderr(contains("unknown help topic 'nothing'"));
}

#[test]
fn a_code_project_block_leaves_out_runs_and_confidential_terms_and_check_is_current() {
    let project = code_project();
    project
        .run("anna", &["agents", "install", "--yes"])
        .success()
        .stdout(contains("AGENTS.md: rules block written"));
    let text = project.read("AGENTS.md");
    assert!(text.contains("<!-- dossier:begin -->"));
    assert!(!text.contains("dossier used"));
    assert!(!text.contains("confidential"));
    project
        .run("anna", &["agents", "check"])
        .success()
        .stdout(contains("AGENTS.md: rules block is current"));
}

#[test]
fn the_block_holds_the_common_rules_only() {
    let project = Project::new();
    project
        .run("anna", &["agents", "install", "--yes"])
        .success();
    let text = project.read("AGENTS.md");
    assert!(text.contains("dossier help worker"));
    assert!(text.contains("dossier help planner"));
    assert!(!text.contains("dossier used"));
    assert!(!text.contains("dossier decide"));
}

#[test]
fn writing_the_rules_block_in_a_project_adds_one_journal_line_with_who_and_when() {
    let project = Project::new();
    let before = journal_of(&project).len();
    project
        .run_at("anna", WHEN, &["agents", "install", "--yes"])
        .success()
        .stdout(contains("AGENTS.md: rules block written"));

    let records = journal_of(&project);
    assert_eq!(records.len(), before + 1);
    let change = records.last().unwrap();
    assert_eq!(change.id, "AGENTS");
    assert_eq!(change.event, "changed");
    assert_eq!(change.command, "agents");
    assert_eq!(change.detail, "rules block written");
    assert_eq!(change.name, "anna");
    assert_eq!(change.person, "anna");
    assert!(!change.llm);
    assert_eq!(change.time, WHEN);
}

#[test]
fn an_llm_writing_the_rules_block_is_recorded_as_an_llm_of_its_person() {
    let project = Project::new();
    project
        .run_at("anna - claude", WHEN, &["agents", "install", "--yes"])
        .success();

    let records = journal_of(&project);
    let change = records.last().unwrap();
    assert_eq!(change.id, "AGENTS");
    assert_eq!(change.name, "anna - claude");
    assert_eq!(change.person, "anna");
    assert!(change.llm);
}

#[test]
fn a_person_writing_the_rules_block_is_recorded_as_that_person() {
    let project = Project::new();
    project
        .run_at("anna", WHEN, &["agents", "install", "--yes"])
        .success();

    let records = journal_of(&project);
    let change = records.last().unwrap();
    assert_eq!(change.id, "AGENTS");
    assert_eq!(change.name, "anna");
    assert_eq!(change.person, "anna");
    assert!(!change.llm);
}

#[test]
fn without_yes_or_with_dry_run_no_journal_line_is_added() {
    let project = Project::new();
    let before = journal_of(&project).len();
    project
        .run_at("anna", WHEN, &["agents", "install"])
        .success();
    project
        .run_at("anna", WHEN, &["agents", "install", "--yes", "--dry-run"])
        .success();
    assert_eq!(journal_of(&project).len(), before);
    assert!(!project.root().join("AGENTS.md").exists());
}

#[test]
fn install_without_a_dossier_writes_the_block_and_creates_no_state_folder() {
    let folder = tempfile::tempdir().unwrap();
    dossier(folder.path(), &["agents", "install", "--yes"])
        .success()
        .stdout(contains("AGENTS.md: rules block written"));
    assert!(agents_md(folder.path()).contains("<!-- dossier:begin -->"));
    assert!(!folder.path().join("DOSSIER").exists());
    assert!(!folder.path().join(".state").exists());
}

/// The journal lines of the project's dossier with the ID SKILL, oldest first.
fn skill_records(project: &Project) -> Vec<dossier::journal::Record> {
    journal_of(project)
        .into_iter()
        .filter(|record| record.id == "SKILL")
        .collect()
}

#[test]
fn a_block_of_version_1_2_fails_check_and_install_renews_it_and_keeps_the_other_lines() {
    let folder = tempfile::tempdir().unwrap();
    let old = "# Project\n\nKeep this line.\n\n<!-- dossier:begin -->\n# Working with the dossier\n\n- Start a session with `dossier brief`.\n<!-- dossier:end -->\n\nNotes after the block.\n";
    std::fs::write(folder.path().join("AGENTS.md"), old).unwrap();
    dossier(folder.path(), &["agents", "check"])
        .code(1)
        .stderr(contains("run: dossier agents install --yes"));
    dossier(folder.path(), &["agents", "install", "--yes"])
        .success()
        .stdout(contains("AGENTS.md: rules block written"));
    dossier(folder.path(), &["agents", "check"]).success();
    let text = agents_md(folder.path());
    let (before, rest) = text.split_once("<!-- dossier:begin -->\n").unwrap();
    let (_, after) = rest.split_once("<!-- dossier:end -->\n").unwrap();
    assert_eq!(before, "# Project\n\nKeep this line.\n\n");
    assert_eq!(after, "\nNotes after the block.\n");
    assert!(text.contains("dossier help worker"));
    assert!(!text.contains("- Start a session with"));
}

#[test]
fn install_renews_an_out_of_date_skill_file_and_journals_it() {
    let project = Project::new();
    project.write(SKILL, "old skill text\n");
    project
        .run("anna", &["agents", "install", "--yes"])
        .success()
        .stdout(contains(
            "AGENTS.md: rules block written\n.claude/skills/dossier/SKILL.md: skill written",
        ));
    assert_eq!(project.read(SKILL), dossier::agents::skill());
    let records = skill_records(&project);
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].detail, "skill written");
}

#[test]
fn install_without_a_skill_file_creates_no_claude_folder() {
    let folder = tempfile::tempdir().unwrap();
    dossier(folder.path(), &["agents", "install", "--yes"])
        .success()
        .stdout(contains("AGENTS.md: rules block written"));
    assert!(!folder.path().join(".claude").exists());
}

#[test]
fn check_fails_on_an_out_of_date_skill_file_and_names_it() {
    let folder = tempfile::tempdir().unwrap();
    dossier(folder.path(), &["agents", "install", "--yes"]).success();
    let skill = folder.path().join(".claude/skills/dossier");
    std::fs::create_dir_all(&skill).unwrap();
    std::fs::write(skill.join("SKILL.md"), "old skill text\n").unwrap();
    dossier(folder.path(), &["agents", "check"])
        .code(1)
        .stderr(contains(
            ".claude/skills/dossier/SKILL.md is out of date; run: dossier agents install --yes",
        ));
}

#[test]
fn install_as_json_says_whether_the_skill_was_renewed() {
    let folder = tempfile::tempdir().unwrap();
    dossier(folder.path(), &["agents", "install", "--yes", "--json"])
        .success()
        .stdout(contains("\"written\":true"))
        .stdout(contains("\"skill\":false"));
    let skill = folder.path().join(".claude/skills/dossier");
    std::fs::create_dir_all(&skill).unwrap();
    std::fs::write(skill.join("SKILL.md"), "old skill text\n").unwrap();
    dossier(folder.path(), &["agents", "install", "--yes", "--json"])
        .success()
        .stdout(contains("\"skill\":true"));
}

#[test]
fn help_without_a_topic_lists_every_command_in_order() {
    let folder = tempfile::tempdir().unwrap();
    let output = Command::cargo_bin("dossier")
        .unwrap()
        .current_dir(folder.path())
        .arg("help")
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    let names: Vec<&str> = stdout
        .lines()
        .map(|line| line.split_whitespace().next().unwrap())
        .collect();
    assert_eq!(
        names,
        [
            "init",
            "where",
            "people",
            "add",
            "decide",
            "found",
            "learn",
            "assume",
            "set",
            "retitle",
            "link",
            "edit",
            "show",
            "list",
            "search",
            "history",
            "prune",
            "diff",
            "restore",
            "log",
            "review-task",
            "drafts",
            "approve",
            "reject",
            "supersede",
            "retire",
            "remove",
            "reopen",
            "brief",
            "status",
            "report",
            "check",
            "agents",
            "help",
            "pack",
            "unpack",
            "connect",
            "projects",
            "todo",
            "propose",
            "accept",
            "decline",
            "confirm",
            "refute",
            "cleared",
            "value",
            "values",
            "attach",
            "detach",
            "reattach",
            "files",
            "which",
            "used",
            "runs",
            "image",
            "received",
            "delivered",
            "exchange",
            "map",
            "hooks",
            "guard",
            "after",
            "skill",
            "team",
            "confidential",
            "names-check",
            "promote",
            "close",
            "howto",
            "tool",
            "where-used",
            "term",
            "glossary",
            "topics",
            "retag",
            "reviewed",
            "checked",
            "review-folder",
            "review-document",
            "reviewed-document",
            "import",
            "batch",
            "problem",
            "tried",
            "solved",
            "gave-up",
            "take",
            "return",
            "handover",
            "takeover",
            "review-session",
            "session",
            "session-end",
            "digest",
            "story",
            "sweep",
            "export",
            "schema",
        ]
    );
    let first = format!("  {:<12}  Creates the dossier folder here\n", "init");
    assert!(stdout.starts_with(&first), "{stdout}");
}
