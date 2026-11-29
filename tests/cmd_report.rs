//! Runs the built program for `report --html` (R-REPORT-1, R-REPORT-4, R-REPORT-5, D66): the page
//! is written to DOSSIER/.state/report/index.html with a `.gitignore` of its own, or to `--out`;
//! the path is printed; without `--html` the command is a usage error; `--json` gives the path and
//! the size; the journal and the entry files stay as they were; `--dry-run` writes nothing; a
//! second run overwrites the page; and a page written with `--out` into a git work tree that does
//! not ignore it gives a warning. What the sections of the page show is tested with the sections.
//! Each test runs in its own temporary project folder with the clock fixed by `common::Project`.

mod common;

use common::Project;
use predicates::prelude::PredicateBooleanExt;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The warning of R-REPORT-4.
const NOT_FOR_COMMIT: &str =
    "the page holds the entries of this project and is not meant to be committed";

/// Invented decision and reason.
const TITLE: &str = "Seal clearance fixed at two millimetres";
const REASON: &str = "An invented reason: the tighter gap leaked less in the rig.";

/// A project with one decision.
fn project() -> Project {
    let project = Project::new();
    project.stdout("anna", &["decide", TITLE, "--reason", REASON]);
    project
}

/// The path that `report --html` prints: the standard output without its line break.
fn printed(project: &Project, args: &[&str]) -> String {
    project.stdout("anna", args).trim_end().to_string()
}

/// The default page, relative to the project folder, with the separators of the platform.
fn default_page() -> PathBuf {
    Path::new("DOSSIER")
        .join(".state")
        .join("report")
        .join("index.html")
}

/// Every file of the DOSSIER folder outside `.state/report`, by path, with its bytes.
fn snapshot(project: &Project) -> BTreeMap<PathBuf, Vec<u8>> {
    let dossier = project.root().join("DOSSIER");
    let mut files = BTreeMap::new();
    let mut folders = vec![dossier.clone()];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder).expect("a readable folder") {
            let path = entry.expect("a folder entry").path();
            if path.ends_with(Path::new(".state").join("report")) {
                continue;
            }
            if path.is_dir() {
                folders.push(path);
            } else {
                let bytes = std::fs::read(&path).expect("a readable file");
                files.insert(path, bytes);
            }
        }
    }
    files
}

/// Whether `git` can be run.
fn git_works() -> bool {
    std::process::Command::new("git")
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success())
}

/// An empty git repository in a temporary folder.
fn git_repo() -> tempfile::TempDir {
    let dir = tempfile::TempDir::new().expect("a temporary folder");
    let status = std::process::Command::new("git")
        .args(["init", "-q"])
        .arg(dir.path())
        .status()
        .expect("git runs");
    assert!(status.success(), "git init failed");
    dir
}

#[test]
fn report_writes_the_page_and_its_gitignore_and_prints_the_path() {
    let project = project();
    let path = printed(&project, &["report", "--html"]);
    let expected_end = Path::new(".state").join("report").join("index.html");
    assert!(
        path.ends_with(&expected_end.display().to_string()),
        "the printed path: {path}"
    );
    let page = std::fs::read_to_string(&path).expect("the page exists");
    assert!(page.starts_with("<!doctype html>"));
    assert!(page.contains("<title>P-001 · overview</title>"));
    assert_eq!(project.read(&format!("{}", default_page().display())), page);
    let ignore = project
        .root()
        .join("DOSSIER")
        .join(".state")
        .join("report")
        .join(".gitignore");
    assert_eq!(
        std::fs::read_to_string(ignore).expect("the .gitignore"),
        "*\n"
    );
}

#[test]
fn out_writes_that_file_and_not_the_default_one() {
    let project = project();
    let out = project.root().join("elsewhere ä").join("page.html");
    let out_text = out.display().to_string();
    let path = printed(&project, &["report", "--html", "--out", out_text.as_str()]);
    assert_eq!(path, out_text);
    let page = std::fs::read_to_string(&out).expect("the page is at --out");
    assert!(page.starts_with("<!doctype html>"));
    assert!(!project.root().join(default_page()).exists());
    assert!(
        !project
            .root()
            .join("DOSSIER")
            .join(".state")
            .join("report")
            .exists()
    );
}

#[test]
fn without_html_the_exit_code_is_two() {
    let project = project();
    project
        .run("anna", &["report"])
        .code(2)
        .stderr(predicates::str::contains("report needs --html"));
    assert!(!project.root().join(default_page()).exists());
}

#[test]
fn json_gives_the_path_and_the_size_of_the_file() {
    let project = project();
    let stdout = project.stdout("anna", &["--json", "report", "--html"]);
    let value: serde_json::Value = serde_json::from_str(&stdout).expect("one JSON line");
    assert_eq!(value["ok"], true);
    let path = value["data"]["path"].as_str().expect("a path");
    let size = std::fs::metadata(path).expect("the page exists").len();
    assert_eq!(value["data"]["bytes"].as_u64(), Some(size));
}

#[test]
fn report_changes_neither_the_journal_nor_the_entries() {
    let project = project();
    let journal = project.read("DOSSIER/.state/journal.jsonl");
    let before = snapshot(&project);
    project.stdout("anna", &["report", "--html"]);
    assert_eq!(project.read("DOSSIER/.state/journal.jsonl"), journal);
    assert_eq!(
        project.read("DOSSIER/.state/journal.jsonl").lines().count(),
        journal.lines().count()
    );
    assert_eq!(snapshot(&project), before);
}

#[test]
fn dry_run_writes_no_file() {
    let project = project();
    let stdout = project.stdout("anna", &["report", "--html", "--dry-run"]);
    assert!(stdout.starts_with("would write "), "the text: {stdout}");
    assert!(
        !project
            .root()
            .join("DOSSIER")
            .join(".state")
            .join("report")
            .exists()
    );
    let out = project.root().join("page.html");
    let out_text = out.display().to_string();
    project.stdout(
        "anna",
        &["report", "--html", "--dry-run", "--out", out_text.as_str()],
    );
    assert!(!out.exists());
}

#[test]
fn a_second_run_overwrites_the_page() {
    let project = project();
    let path = printed(&project, &["report", "--html"]);
    std::fs::write(&path, "stale").expect("overwrite the page");
    project.stdout("anna", &["report", "--html"]);
    let page = std::fs::read_to_string(&path).expect("the page exists");
    assert!(page.starts_with("<!doctype html>"));
}

#[test]
fn out_into_a_git_work_tree_that_does_not_ignore_it_gives_the_warning() {
    if !git_works() {
        return;
    }
    let project = project();
    let repo = git_repo();
    let out = repo.path().join("page.html");
    let out_text = out.display().to_string();
    let args = ["report", "--html", "--out", out_text.as_str()];

    project
        .run("anna", &args)
        .success()
        .stderr(predicates::str::contains(NOT_FOR_COMMIT));

    std::fs::write(repo.path().join(".gitignore"), "page.html\n").expect("write .gitignore");
    project
        .run("anna", &args)
        .success()
        .stderr(predicates::str::contains(NOT_FOR_COMMIT).not());
}

#[test]
fn out_outside_a_git_work_tree_gives_no_warning() {
    let project = project();
    let out = project.root().join("page.html");
    let out_text = out.display().to_string();
    project
        .run("anna", &["report", "--html", "--out", out_text.as_str()])
        .success()
        .stderr(predicates::str::contains(NOT_FOR_COMMIT).not());
}

/// Invented texts for the page of one project: two decisions, a draft lesson and an assumption.
const DECISION_SEALS: &str = "Seal clearance is fixed at two millimetres.";
const DECISION_PUMPS: &str = "Pump speed is capped at 3000 rpm.";
const PUMP_TITLE: &str = "<script>alert(1)</script>";
const LESSON: &str = "Invented: the rig test needs a warm-up before the first speedline.";
const LESSON_TITLE: &str = "Rig warm-up";
const LESSON_VALID_FOR: &str = "An invented test rig with a tip Mach number above 1.1.";
const LESSON_EVIDENCE: &str = "An invented comparison of two speedlines, section 1.";
const ASSUMPTION: &str = "Invented: the inlet profile is uniform over the span.";

/// A project with what the page shows: two approved decisions with different topics, one of them
/// with a title that is markup; an LLM's draft lesson; and an approved assumption with settle-by.
fn full_project() -> Project {
    let project = Project::new();
    project.stdout(
        "anna",
        &[
            "decide",
            DECISION_SEALS,
            "--reason",
            REASON,
            "--topic",
            "Seals",
        ],
    );
    project.stdout(
        "anna",
        &[
            "decide",
            DECISION_PUMPS,
            "--reason",
            REASON,
            "--topic",
            "Pumps",
            "--title",
            PUMP_TITLE,
        ],
    );
    project.stdout(
        "anna-claude",
        &[
            "learn",
            LESSON,
            "--valid-for",
            LESSON_VALID_FOR,
            "--evidence",
            LESSON_EVIDENCE,
            "--title",
            LESSON_TITLE,
            "--confidence",
            "simulated",
        ],
    );
    project.stdout(
        "anna",
        &["assume", ASSUMPTION, "--reason", "No profile was sent."],
    );
    project.stdout(
        "anna",
        &["set", "ASM-001", "--field", "settle-by=the rig test"],
    );
    project
}

/// A project with only `init` run in it: no people, no entries.
fn init_only() -> Project {
    let project = Project {
        dir: tempfile::TempDir::new().expect("a temporary project folder"),
    };
    project.stdout("anna", &["init", "--code", "P-001"]);
    project
}

/// Runs `report --html` as anna and returns the page it wrote.
fn page_of(project: &Project) -> String {
    let path = printed(project, &["report", "--html"]);
    std::fs::read_to_string(path).expect("the page exists")
}

/// The part of the page with the section `id`, from its opening tag to its closing tag.
fn section_of<'a>(page: &'a str, id: &str) -> &'a str {
    let opening = format!("<section id=\"{id}\">");
    let start = page.find(&opening).expect("the section is on the page");
    let end = start
        + page[start..]
            .find("</section>")
            .expect("the section closes");
    &page[start..end]
}

#[test]
fn the_page_holds_the_header_needs_you_last_7_days_and_decisions_in_that_order() {
    let project = full_project();
    let page = page_of(&project);

    assert!(page.contains("<h1>P-001 · overview</h1>"));
    assert!(page.contains("<strong>2</strong> decision (2 approved)"));

    let needs = section_of(&page, "needs");
    assert!(
        needs.contains("<code>LES-001</code>"),
        "the draft is listed by ID"
    );
    assert!(needs.contains("<code>ASM-001</code>"));
    assert!(needs.contains("settle by: the rig test"));

    let recent = section_of(&page, "recent");
    assert!(
        recent.contains("<code>DEC-001</code>"),
        "a decision event is listed"
    );

    let decisions = section_of(&page, "decisions");
    assert_eq!(
        decisions.matches("<h3>").count(),
        2,
        "one heading per topic"
    );
    assert!(decisions.contains("<h3>Seals</h3>"));
    assert!(decisions.contains("<h3>Pumps</h3>"));
    assert!(decisions.contains("id=\"e-DEC-001\""));

    let starts: Vec<usize> = [
        "<header",
        "id=\"needs\"",
        "id=\"recent\"",
        "id=\"decisions\"",
    ]
    .iter()
    .map(|part| page.find(part).expect("the part is on the page"))
    .collect();
    assert!(
        starts.windows(2).all(|pair| pair[0] < pair[1]),
        "the parts are in the order of R-REPORT-2"
    );
}

#[test]
fn the_page_escapes_the_markup_of_a_title_and_loads_nothing_from_outside() {
    let project = full_project();
    let page = page_of(&project);
    assert!(page.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));
    assert!(!page.contains("<script"), "the page holds a script");
    for forbidden in ["http", "src=", "<link"] {
        assert!(!page.contains(forbidden), "the page holds {forbidden:?}");
    }
}

#[test]
fn a_project_with_only_init_has_the_header_and_nothing_needs_you() {
    let page = page_of(&init_only());
    assert!(page.contains("<h1>P-001 · overview</h1>"));
    assert!(page.contains("<p>Nothing needs you.</p>"));
    assert!(!page.contains("Decisions in force"));
}
