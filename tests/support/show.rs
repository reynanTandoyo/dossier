//! Helpers that several files of the `show` tests share: entries written by hand and the team
//! dossier of the `show` tests.

#![allow(dead_code)]

use crate::common::Project;
use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};

/// Invented text for the parts of a lesson.
pub const STATEMENT: &str =
    "Steady runs with a mixing-plane interface overpredict the stall margin.";

pub const VALID_FOR: &str = "An invented test rig with a tip Mach number above 1.1.";

pub const EVIDENCE: &str = "An invented comparison of two speedlines, section 1.";

pub const LESSON_TITLE: &str = "Steady mixing-plane runs overpredict stall margin";

/// The fixed clock of `common::Project`, and a later run a day after it: a review date of the
/// fixed day is due then.
pub const NOW: &str = "2026-11-20T10:00:00+01:00";

pub const NEXT_DAY: &str = "2026-11-21T09:00:00+01:00";

/// The file text of the entry with `id`.
pub fn text_of(project: &Project, id: &str) -> String {
    fs::read_to_string(project.entry_file(id)).expect("the entry file")
}

/// Records a lesson as `agent`: approved when a person writes it, a draft when an LLM does.
/// Returns the standard output of `learn`.
pub fn learn_by(project: &Project, agent: &str) -> String {
    project.stdout(
        agent,
        &[
            "learn",
            STATEMENT,
            "--valid-for",
            VALID_FOR,
            "--evidence",
            EVIDENCE,
            "--confidence",
            "simulated",
            "--title",
            LESSON_TITLE,
        ],
    )
}

/// The data of `show <id> --json`, parsed. Asserts the envelope says it succeeded.
pub fn show_data(project: &Project, id: &str) -> Value {
    let stdout = project.stdout("anna", &["show", id, "--json"]);
    let envelope: Value = serde_json::from_str(stdout.trim()).expect("one line of JSON");
    assert_eq!(envelope["schema"], "dossier.show.v1");
    assert_eq!(envelope["ok"], true);
    assert_eq!(envelope["warnings"], json!([]));
    envelope["data"].clone()
}

/// An invented finding written by hand, with the given status line and extra field lines.
pub fn hand_written_finding(id: &str, status: &str, extra: &str) -> String {
    format!(
        "<!-- dossier-format: 1 -->\n# {id} · An invented finding\n\n- kind: finding\n- status: {status}\n- created: 2026-11-20T10:00:00+01:00\n- author: anna\n{extra}- history: 2026-11-20T10:00:00+01:00 anna: created\n\n## Observation\n\nAn invented observation.\n"
    )
}

/// A team dossier made by `init --team-dossier --code TEAM` in a folder of its own, whose name has
/// a space and an umlaut, run as anna, with anna as its member. Returns the folder (it keeps the
/// folder alive) and the DOSSIER folder in it.
pub fn team_dossier(project: &Project) -> (tempfile::TempDir, PathBuf) {
    let folder = tempfile::Builder::new()
        .prefix("Team Äpfel ")
        .tempdir()
        .expect("a temporary team folder");
    project
        .command("anna", NOW)
        .current_dir(folder.path())
        .args(["init", "--team-dossier", "--code", "TEAM"])
        .assert()
        .success();
    let dossier = folder.path().join("DOSSIER");
    dossier::config::set_list(&dossier, "members", &["anna".to_string()])
        .expect("anna is a member of the team");
    (folder, dossier)
}

/// Makes the project link to the team dossier at `team`, as `team use` does.
pub fn link(project: &Project, team: &Path) {
    project.stdout("anna", &["team", "use", &team.display().to_string()]);
}

/// Gives the project one confidential term, so that a team write from it passes the check of
/// R-CONF-2. The term is used by no other test text.
pub fn with_confidential_term(project: &Project) {
    project.stdout("anna", &["confidential", "add", "NT-999"]);
}

/// The file text of the entry `id` in the team dossier at `dossier`.
pub fn team_text(dossier: &Path, id: &str) -> String {
    let item = dossier::store::get(dossier, id).expect("the team entry");
    String::from_utf8(item.raw).expect("the entry file is UTF-8")
}
