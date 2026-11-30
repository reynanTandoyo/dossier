//! Runs the built program for `names-check` (R-NAMES-2, R-NAMES-3, D69): the added lines of the
//! staged changes are searched for the terms of a private list, as whole words, with the real
//! line numbers; unstaged changes and lines that were not changed are not reported; a term can
//! be allowed for a file; a missing list checks nothing; `--all` checks every tracked file;
//! `--install-hook` writes the pre-commit hook once; and nothing is written to a dossier. Each
//! test makes its own temporary git repository, and every git command and every run of the
//! program takes that folder as its current folder. A test is skipped where git cannot be run.

use std::path::Path;
use std::process::{Command, Stdio};

/// Whether git runs here. The tests return early without it.
fn git_installed() -> bool {
    Command::new("git")
        .arg("--version")
        .stdin(Stdio::null())
        .output()
        .is_ok_and(|output| output.status.success())
}

/// Runs `git <args>` in `dir` with an invented identity and no commit signing, and checks that
/// it succeeds.
fn git(dir: &Path, args: &[&str]) {
    let output = Command::new("git")
        .current_dir(dir)
        .args([
            "-c",
            "user.name=Test Person",
            "-c",
            "user.email=test.person@example.invalid",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .stdin(Stdio::null())
        .output()
        .expect("git runs");
    assert!(
        output.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// A temporary folder with a git repository in it and a list file next to it (not inside it).
struct Repo {
    /// Holds the repository folder and the list; removed on drop.
    base: tempfile::TempDir,
}

impl Repo {
    /// A repository made with `git init`, an empty list.
    fn new() -> Repo {
        let repo = Repo {
            base: tempfile::tempdir().expect("a temporary folder"),
        };
        std::fs::create_dir_all(repo.dir()).expect("repository folder");
        git(&repo.dir(), &["init", "-q"]);
        repo.list("");
        repo
    }

    /// The repository folder.
    fn dir(&self) -> std::path::PathBuf {
        self.base.path().join("work tree")
    }

    /// The list file.
    fn list_file(&self) -> std::path::PathBuf {
        self.base.path().join("names.txt")
    }

    /// Writes the list file.
    fn list(&self, text: &str) {
        std::fs::write(self.list_file(), text).expect("list file");
    }

    /// Writes a file of the repository.
    fn write(&self, name: &str, text: &str) {
        std::fs::write(self.dir().join(name), text).expect("file");
    }

    /// Runs git in the repository.
    fn git(&self, args: &[&str]) {
        git(&self.dir(), args);
    }

    /// The program run in `dir` with the list file of this repository.
    fn command_in(&self, dir: &Path) -> assert_cmd::Command {
        let mut command = assert_cmd::Command::cargo_bin("dossier").expect("the program is built");
        command
            .current_dir(dir)
            .env("DOSSIER_NAMES_FILE", self.list_file())
            .env("DOSSIER_NOW", "2026-11-20T10:00:00+01:00")
            .env("GIT_CEILING_DIRECTORIES", self.base.path())
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .env_remove("GIT_INDEX_FILE")
            .env_remove("DOSSIER_AGENT");
        command
    }

    /// The program run in the repository.
    fn run(&self, args: &[&str]) -> assert_cmd::assert::Assert {
        self.command_in(&self.dir()).args(args).assert()
    }
}

/// The standard output of a finished run, as text.
fn stdout(assert: &assert_cmd::assert::Assert) -> String {
    String::from_utf8_lossy(&assert.get_output().stdout).into_owned()
}

/// The standard error of a finished run, as text.
fn stderr(assert: &assert_cmd::assert::Assert) -> String {
    String::from_utf8_lossy(&assert.get_output().stderr).into_owned()
}

#[test]
fn a_find_in_a_staged_line_is_refused_with_its_path_and_line() {
    if !git_installed() {
        return;
    }
    let repo = Repo::new();
    repo.list("Zebracorp\n");
    repo.write("notes.txt", "we sell to Zebra-Corp\n");
    repo.git(&["add", "notes.txt"]);
    let run = repo.run(&["names-check"]).code(1);
    let message = stderr(&run);
    assert!(message.contains("notes.txt:1: Zebracorp"), "{message}");
    assert!(
        message.contains("1 confidential names found; nothing was committed"),
        "{message}"
    );
}

#[test]
fn a_longer_word_is_not_a_find() {
    if !git_installed() {
        return;
    }
    let repo = Repo::new();
    repo.list("Zebracorp\n");
    repo.write("notes.txt", "zebracorporation\n");
    repo.git(&["add", "notes.txt"]);
    let run = repo.run(&["names-check"]).code(0);
    assert_eq!(
        stdout(&run).trim_end(),
        "no confidential names in the checked lines"
    );
}

#[test]
fn a_term_allowed_for_the_file_is_not_found_there() {
    if !git_installed() {
        return;
    }
    let repo = Repo::new();
    repo.list("Zebracorp | allow: notes.txt\n");
    repo.write("notes.txt", "we sell to Zebra-Corp\n");
    repo.write("other.txt", "we sell to Zebra-Corp\n");
    repo.git(&["add", "notes.txt"]);
    repo.run(&["names-check"]).code(0);
    repo.git(&["add", "other.txt"]);
    let run = repo.run(&["names-check"]).code(1);
    let message = stderr(&run);
    assert!(message.contains("other.txt:1: Zebracorp"), "{message}");
    assert!(!message.contains("notes.txt"), "{message}");
}

#[test]
fn unstaged_changes_and_unchanged_lines_are_not_reported() {
    if !git_installed() {
        return;
    }
    let repo = Repo::new();
    repo.list("Zebracorp\n");
    // A committed file that already holds the term, in a line that stays as it is.
    repo.write("notes.txt", "we sell to Zebra-Corp\nsecond\n");
    repo.git(&["add", "notes.txt"]);
    repo.git(&["commit", "-q", "-m", "first"]);
    // The staged change touches another line; the unstaged change adds a find.
    repo.write("notes.txt", "we sell to Zebra-Corp\nsecond changed\n");
    repo.git(&["add", "notes.txt"]);
    repo.write(
        "notes.txt",
        "we sell to Zebra-Corp\nsecond changed\nzebracorp\n",
    );
    let run = repo.run(&["names-check"]).code(0);
    assert_eq!(
        stdout(&run).trim_end(),
        "no confidential names in the checked lines"
    );
}

#[test]
fn the_line_number_is_the_line_of_the_file() {
    if !git_installed() {
        return;
    }
    let repo = Repo::new();
    repo.list("Zebracorp\n");
    repo.write("notes.txt", "one\ntwo\nthree\nZebra Corp is here\n");
    repo.git(&["add", "notes.txt"]);
    let run = repo.run(&["names-check"]).code(1);
    let message = stderr(&run);
    assert!(message.contains("notes.txt:4: Zebracorp"), "{message}");
    // A change in the middle of a committed file keeps the real number too.
    repo.git(&["commit", "-q", "-m", "first"]);
    repo.write(
        "notes.txt",
        "one\ntwo changed\nthree\nZebra Corp is here\nfive\nsix zebracorp\n",
    );
    repo.git(&["add", "notes.txt"]);
    let run = repo.run(&["names-check"]).code(1);
    let message = stderr(&run);
    assert!(message.contains("notes.txt:6: Zebracorp"), "{message}");
    assert!(!message.contains("notes.txt:4"), "{message}");
}

#[test]
fn a_missing_list_checks_nothing() {
    if !git_installed() {
        return;
    }
    let repo = Repo::new();
    std::fs::remove_file(repo.list_file()).expect("remove the list");
    repo.write("notes.txt", "we sell to Zebra-Corp\n");
    repo.git(&["add", "notes.txt"]);
    let run = repo.run(&["names-check"]).code(0);
    let text = stdout(&run);
    assert!(text.contains("nothing was checked"), "{text}");
    assert!(text.contains("names.txt"), "{text}");
}

#[test]
fn all_finds_a_term_in_a_committed_file() {
    if !git_installed() {
        return;
    }
    let repo = Repo::new();
    repo.list("Zebracorp\n");
    repo.write("notes.txt", "fine\nwe sell to Zebra-Corp\n");
    std::fs::write(repo.dir().join("binary.bin"), [0xff, 0xfe, 0x00, 0x01]).expect("binary file");
    repo.git(&["add", "notes.txt", "binary.bin"]);
    repo.git(&["commit", "-q", "-m", "first"]);
    // Nothing is staged now.
    repo.run(&["names-check"]).code(0);
    let run = repo.run(&["names-check", "--all"]).code(1);
    let message = stderr(&run);
    assert!(message.contains("notes.txt:2: Zebracorp"), "{message}");
    assert!(!message.contains("binary.bin"), "{message}");
}

#[test]
fn install_hook_writes_the_hook_once() {
    if !git_installed() {
        return;
    }
    let repo = Repo::new();
    let run = repo.run(&["names-check", "--install-hook"]).code(0);
    let text = stdout(&run);
    assert!(text.starts_with("wrote "), "{text}");
    let hook = repo.dir().join(".git").join("hooks").join("pre-commit");
    let written = std::fs::read_to_string(&hook).expect("the hook");
    assert_eq!(written, "#!/bin/sh\nexec dossier names-check\n");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&hook)
            .expect("metadata")
            .permissions()
            .mode();
        assert_eq!(mode & 0o111, 0o111);
    }
    std::fs::write(&hook, "#!/bin/sh\necho mine\n").expect("own hook");
    let run = repo.run(&["names-check", "--install-hook"]).code(1);
    let message = stderr(&run);
    assert!(
        message.contains("exists; add the line `dossier names-check` to it"),
        "{message}"
    );
    assert_eq!(
        std::fs::read_to_string(&hook).expect("the hook"),
        "#!/bin/sh\necho mine\n"
    );
}

#[test]
fn outside_a_git_work_tree_it_is_a_usage_error() {
    if !git_installed() {
        return;
    }
    let repo = Repo::new();
    let outside = repo.base.path().join("outside");
    std::fs::create_dir_all(&outside).expect("folder");
    let run = repo
        .command_in(&outside)
        .arg("names-check")
        .assert()
        .code(2);
    let message = stderr(&run);
    assert!(
        message.contains("names-check works in a git work tree"),
        "{message}"
    );
}

#[test]
fn it_writes_no_journal_line_and_no_entry() {
    if !git_installed() {
        return;
    }
    let repo = Repo::new();
    repo.list("Zebracorp\n");
    repo.write("notes.txt", "we sell to Zebra-Corp\n");
    repo.git(&["add", "notes.txt"]);
    repo.run(&["names-check"]).code(1);
    repo.run(&["names-check", "--all"]).code(1);
    repo.run(&["--json", "names-check"]).code(1);
    assert!(!repo.dir().join("DOSSIER").exists());
    let entries: Vec<_> = std::fs::read_dir(repo.dir())
        .expect("read the folder")
        .map(|entry| entry.expect("entry").file_name())
        .collect();
    assert!(
        entries
            .iter()
            .all(|name| name == ".git" || name == "notes.txt"),
        "{entries:?}"
    );
}
