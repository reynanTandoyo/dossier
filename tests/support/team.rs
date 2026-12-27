//! Helpers that several files of the `team` tests share: the team dossiers and settings of the
//! `team` tests.

#![allow(dead_code)]

use crate::common::Project;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// The fixed clock of `common::Project`.
pub const NOW: &str = "2026-11-20T10:00:00+01:00";

/// A team dossier made by anna in a folder of its own, with anna as its member. `dir` keeps the
/// folder alive; `dossier` is its DOSSIER folder.
pub struct Team {
    pub dir: tempfile::TempDir,
    pub dossier: PathBuf,
}

/// Makes a team dossier with `init --team-dossier --code TEAM` run as anna in a second folder,
/// then adds anna to its members (the team's settings are set by the tests, not by `team`).
pub fn team_dossier(project: &Project) -> Team {
    let dir = tempfile::Builder::new()
        .prefix("Team Äpfel ")
        .tempdir()
        .expect("a temporary team folder");
    project
        .command("anna", NOW)
        .current_dir(dir.path())
        .args(["init", "--team-dossier", "--code", "TEAM"])
        .assert()
        .success();
    let dossier = dir.path().join("DOSSIER");
    dossier::config::set_list(&dossier, "members", &["anna".to_string()])
        .expect("anna is a member of the team");
    Team { dir, dossier }
}

/// The records of the project's journal, oldest first, settings events included.
pub fn journal(project: &Project) -> Vec<dossier::journal::Record> {
    dossier::journal::read(&project.root().join("DOSSIER").join(".state"))
        .expect("the journal reads")
}

/// The settings of a DOSSIER folder, as text.
pub fn settings_of(dossier: &Path) -> String {
    std::fs::read_to_string(dossier.join("dossier.toml")).expect("the settings read")
}

/// A list of strings, as the settings hold it.
pub fn owned(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| value.to_string()).collect()
}

/// The records of the team dossier's journal, oldest first.
pub fn team_journal(team: &Team) -> Vec<dossier::journal::Record> {
    dossier::journal::read(&team.dossier.join(".state")).expect("the team's journal reads")
}

/// Whether git runs here. Without git the git test does nothing, as the tests of tx do.
pub fn git_runs() -> bool {
    Command::new("git")
        .arg("--version")
        .stdin(Stdio::null())
        .output()
        .is_ok_and(|output| output.status.success())
}

/// Runs git in `dir` with `args`, and returns its standard output without the line end. Panics
/// when git fails.
pub fn git_out(dir: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .stdin(Stdio::null())
        .output()
        .expect("git runs");
    assert!(
        output.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout)
        .expect("git's output is UTF-8")
        .trim_end()
        .to_string()
}

/// The project's team dossier, linked as anna. Returns the team dossier with its members.
pub fn linked_team(project: &Project) -> Team {
    let team = team_dossier(project);
    project
        .run(
            "anna",
            &["team", "use", &team.dossier.display().to_string()],
        )
        .success();
    team
}
