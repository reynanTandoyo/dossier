//! Helpers that several files of the `brief` tests share: the project with entries, the team
//! dossier, digests and topics of the `brief` tests.

#![allow(dead_code)]

use crate::common::Project;
use std::path::PathBuf;

/// The fixed clock of these tests (the same as crate::common::Project uses).
pub const NOW: &str = "2026-11-20T10:00:00+01:00";

/// An ssh connection string as sshd sets SSH_CONNECTION (invented addresses).
pub const SSH: &str = "10.0.0.5 50000 10.0.0.9 22";

/// Runs `brief` with `extra` arguments as anna at the fixed clock and returns the standard
/// output. The variable SSH_CONNECTION is removed, unless `ssh` gives it a value.
pub fn brief(project: &Project, extra: &[&str], ssh: Option<&str>) -> String {
    let mut command = project.command("anna", NOW);
    command.env_remove("SSH_CONNECTION");
    if let Some(connection) = ssh {
        command.env("SSH_CONNECTION", connection);
    }
    let output = command
        .arg("brief")
        .args(extra)
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    String::from_utf8(output).expect("the standard output is UTF-8")
}

/// A project with one approved decision, one open assumption, one approved finding, one
/// approved lesson and one draft lesson written by ben-codex.
pub fn project_with_entries() -> Project {
    let project = Project::new();
    project
        .run(
            "anna",
            &[
                "decide",
                "Run the last speedline points transient.",
                "--reason",
                "Steady runs stall before the transient run does.",
                "--title",
                "Transient speedline points",
            ],
        )
        .success();
    project
        .run(
            "anna",
            &[
                "assume",
                "The inlet profile is uniform.",
                "--reason",
                "No measured profile was delivered.",
                "--title",
                "Uniform inlet profile",
            ],
        )
        .success();
    project
        .run(
            "anna",
            &[
                "found",
                "The steady run stalled at the lowest mass flow.",
                "--title",
                "Steady run stalls at low flow",
            ],
        )
        .success();
    project
        .run(
            "anna",
            &[
                "learn",
                "Steady mixing-plane runs overpredict the stall margin.",
                "--valid-for",
                "Transonic front stages.",
                "--evidence",
                "Speedline comparison, section 4.2.",
                "--confidence",
                "simulated",
                "--title",
                "Mixing-plane stall margin",
            ],
        )
        .success();
    project
        .run(
            "ben-codex",
            &[
                "learn",
                "A coarse mesh overpredicts the stall margin.",
                "--valid-for",
                "Coarse meshes only.",
                "--evidence",
                "An invented mesh study.",
                "--confidence",
                "guess",
                "--title",
                "Coarse mesh margin draft",
            ],
        )
        .success();
    project
}

/// Invented text for the parts of a team lesson.
pub const VALID_FOR: &str = "An invented rig with a tip Mach number above 1.1.";

pub const EVIDENCE: &str = "An invented comparison of two speedlines, section 1.";

/// A team dossier made for a project test, and the project names it. `dossier` is the team's
/// DOSSIER folder; `_folder` keeps the temporary folder that holds it alive.
pub struct Team {
    pub _folder: tempfile::TempDir,
    pub dossier: PathBuf,
}

/// Makes the team dossier with `init --team-dossier --code TEAM` run as anna in a second temporary
/// folder, makes anna its member, and names it in the settings of `project` (with `/` as the
/// separator, so that the TOML text needs no escapes).
pub fn with_team(project: &Project) -> Team {
    let folder = tempfile::tempdir().expect("a temporary team folder");
    project
        .command("anna", NOW)
        .current_dir(folder.path())
        .args(["init", "--code", "TEAM", "--team-dossier"])
        .assert()
        .success();
    let dossier = folder.path().join("DOSSIER");
    dossier::config::set_list(&dossier, "members", &["anna".to_string()])
        .expect("the member is set");
    let stored = dossier.display().to_string().replace('\\', "/");
    dossier::config::set_value(
        &project.root().join("DOSSIER"),
        "team",
        &format!("\"{stored}\""),
    )
    .expect("the team is named");
    Team {
        _folder: folder,
        dossier,
    }
}

/// Runs `args` against the team dossier as `agent` at the time `now`, from the project folder.
pub fn in_team(
    project: &Project,
    team: &Team,
    agent: &str,
    now: &str,
    args: &[&str],
) -> assert_cmd::assert::Assert {
    project
        .command(agent, now)
        .arg("--dossier")
        .arg(&team.dossier)
        .args(args)
        .assert()
}

/// Writes a lesson into the team dossier with `learn`: approved when anna writes it, a draft when
/// her LLM does (`agent` "anna - claude"). Returns the assertion of the command.
pub fn learn_in_team(
    project: &Project,
    team: &Team,
    agent: &str,
    now: &str,
    statement: &str,
    title: &str,
    machine: &str,
) -> assert_cmd::assert::Assert {
    in_team(
        project,
        team,
        agent,
        now,
        &[
            "learn",
            statement,
            "--valid-for",
            VALID_FOR,
            "--evidence",
            EVIDENCE,
            "--confidence",
            "measured",
            "--title",
            title,
            "--machine",
            machine,
        ],
    )
}

/// Sets the project's tags: the machine "axial compressor" and the software "ExampleSolver".
pub fn tag_project(project: &Project) {
    let path = "DOSSIER/dossier.toml";
    let text = project
        .read(path)
        .replace("machine = []\n", "machine = [\"axial compressor\"]\n")
        .replace("software = []\n", "software = [\"ExampleSolver\"]\n");
    assert!(text.contains("machine = [\"axial compressor\"]"), "{text}");
    project.write(path, &text);
}

/// `brief` as anna at the time `now`, its standard output.
pub fn brief_now(project: &Project, now: &str) -> String {
    let mut command = project.command("anna", now);
    command.env_remove("SSH_CONNECTION");
    let output = command
        .arg("brief")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    String::from_utf8(output).expect("the standard output is UTF-8")
}

/// `status --since last` as anna at `now`: the marker of anna is written then.
pub fn mark_seen(project: &Project, now: &str) {
    project
        .run_at("anna", now, &["status", "--since", "last"])
        .success();
}

/// Writes a digest of `milestone` as the file the `digest` command writes (format.md §32): the
/// command is not built yet, so the test writes the file itself. `status` is `approved` or
/// `draft`, `tasks` the comma-separated tasks of the milestone, and `summary` the lines of the
/// Summary section. An approved digest is in force from NOW.
pub fn write_digest(
    project: &Project,
    id: &str,
    status: &str,
    milestone: &str,
    tasks: &str,
    summary: &str,
) {
    let approval = if status == "approved" {
        format!("- approved: {NOW} by anna\n- valid-from: {NOW}\n")
    } else {
        String::new()
    };
    let text = format!(
        "<!-- dossier-format: 1 -->\n\
         # {id} · Summary of {milestone}\n\
         \n\
         - kind: digest\n\
         - status: {status}\n\
         - created: {NOW}\n\
         - author: anna-claude\n\
         {approval}\
         - milestone: {milestone}\n\
         - tasks: {tasks}\n\
         - history: {NOW} anna-claude: created\n\
         \n\
         ## Summary\n\
         \n\
         {summary}\n"
    );
    let name = format!("{id}-summary-of-{}.md", milestone.to_lowercase());
    project.write(&format!("DOSSIER/digests/{name}"), &text);
}

/// Runs `commands` as `agent` in one start of the program (`dossier batch`), each given as its
/// words. The entries are those of the same commands run one by one.
pub fn batch(project: &Project, agent: &str, commands: impl IntoIterator<Item = Vec<String>>) {
    let lines: String = commands
        .into_iter()
        .map(|words| format!("{}\n", serde_json::json!(words)))
        .collect();
    project
        .command(agent, NOW)
        .args(["batch", "--from", "-"])
        .write_stdin(lines)
        .assert()
        .success();
}

/// Decides `count` invented decisions as anna, numbered from 1, each with a title, a decision and
/// a reason.
pub fn decide_numbered(project: &Project, count: usize) {
    let decide = |number| {
        vec![
            "decide".to_string(),
            format!("Decision number {number} of the invented project."),
            "--reason".to_string(),
            format!("Reason number {number} of the invented project."),
            "--title".to_string(),
            format!("Decision {number}"),
        ]
    };
    batch(project, "anna", (1..=count).map(decide));
}
