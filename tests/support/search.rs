//! Helpers that several files of the `search` tests share: entries, the linked team dossier and
//! the glossary of the `search` tests.

#![allow(dead_code)]

use crate::common::Project;

/// The fixed clock of the runs, as `common::Project` uses it.
pub const NOW: &str = "2026-11-20T10:00:00+01:00";

/// A later time than the fixed clock, for entries that must sort after the others.
pub const LATER: &str = "2026-11-21T09:00:00+01:00";

/// The IDs at the start of the result lines of `stdout`, in order. A result line has two spaces
/// after its ID; the count line has none, and a linked line starts with two spaces.
pub fn result_ids(stdout: &str) -> Vec<String> {
    stdout
        .lines()
        .filter(|line| !line.starts_with("  ") && line.contains("  "))
        .filter_map(|line| line.split("  ").next())
        .map(str::to_string)
        .collect()
}

/// A team dossier in a folder of its own, with a space and a non-ASCII letter in its name. It is
/// made with `init --team-dossier`, anna is its only member, and the project names it as its team.
/// Returns the folder that holds the team's DOSSIER: the test keeps it alive.
pub fn linked_team(project: &Project) -> tempfile::TempDir {
    let team = tempfile::Builder::new()
        .prefix("Team Ärger ")
        .tempdir()
        .expect("a temporary team folder");
    project
        .command("anna", NOW)
        .current_dir(team.path())
        .args(["init", "--code", "TEAM", "--team-dossier"])
        .assert()
        .success();
    let team_dossier = team.path().join("DOSSIER");
    dossier::config::set_list(&team_dossier, "members", &["anna".to_string()])
        .expect("anna is a member of the team");
    dossier::config::set_value(
        &project.root().join("DOSSIER"),
        "team",
        &format!("\"{}\"", stored_path(&team_dossier)),
    )
    .expect("the project names its team");
    team
}

/// A path as the settings store it: with / for every separator. The caller adds the quotes.
pub fn stored_path(path: &std::path::Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

/// A lesson that anna learns in the team dossier at `now`, with the statement given. The team's
/// folder is the working folder, so the command finds the team's DOSSIER.
pub fn learn_in_team(team: &tempfile::TempDir, project: &Project, now: &str, statement: &str) {
    project
        .command("anna", now)
        .current_dir(team.path())
        .args([
            "learn",
            statement,
            "--valid-for",
            "Transonic front stages",
            "--evidence",
            "Report section 4.2",
            "--confidence",
            "measured",
        ])
        .assert()
        .success();
}
