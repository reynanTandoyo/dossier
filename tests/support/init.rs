//! Helpers that several files of the `init` tests share: the runs of `init`, the settings and the
//! team dossier of the `init` tests.

#![allow(dead_code)]

use assert_cmd::Command;
use std::path::{Path, PathBuf};

/// The fixed clock of every test in this file.
pub const NOW: &str = "2026-11-21T09:00:00+01:00";

/// The fixed clock of the `--with-team` tests: the clock of `common::Project`.
pub const TEAM_NOW: &str = "2026-11-20T10:00:00+01:00";

/// `init` with `args` run in `folder` with `vars` set, not yet checked. The agent names are
/// removed from the environment, and the clock is fixed.
pub fn init_with(
    folder: &Path,
    vars: &[(&str, &str)],
    args: &[&str],
) -> assert_cmd::assert::Assert {
    let mut command = Command::cargo_bin("dossier").unwrap();
    command
        .current_dir(folder)
        .env("DOSSIER_NOW", NOW)
        .env_remove("DOSSIER_AGENT")
        .env_remove("TODO_AGENT");
    for (key, value) in vars {
        command.env(key, value);
    }
    command.arg("init").args(args).assert()
}

/// `init` with `args` run in `folder`, not yet checked. See `init_with`.
pub fn init(folder: &Path, args: &[&str]) -> assert_cmd::assert::Assert {
    init_with(folder, &[], args)
}

/// The text of dossier.toml in the dossier of `folder`.
pub fn settings(folder: &Path) -> String {
    std::fs::read_to_string(folder.join("DOSSIER").join("dossier.toml")).unwrap()
}

/// The journal records of the dossier of `folder`, oldest first.
pub fn journal_of(folder: &Path) -> Vec<dossier::journal::Record> {
    dossier::journal::read(&folder.join("DOSSIER").join(".state")).unwrap()
}

/// A folder for a project that has no dossier yet: `common::Project::new` would run `init` in it.
pub fn empty_project() -> crate::common::Project {
    crate::common::Project {
        dir: tempfile::tempdir().unwrap(),
    }
}

/// A team dossier made by anna (`init --team-dossier --code TEAM`) in a folder of its own, whose
/// name has a space and an umlaut. Anna, who made it, is its first member (R-TEAM-7). Returns the
/// folder, which keeps the dossier alive, and the team's DOSSIER folder.
pub fn team_dossier() -> (tempfile::TempDir, PathBuf) {
    let folder = tempfile::Builder::new()
        .prefix("Team Äpfel ")
        .tempdir()
        .unwrap();
    empty_project()
        .command("anna", TEAM_NOW)
        .current_dir(folder.path())
        .args(["init", "--team-dossier", "--code", "TEAM"])
        .assert()
        .success();
    let dossier = folder.path().join("DOSSIER");
    (folder, dossier)
}

/// A path as dossier.toml and the team's register store it: with / separators.
pub fn slashed(path: &Path) -> String {
    path.to_str().unwrap().replace('\\', "/")
}

/// The team's projects.md as text, or nothing while the team has no such file yet.
pub fn projects_of(team: &Path) -> String {
    std::fs::read_to_string(team.join("projects.md")).unwrap_or_default()
}
