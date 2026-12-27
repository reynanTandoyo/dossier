//! Helpers that several files of the `used` tests share: the files, the journal and the team
//! dossier of the `used` tests.

#![allow(dead_code)]

use crate::common::Project;
use dossier::config;
use dossier::entry::Entry;
use dossier::journal::Record;
use std::path::{Path, PathBuf};

/// The fixed clock of `common::Project`, as it appears in history and journal lines.
pub const WHEN: &str = "2026-11-20T10:00:00+01:00";

/// Invented contents of the files of the tests.
pub const MODEL: &str = "invented model data\n";

pub const RESULT: &str = "time;value\n0;1\n1;2\n";

/// The usage record `id`, parsed.
pub fn entry_of(project: &Project, id: &str) -> Entry {
    let text = std::fs::read_to_string(project.entry_file(id))
        .unwrap_or_else(|error| panic!("reading {id}: {error}"));
    Entry::parse(&text).expect("the record parses")
}

/// The journal records about the file list of task T-001, oldest first.
pub fn list_journal(project: &Project) -> Vec<Record> {
    project
        .entry_journal()
        .into_iter()
        .filter(|record| record.id == "FILES-T-001")
        .collect()
}

/// The (event, detail) of the journal records of `id`, oldest first.
pub fn journal_of(project: &Project, id: &str) -> Vec<(String, String)> {
    project
        .entry_journal()
        .into_iter()
        .filter(|record| record.id == id)
        .map(|record| (record.event, record.detail))
        .collect()
}

/// The number of files in the usage folder: 0 when the folder does not exist.
pub fn usage_files(project: &Project) -> usize {
    let folder = project.root().join("DOSSIER").join("usage");
    std::fs::read_dir(folder).map_or(0, |entries| entries.flatten().count())
}

/// Writes the invented model and result files of the tests into the project folder.
pub fn write_files(project: &Project) {
    project.write("sim/m.sim", MODEL);
    project.write("out.csv", RESULT);
}

/// Makes the project name the team dossier at `team` in its `team` setting, with / as separator.
pub fn link(project: &Project, team: &Path) {
    let stored = team.to_string_lossy().replace('\\', "/");
    config::set_value(
        &project.root().join("DOSSIER"),
        "team",
        &format!("\"{stored}\""),
    )
    .expect("the project's team");
}

/// A team dossier made as anna in a folder of its own (`init --team-dossier --code TEAM`), with
/// `members` as its members, and the project linked to it. Returns the folder that holds the team
/// dossier (it keeps the folder alive) and the team's DOSSIER folder.
pub fn team_for(project: &Project, members: &[&str]) -> (tempfile::TempDir, PathBuf) {
    let folder = tempfile::TempDir::new().expect("a temporary folder for the team");
    project
        .command("anna", WHEN)
        .current_dir(folder.path())
        .args(["init", "--code", "TEAM", "--team-dossier"])
        .assert()
        .success();
    let team = folder.path().join("DOSSIER");
    let members: Vec<String> = members.iter().map(|member| member.to_string()).collect();
    config::set_list(&team, "members", &members).expect("the team's members");
    link(project, &team);
    (folder, team)
}
