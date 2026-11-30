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
    assert!(!page.contains("<script>alert(1)"), "the title is markup");
    assert_eq!(
        page.matches("<script").count(),
        1,
        "the page holds more than the inline script"
    );
    assert!(!page.contains("<script src"), "the page loads a script");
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

/// Invented texts of the second slice: a finding, a dead end with its revisit-if condition, an
/// assumption, a lesson with a check, and four decisions (the third is superseded by the fourth).
const FINDING: &str = "Invented: the seal leaked less at the lower clearance.";
const DEAD_END: &str = "Invented: the coarse mesh gave no usable speedline.";
const REVISIT_IF: &str = "the solver is updated";
const SLICE_ASSUMPTION: &str = "Invented: the rig humidity stays under 40 percent.";
const SLICE_LESSON: &str = "Invented: the pump test needs the seal fitted before the run.";
const CHECK: &str = "tests/pump.rs::seal";
const FIRST_DECISION: &str = "Invented: the seal gap is fixed at three millimetres.";
const SECOND_DECISION: &str = "Invented: the seal housing is machined in one set-up.";
const THIRD_DECISION: &str = "Invented: the pump is run at 2500 rpm.";
const FOURTH_DECISION: &str = "Invented: the pump is run at 2800 rpm.";

/// A project with one entry of each part of the second slice, written by anna: a finding, a dead
/// end, an assumption, a lesson with a check, decisions 1 and 2 linked, and decision 3 superseded
/// by decision 4.
fn slice_project() -> Project {
    let project = Project::new();
    project.stdout("anna", &["found", FINDING]);
    project.stdout(
        "anna",
        &["found", DEAD_END, "--dead-end", "--revisit-if", REVISIT_IF],
    );
    project.stdout(
        "anna",
        &[
            "assume",
            SLICE_ASSUMPTION,
            "--reason",
            "No humidity log was kept.",
        ],
    );
    project.stdout(
        "anna",
        &[
            "learn",
            SLICE_LESSON,
            "--valid-for",
            LESSON_VALID_FOR,
            "--evidence",
            LESSON_EVIDENCE,
            "--confidence",
            "measured",
            "--check",
            CHECK,
        ],
    );
    project.stdout("anna", &["decide", FIRST_DECISION, "--reason", REASON]);
    project.stdout("anna", &["decide", SECOND_DECISION, "--reason", REASON]);
    project.stdout("anna", &["link", "DEC-001", "DEC-002"]);
    project.stdout("anna", &["decide", THIRD_DECISION, "--reason", REASON]);
    project.stdout("anna", &["decide", FOURTH_DECISION, "--reason", REASON]);
    project.stdout("anna", &["supersede", "DEC-003", "--by", "DEC-004"]);
    project
}

/// The position of `needle` in `text`; the test fails when the text does not hold it.
fn at(text: &str, needle: &str) -> usize {
    text.find(needle)
        .unwrap_or_else(|| panic!("the page lacks {needle:?}"))
}

/// The card of `id` within `text`: from its opening tag to the next card or to the end of the part.
fn card_of<'a>(text: &'a str, id: &str) -> &'a str {
    let opening = format!("<details id=\"e-{id}\">");
    let start = at(text, &opening);
    let rest = &text[start + opening.len()..];
    let end = [rest.find("<details id=\"e-"), rest.find("</section>")]
        .into_iter()
        .flatten()
        .min()
        .unwrap_or(rest.len());
    &text[start..start + opening.len() + end]
}

#[test]
fn the_second_slice_holds_its_parts_in_order_and_links_the_cards() {
    let project = slice_project();
    let page = page_of(&project);

    // Findings and dead ends: the finding under its heading, the dead end under its own, with the
    // revisit-if line before its card.
    let findings = section_of(&page, "findings");
    let dead_heading = at(findings, "<h3>Dead ends (1)</h3>");
    assert!(at(findings, "<h3>Findings (1)</h3>") < at(findings, "id=\"e-FND-001\""));
    assert!(at(findings, "id=\"e-FND-001\"") < dead_heading);
    assert!(dead_heading < at(findings, "revisit if: the solver is updated"));
    assert!(at(findings, "revisit if: the solver is updated") < at(findings, "id=\"e-FND-002\""));

    // Assumptions: the approved assumption is open.
    let assumptions = section_of(&page, "assumptions");
    assert!(at(assumptions, "<h3>Open (1)</h3>") < at(assumptions, "id=\"e-ASM-001\""));

    // How we work: the lesson under its heading, with its check still owed.
    let knowledge = section_of(&page, "knowledge");
    assert!(knowledge.contains("<h3>Lessons (1)</h3>"));
    assert!(knowledge.contains("<p class=\"muted\">check: tests/pump.rs::seal (owed)</p>"));

    // Decisions: the card of DEC-002 links to DEC-001 by its anchor.
    let decisions = section_of(&page, "decisions");
    assert!(card_of(decisions, "DEC-002").contains("<a href=\"#e-DEC-001\">"));

    // More: the superseded decision names its replacement.
    let more = section_of(&page, "more");
    assert!(more.contains("<code>DEC-003</code>"));
    assert!(more.contains("superseded by DEC-004"));

    // The parts that have entries come in the order of R-REPORT-2, after the decisions.
    let order = ["decisions", "assumptions", "findings", "knowledge", "more"]
        .map(|id| at(&page, &format!("<section id=\"{id}\">")));
    assert!(
        order.windows(2).all(|pair| pair[0] < pair[1]),
        "the parts are in the order of R-REPORT-2"
    );

    // One inline script, no outside address and no outside file.
    assert_eq!(
        page.matches("<script").count(),
        1,
        "the page holds more than the inline script"
    );
    assert!(!page.contains("<script src"), "the page loads a script");
    for forbidden in ["http", "src=", "<link"] {
        assert!(!page.contains(forbidden), "the page holds {forbidden:?}");
    }
}

/// The clock of the tests, the same as `common::Project` uses.
const CLOCK: &str = "2026-11-20T10:00:00+01:00";

/// Runs `report --html` as anna with `DOSSIER_TODO` set to `todo_program`, and returns the page.
fn page_with_todo(project: &Project, todo_program: &str) -> String {
    let output = project
        .command("anna", CLOCK)
        .env("DOSSIER_TODO", todo_program)
        .args(["report", "--html"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let path = String::from_utf8(output).expect("the standard output is UTF-8");
    std::fs::read_to_string(path.trim_end()).expect("the page exists")
}

/// Whether `todo` can be run.
fn todo_works() -> bool {
    std::process::Command::new("todo")
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success())
}

/// Runs `todo <args>` as the agent `planner` in the project folder and asserts that it succeeds.
fn todo_in(project: &Project, args: &[&str]) {
    let output = std::process::Command::new("todo")
        .current_dir(project.root())
        .args(args)
        .args(["--agent", "planner", "--yes"])
        .output()
        .expect("todo runs");
    assert!(
        output.status.success(),
        "todo {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn the_map_of_the_code_shows_its_folders_on_the_page() {
    let project = Project::new();
    project.write("src/pump house/mod.rs", "// invented\n");
    project.stdout(
        "anna",
        &["map", "set", "src/pump house", "the invented pump models"],
    );
    let page = page_of(&project);
    assert!(page.contains("Where the rules live in code"));
    assert!(page.contains("<h3><code>src/pump house</code></h3>"));
    assert!(page.contains("the invented pump models"));
}

#[test]
fn the_milestones_of_todo_show_how_many_of_their_tasks_are_done() {
    if !todo_works() {
        return;
    }
    let project = Project::new();
    todo_in(&project, &["init"]);
    todo_in(
        &project,
        &[
            "add",
            "--title",
            "Invented pump work",
            "--type",
            "milestone",
            "--goal",
            "The invented pump runs.",
            "--priority",
            "P2",
        ],
    );
    for title in ["Fit the seal", "Run the rig"] {
        todo_in(
            &project,
            &[
                "add",
                "--title",
                title,
                "--milestone",
                "T-001",
                "--why",
                "w",
                "--priority",
                "P2",
                "--difficulty",
                "1",
            ],
        );
    }
    todo_in(&project, &["claim", "T-002"]);
    todo_in(&project, &["done", "T-002"]);

    let page = page_with_todo(&project, "todo");
    assert!(page.contains("Where the work stands"));
    assert!(page.contains("Invented pump work"));
    assert!(page.contains("1 of 2 done"));
}

#[test]
fn a_finding_says_which_commit_was_the_newest_when_it_was_written() {
    if !git_works() {
        return;
    }
    let project = Project::new();
    let git = |args: &[&str]| {
        let output = std::process::Command::new("git")
            .current_dir(project.root())
            .env("GIT_COMMITTER_DATE", "2026-11-19T10:00:00+01:00")
            .env("GIT_AUTHOR_DATE", "2026-11-19T10:00:00+01:00")
            .args(["-c", "user.name=x", "-c", "user.email=x@example.com"])
            .args(args)
            .output()
            .expect("git runs");
        assert!(output.status.success(), "git {args:?} failed");
    };
    git(&["init", "-q"]);
    git(&["commit", "-q", "--allow-empty", "-m", "first"]);
    project.stdout("anna", &["found", FINDING]);

    let page = page_of(&project);
    let findings = section_of(&page, "findings");
    let start = at(findings, "code then: ") + "code then: ".len();
    let hash: String = findings[start..]
        .chars()
        .take_while(char::is_ascii_alphanumeric)
        .collect();
    assert_eq!(hash.len(), 7, "the hash has seven characters: {hash:?}");
    assert!(hash.chars().all(|c| c.is_ascii_hexdigit()));
    assert!(
        at(findings, "code then: ") < at(findings, "id=\"e-FND-001\""),
        "the commit comes before the card"
    );
}

#[test]
fn without_a_map_todo_or_git_the_page_is_written_without_those_parts() {
    let project = Project::new();
    project.stdout("anna", &["found", FINDING]);
    let page = page_of(&project);
    assert!(page.contains("id=\"e-FND-001\""));
    for missing in [
        "Where the rules live in code",
        "Where the work stands",
        "code then",
    ] {
        assert!(!page.contains(missing), "the page holds {missing:?}");
    }
}

/// The clock of the second run of the page: an hour after `CLOCK`, so that the two pages differ
/// only in the time of the snapshot.
const LATER: &str = "2026-11-20T11:00:00+01:00";

/// Invented texts of the third slice: a decision that two others link to, and a finding.
const HUB_DECISION: &str = "Invented: the pump drive is cooled by the oil loop.";
const LINKED_DECISION: &str = "Invented: the oil loop runs at 40 degrees.";
const OTHER_LINKED_DECISION: &str = "Invented: the oil filter is changed every 500 hours.";
const SLICE_FINDING: &str = "Invented: the oil loop held its temperature in the rig.";
const DRIVE_MILESTONE: &str = "Invented drive work";

/// Runs `report --html` as anna at the clock `now`, with the real `todo`, and returns the page.
fn page_as_of(project: &Project, now: &str) -> String {
    let output = project
        .command("anna", now)
        .env("DOSSIER_TODO", "todo")
        .args(["report", "--html"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let path = String::from_utf8(output).expect("the standard output is UTF-8");
    std::fs::read_to_string(path.trim_end()).expect("the page exists")
}

/// Runs `git <args>` in the project folder with a fixed author and committer date, and asserts
/// that it succeeds.
fn git_in(project: &Project, args: &[&str]) {
    let output = std::process::Command::new("git")
        .current_dir(project.root())
        .env("GIT_COMMITTER_DATE", "2026-11-19T10:00:00+01:00")
        .env("GIT_AUTHOR_DATE", "2026-11-19T10:00:00+01:00")
        .args(["-c", "user.name=x", "-c", "user.email=x@example.com"])
        .args(args)
        .output()
        .expect("git runs");
    assert!(
        output.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn the_third_slice_works_as_one_page_in_one_project() {
    // The test needs todo and git; where one of them is missing (the CI machines have no todo)
    // it is skipped, as the other tests of this file that need them are.
    if !todo_works() || !git_works() {
        return;
    }

    let project = Project::new();
    project.write("src/pump.rs", "// invented\n");
    todo_in(&project, &["init"]);
    todo_in(
        &project,
        &[
            "add",
            "--title",
            DRIVE_MILESTONE,
            "--type",
            "milestone",
            "--goal",
            "The invented drive runs.",
            "--priority",
            "P2",
        ],
    );
    for title in ["Fit the oil loop", "Run the oil loop"] {
        todo_in(
            &project,
            &[
                "add",
                "--title",
                title,
                "--milestone",
                "T-001",
                "--why",
                "w",
                "--priority",
                "P2",
                "--difficulty",
                "1",
            ],
        );
    }
    todo_in(&project, &["claim", "T-002"]);
    todo_in(&project, &["done", "T-002"]);
    git_in(&project, &["init", "-q"]);
    git_in(&project, &["commit", "-q", "--allow-empty", "-m", "first"]);

    project.stdout(
        "anna",
        &[
            "decide",
            HUB_DECISION,
            "--reason",
            REASON,
            "--tags",
            "ssh, windows",
        ],
    );
    project.stdout(
        "anna",
        &[
            "decide",
            LINKED_DECISION,
            "--reason",
            REASON,
            "--tags",
            "ssh",
        ],
    );
    project.stdout(
        "anna",
        &[
            "decide",
            OTHER_LINKED_DECISION,
            "--reason",
            REASON,
            "--code",
            "src/pump.rs",
        ],
    );
    project.stdout("anna", &["link", "DEC-002", "DEC-001"]);
    project.stdout("anna", &["link", "DEC-003", "DEC-001"]);
    project.stdout("anna", &["found", SLICE_FINDING]);

    let page = page_as_of(&project, CLOCK);

    // (a) Start here names DEC-001 with its count, and comes before Last 7 days.
    let start = section_of(&page, "start-here");
    let hub_line = start
        .lines()
        .find(|line| line.contains("href=\"#e-DEC-001\""))
        .expect("DEC-001 is in Start here");
    assert!(hub_line.contains("linked from 2"), "the line: {hub_line}");
    assert!(at(&page, "id=\"start-here\"") < at(&page, "id=\"recent\""));

    // (b) Tags: ssh, on two entries, comes before windows, on one.
    let tags = section_of(&page, "tags");
    assert!(
        at(tags, "<li>ssh <strong>2</strong></li>")
            < at(tags, "<li>windows <strong>1</strong></li>")
    );

    // (c) One inline script and no script from outside.
    assert_eq!(
        page.matches("<script").count(),
        1,
        "the page holds more than the inline script"
    );
    assert!(!page.contains("<script src"), "the page loads a script");

    // (d) The parts in the order of R-REPORT-2.
    let order: Vec<usize> = [
        "<header",
        "id=\"needs\"",
        "id=\"start-here\"",
        "id=\"recent\"",
        "id=\"work\"",
        "id=\"decisions\"",
        "id=\"findings\"",
        "id=\"tags\"",
    ]
    .iter()
    .map(|part| at(&page, part))
    .collect();
    assert!(
        order.windows(2).all(|pair| pair[0] < pair[1]),
        "the parts are in the order of R-REPORT-2"
    );

    // The milestone of todo shows its progress; the cards show the link and the code pointer.
    let work = section_of(&page, "work");
    assert!(work.contains(DRIVE_MILESTONE));
    assert!(work.contains("1 of 2 done"));
    let decisions = section_of(&page, "decisions");
    assert!(card_of(decisions, "DEC-002").contains("<a href=\"#e-DEC-001\">"));
    assert!(card_of(decisions, "DEC-003").contains("src/pump.rs"));

    // The finding says which commit was the newest on its date, before its card.
    let findings = section_of(&page, "findings");
    assert!(at(findings, "code then: ") < at(findings, "id=\"e-FND-001\""));

    // (e) A second run at a later clock differs from the first only in the snapshot time.
    let later = page_as_of(&project, LATER);
    assert!(page.contains(&format!("Snapshot of {CLOCK}")));
    assert!(later.contains(&format!("Snapshot of {LATER}")));
    let without_times = |text: &str| text.replace(CLOCK, "").replace(LATER, "");
    assert_eq!(without_times(&page), without_times(&later));

    // (f) No address and no file from outside.
    for forbidden in ["http", "src=", "<link"] {
        assert!(!page.contains(forbidden), "the page holds {forbidden:?}");
    }
}
