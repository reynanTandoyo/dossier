//! Runs the built program inside a linked git worktree: it works on the dossier of the main
//! checkout, so that IDs, the write lock and the journal are in one place (issue #4). The
//! worktree is made with `git worktree add` in a temporary folder whose names hold a space and
//! an umlaut.

mod common;

use common::Project;
use predicates::str::contains;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The fixed clock of these tests.
const NOW: &str = "2026-11-20T10:00:00+01:00";

/// Runs git in `folder`, and fails the test when git fails.
fn git(folder: &Path, args: &[&str]) {
    let output = Command::new("git")
        .current_dir(folder)
        .args([
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .output()
        .expect("git runs");
    assert!(
        output.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// A project that is a git repository with its dossier committed, and a linked worktree of it
/// called `tree ä` next to it. The project folder is `main` inside the temporary folder.
fn with_worktree() -> (Project, PathBuf) {
    let project = Project::new();
    let root = project.root().to_path_buf();
    git(&root, &["init", "-q", "-b", "main"]);
    git(&root, &["add", "DOSSIER"]);
    git(&root, &["commit", "-q", "-m", "start"]);
    let tree = root.join("trees").join("tree ä");
    git(
        &root,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "work",
            &tree.to_string_lossy(),
        ],
    );
    assert!(tree.join("DOSSIER").join("dossier.toml").is_file());
    (project, tree)
}

/// The program run in `folder` as anna, with the fixed clock.
fn run_in(project: &Project, folder: &Path, args: &[&str]) -> assert_cmd::assert::Assert {
    project
        .command("anna", NOW)
        .current_dir(folder)
        .args(args)
        .assert()
}

#[test]
fn where_in_a_worktree_names_the_dossier_of_the_main_checkout() {
    let (project, tree) = with_worktree();
    let output = run_in(&project, &tree, &["where"]).success();
    let text = String::from_utf8(output.get_output().stdout.clone()).unwrap();
    // The dossier is the one of the main checkout, not the copy inside the worktree. A runner may
    // spell the temporary folder in its short 8.3 form, so the folder is not compared in full.
    let line = text
        .lines()
        .find(|line| line.starts_with("dossier: "))
        .unwrap_or("");
    assert!(
        line.ends_with("DOSSIER") && !line.contains("trees"),
        "{text}"
    );
    assert!(
        text.lines()
            .any(|line| line.starts_with("worktree: ") && line.contains("tree ä")),
        "{text}"
    );
}

#[test]
fn where_json_in_a_worktree_has_the_worktree_and_in_the_main_checkout_it_has_none() {
    let (project, tree) = with_worktree();
    let in_tree = run_in(&project, &tree, &["where", "--json"]).success();
    let value: serde_json::Value =
        serde_json::from_slice(&in_tree.get_output().stdout).expect("json");
    // A runner may spell the temporary folder in its short 8.3 form, so only the end is compared.
    let shown = value["data"]["worktree"].as_str().unwrap_or("");
    assert!(shown.ends_with("tree ä"), "{shown}");
    let in_main = run_in(&project, project.root(), &["where", "--json"]).success();
    let value: serde_json::Value =
        serde_json::from_slice(&in_main.get_output().stdout).expect("json");
    assert!(value["data"].get("worktree").is_none());
}

#[test]
fn an_entry_written_in_a_worktree_is_in_the_main_dossier_and_the_ids_go_on_there() {
    let (project, tree) = with_worktree();
    run_in(
        &project,
        &tree,
        &["found", "A pump hums", "--topic", "pumps", "--tags", "pump"],
    )
    .success()
    .stdout(contains("FND-001"));
    // The worktree's own copy of the dossier stays as it was committed.
    let own: usize = std::fs::read_dir(tree.join("DOSSIER").join("findings"))
        .map(|entries| entries.count())
        .unwrap_or(0);
    assert_eq!(own, 0);
    assert!(project.entry_file("FND-001").is_file());
    // The next entry, written in the main checkout, gets the next ID.
    run_in(
        &project,
        project.root(),
        &[
            "found",
            "A valve sticks",
            "--topic",
            "pumps",
            "--tags",
            "valve",
        ],
    )
    .success()
    .stdout(contains("FND-002"));
}

#[test]
fn a_path_typed_in_a_worktree_is_a_path_of_the_main_checkout() {
    let (project, tree) = with_worktree();
    run_in(
        &project,
        &tree,
        &[
            "found",
            "The seal leaks",
            "--topic",
            "pumps",
            "--tags",
            "seal",
            "--code",
            "src/seal.rs",
        ],
    )
    .success();
    run_in(
        &project,
        &tree,
        &[
            "approve",
            "FND-001",
            "--said-by",
            "anna",
            "--agent",
            "anna-claude",
        ],
    )
    .success();
    // Relative to the worktree, absolute in the worktree, and relative from a subfolder.
    for typed in [
        "src/seal.rs".to_string(),
        tree.join("src").join("seal.rs").display().to_string(),
    ] {
        run_in(&project, &tree, &["which", "--binding", &typed])
            .success()
            .stdout(contains("FND-001"));
    }
    let sub = tree.join("src");
    std::fs::create_dir_all(&sub).unwrap();
    run_in(&project, &sub, &["which", "--binding", "seal.rs"])
        .success()
        .stdout(contains("FND-001"));
}

#[test]
fn an_explicit_dossier_is_never_redirected() {
    let (project, tree) = with_worktree();
    let own = tree.join("DOSSIER");
    let output = run_in(
        &project,
        &tree,
        &["where", "--dossier", &own.to_string_lossy()],
    )
    .success();
    let text = String::from_utf8(output.get_output().stdout.clone()).unwrap();
    assert!(
        text.contains(&format!("dossier: {}\n", own.display())),
        "{text}"
    );
    assert!(!text.contains("worktree:"), "{text}");
}

#[test]
fn a_worktree_of_a_main_checkout_without_a_dossier_keeps_its_own() {
    let project = Project::new();
    let root = project.root().to_path_buf();
    git(&root, &["init", "-q", "-b", "main"]);
    git(&root, &["add", "DOSSIER"]);
    git(&root, &["commit", "-q", "-m", "start"]);
    let tree = root.join("trees").join("other");
    git(
        &root,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "work",
            &tree.to_string_lossy(),
        ],
    );
    std::fs::remove_dir_all(root.join("DOSSIER")).unwrap();
    let output = run_in(&project, &tree, &["where"]).success();
    let text = String::from_utf8(output.get_output().stdout.clone()).unwrap();
    assert!(
        text.contains(&format!("dossier: {}\n", tree.join("DOSSIER").display())),
        "{text}"
    );
    assert!(!text.contains("worktree:"), "{text}");
}
