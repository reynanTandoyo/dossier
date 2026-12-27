//! Runs the built program for `init --team-dossier`: the folders and settings of a new team
//! dossier, and its first member.
//! Each test runs in its own temporary project folder with the clock fixed; the names and texts
//! are invented.

mod common;
#[path = "support/init.rs"]
mod support;

use predicates::str::contains;
use std::path::Path;
use support::{NOW, TEAM_NOW, empty_project, init, init_with, journal_of, settings};

#[test]
fn team_dossier_creates_the_team_folders_and_the_state_folder_only() {
    let folder = tempfile::tempdir().unwrap();
    init(folder.path(), &["--code", "P-001", "--team-dossier"]).success();
    let dossier = folder.path().join("DOSSIER");
    for name in ["lessons", "howtos", "tools", ".state"] {
        assert!(dossier.join(name).is_dir(), "{name} is missing");
    }
    for name in ["decisions", "assumptions", "findings", "usage"] {
        assert!(!dossier.join(name).exists(), "{name} must not be there");
    }
}

#[test]
fn team_dossier_settings_say_kind_team_right_after_the_code() {
    let folder = tempfile::tempdir().unwrap();
    init(folder.path(), &["--code", "P-001", "--team-dossier"]).success();
    assert!(
        settings(folder.path()).starts_with("format = 1\ncode = \"P-001\"\nkind = \"team\"\n"),
        "{}",
        settings(folder.path())
    );
    let cfg = dossier::config::load(&folder.path().join("DOSSIER")).unwrap();
    assert_eq!(cfg.kind, "team");
    assert_eq!(cfg.code, "P-001");
    assert!(!cfg.code_project);
}

#[test]
fn team_dossier_state_folder_has_a_gitignore_for_the_lock_the_holder_and_shown() {
    let folder = tempfile::tempdir().unwrap();
    init(folder.path(), &["--code", "P-001", "--team-dossier"]).success();
    let ignore = folder
        .path()
        .join("DOSSIER")
        .join(".state")
        .join(".gitignore");
    assert_eq!(
        std::fs::read_to_string(ignore).unwrap(),
        "write.lock\nholder.json\nshown/\n"
    );
}

#[test]
fn team_dossier_says_so_on_its_first_line() {
    let folder = tempfile::tempdir().unwrap();
    let out = init(folder.path(), &["--code", "P-001", "--team-dossier"])
        .success()
        .get_output()
        .stdout
        .clone();
    let text = String::from_utf8(out).unwrap();
    assert_eq!(text.lines().next(), Some("created the team dossier P-001"));
}

#[test]
fn team_dossier_journal_line_names_the_team_dossier_and_the_agent() {
    let folder = tempfile::tempdir().unwrap();
    init_with(
        folder.path(),
        &[("DOSSIER_AGENT", "anna")],
        &["--code", "P-001", "--team-dossier"],
    )
    .success();
    let records = journal_of(folder.path());
    assert_eq!(records.len(), 1);
    let record = &records[0];
    assert_eq!(record.time, NOW);
    assert_eq!(record.name, "anna");
    assert_eq!(record.person, "anna");
    assert_eq!(record.command, "init");
    assert_eq!(record.id, "DOSSIER");
    assert_eq!(record.event, "created");
    assert_eq!(record.detail, "team dossier, code P-001");
}

#[test]
fn team_dossier_with_code_project_is_refused_and_nothing_is_created() {
    let folder = tempfile::tempdir().unwrap();
    init(
        folder.path(),
        &["--code", "P-001", "--team-dossier", "--code-project"],
    )
    .code(1)
    .stderr(contains(
        "error: a team dossier is not a code project: drop --code-project or --team-dossier",
    ));
    assert!(!folder.path().join("DOSSIER").exists());
}

#[test]
fn a_refused_team_dossier_as_json_gives_the_bad_value_name() {
    let folder = tempfile::tempdir().unwrap();
    init(
        folder.path(),
        &[
            "--code",
            "P-001",
            "--team-dossier",
            "--code-project",
            "--json",
        ],
    )
    .code(1)
    .stdout(contains("\"ok\":false"))
    .stdout(contains("\"code\":\"BAD_VALUE\""));
    assert!(!folder.path().join("DOSSIER").exists());
}

#[test]
fn a_project_dossier_has_no_kind_line_and_a_state_gitignore_for_the_session_files() {
    let folder = tempfile::tempdir().unwrap();
    init(folder.path(), &["--code", "P-001"]).success();
    let dossier = folder.path().join("DOSSIER");
    assert!(!settings(folder.path()).contains("kind ="));
    assert_eq!(
        std::fs::read_to_string(dossier.join(".state").join(".gitignore")).unwrap(),
        "write.lock\nholder.json\nshown/\n"
    );
    let cfg = dossier::config::load(&dossier).unwrap();
    assert_eq!(cfg.kind, "project");
}

#[cfg(unix)]
#[test]
fn on_linux_the_team_dossier_ignore_file_is_group_writable() {
    use std::os::unix::fs::PermissionsExt;
    let folder = tempfile::tempdir().unwrap();
    init(folder.path(), &["--code", "P-001", "--team-dossier"]).success();
    let ignore = folder
        .path()
        .join("DOSSIER")
        .join(".state")
        .join(".gitignore");
    let mode = std::fs::metadata(&ignore).unwrap().permissions().mode() & 0o7777;
    assert_eq!(mode, 0o664);
}

/// `init --team-dossier --code TEAM` run as `agent` ("" = no name) in `folder`, not yet checked.
fn init_team_as(folder: &Path, agent: &str) -> assert_cmd::assert::Assert {
    empty_project()
        .command(agent, TEAM_NOW)
        .current_dir(folder)
        .args(["init", "--team-dossier", "--code", "TEAM"])
        .assert()
}

#[test]
fn a_new_team_dossier_lists_its_creator_as_the_first_member() {
    let folder = tempfile::tempdir().unwrap();
    init_team_as(folder.path(), "anna").success();
    assert!(
        settings(folder.path()).contains("kind = \"team\"\nmembers = [\"anna\"]\n"),
        "{}",
        settings(folder.path())
    );
    let cfg = dossier::config::load(&folder.path().join("DOSSIER")).unwrap();
    assert_eq!(cfg.members, ["anna"]);
}

#[test]
fn the_person_of_an_llm_name_is_the_first_member_of_a_new_team_dossier() {
    let folder = tempfile::tempdir().unwrap();
    init_team_as(folder.path(), "anna - claude").success();
    let cfg = dossier::config::load(&folder.path().join("DOSSIER")).unwrap();
    assert_eq!(cfg.members, ["anna"]);
}

#[test]
fn the_agent_option_names_the_first_member_before_the_environment() {
    let folder = tempfile::tempdir().unwrap();
    init_with(
        folder.path(),
        &[("DOSSIER_AGENT", "anna")],
        &["--team-dossier", "--code", "TEAM", "--agent", "ben"],
    )
    .success();
    let cfg = dossier::config::load(&folder.path().join("DOSSIER")).unwrap();
    assert_eq!(cfg.members, ["ben"]);
}

#[test]
fn anna_can_add_ben_as_a_member_of_the_team_dossier_she_made() {
    let folder = tempfile::tempdir().unwrap();
    init_team_as(folder.path(), "anna").success();
    empty_project()
        .command("anna", TEAM_NOW)
        .current_dir(folder.path())
        .args(["team", "member", "add", "ben"])
        .assert()
        .success()
        .stdout(contains("added member ben"));
    let cfg = dossier::config::load(&folder.path().join("DOSSIER")).unwrap();
    assert_eq!(cfg.members, ["anna", "ben"]);
}

#[test]
fn a_new_team_dossier_without_a_name_has_no_member_and_says_how_to_add_one() {
    let folder = tempfile::tempdir().unwrap();
    init_team_as(folder.path(), "")
        .success()
        .stderr(contains(
            "warning: no name given, so the team dossier has no member",
        ))
        .stderr(contains("team member add"));
    assert!(
        !settings(folder.path()).contains("members"),
        "{}",
        settings(folder.path())
    );
    let cfg = dossier::config::load(&folder.path().join("DOSSIER")).unwrap();
    assert!(cfg.members.is_empty());
}

#[test]
fn a_project_dossier_gets_no_members_line_even_when_anna_makes_it() {
    let folder = tempfile::tempdir().unwrap();
    init_with(
        folder.path(),
        &[("DOSSIER_AGENT", "anna")],
        &["--code", "P-001"],
    )
    .success();
    assert!(
        !settings(folder.path()).contains("members"),
        "{}",
        settings(folder.path())
    );
}

#[test]
fn a_team_dossier_dry_run_creates_nothing() {
    let folder = tempfile::tempdir().unwrap();
    init(
        folder.path(),
        &["--code", "TEAM", "--team-dossier", "--dry-run"],
    )
    .success()
    .stdout(contains("dry run: team dossier TEAM would be created"))
    .stderr(contains("warning: dry run: would create"))
    .stderr(contains("lessons"))
    .stderr(contains(".gitignore"));
    assert_eq!(std::fs::read_dir(folder.path()).unwrap().count(), 0);
}
