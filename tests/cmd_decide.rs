//! Runs the built program for `decide`: a decision written at once with its reason, who decided
//! and through which LLM, and the refusals. Each test runs in its own temporary project folder
//! (common::Project), with the clock fixed at 2026-11-20T10:00:00+01:00.

mod common;

use common::Project;
use predicates::prelude::PredicateBooleanExt;
use predicates::str::contains;

/// The text of the decision file with `id`.
fn decision_text(project: &Project, id: &str) -> String {
    std::fs::read_to_string(project.entry_file(id)).expect("the decision file")
}

/// The history lines of an entry file, in file order.
fn history_lines(text: &str) -> Vec<&str> {
    text.lines()
        .filter(|line| line.starts_with("- history: "))
        .collect()
}

/// Whether the decisions folder holds no file at all.
fn no_decision_written(project: &Project) -> bool {
    let folder = project.root().join("DOSSIER").join("decisions");
    std::fs::read_dir(folder)
        .expect("the decisions folder")
        .next()
        .is_none()
}

#[test]
fn anna_decides_and_the_file_has_the_sections_author_and_two_history_lines() {
    let project = Project::new();
    let output = project.stdout(
        "anna",
        &[
            "decide",
            "Use the transient runs for the last three points.",
            "--reason",
            "Steady runs converged where the transient run already showed rotating stall.",
            "--rejected",
            "Steady runs with a finer mesh: same result, three times the cost.",
        ],
    );
    assert_eq!(output, "DEC-001: added (approved)\n");

    let text = decision_text(&project, "DEC-001");
    assert!(text.starts_with(
        "<!-- dossier-format: 1 -->\n# DEC-001 · Use the transient runs for the last three points.\n"
    ));
    assert!(text.contains("\n- kind: decision\n"));
    assert!(text.contains("\n- status: approved\n"));
    assert!(text.contains("\n- created: 2026-11-20T10:00:00+01:00\n"));
    assert!(text.contains("\n- author: anna\n"));
    assert!(!text.contains("- via:"), "a person's decision has no LLM");
    assert!(text.contains("\n- approved: 2026-11-20T10:00:00+01:00 by anna\n"));
    assert!(text.contains("\n- valid-from: 2026-11-20T10:00:00+01:00\n"));
    assert!(text.contains(
        "\n## Decision\n\nUse the transient runs for the last three points.\n\n## Reason\n\nSteady runs converged where the transient run already showed rotating stall.\n\n## Rejected\n\nSteady runs with a finer mesh: same result, three times the cost.\n"
    ));
    assert_eq!(
        history_lines(&text),
        [
            "- history: 2026-11-20T10:00:00+01:00 anna: created",
            "- history: 2026-11-20T10:00:00+01:00 anna: approved",
        ]
    );

    let journal = project.read("DOSSIER/.state/journal.jsonl");
    assert!(journal.contains("\"command\":\"decide\""));
    assert!(journal.contains("\"id\":\"DEC-001\""));
    assert!(journal.contains("\"time\":\"2026-11-20T10:00:00+01:00\""));
}

#[test]
fn an_llm_decision_without_said_by_is_refused_and_names_said_by() {
    let project = Project::new();
    project
        .run(
            "anna-claude",
            &[
                "decide",
                "Use the transient runs.",
                "--reason",
                "Steady runs converged.",
            ],
        )
        .failure()
        .code(1)
        .stderr(contains("--said-by"));
    assert!(no_decision_written(&project));
}

#[test]
fn an_llm_decision_with_said_by_anna_is_approved_for_anna_via_the_llm() {
    let project = Project::new();
    let output = project.stdout(
        "anna-claude",
        &[
            "decide",
            "Use the transient runs.",
            "--reason",
            "Steady runs converged.",
            "--said-by",
            "anna",
        ],
    );
    assert_eq!(output, "DEC-001: added (approved)\n");

    let text = decision_text(&project, "DEC-001");
    assert!(text.contains("\n- status: approved\n"));
    assert!(text.contains("\n- author: anna\n"));
    assert!(text.contains("\n- via: anna-claude\n"));
    assert!(text.contains("\n- approved: 2026-11-20T10:00:00+01:00 by anna\n"));
    assert_eq!(
        history_lines(&text),
        [
            "- history: 2026-11-20T10:00:00+01:00 anna via anna-claude: created",
            "- history: 2026-11-20T10:00:00+01:00 anna via anna-claude: approved",
        ]
    );
}

#[test]
fn said_by_a_name_that_is_not_a_person_is_refused_and_nothing_is_written() {
    let project = Project::new();
    project
        .run(
            "anna-claude",
            &[
                "decide",
                "Use the transient runs.",
                "--reason",
                "Steady runs converged.",
                "--said-by",
                "nobody",
            ],
        )
        .failure()
        .code(1)
        .stderr(contains(
            "--said-by <person who decided it> (\"nobody\" is not one)",
        ));
    assert!(no_decision_written(&project));
}

#[test]
fn a_decision_with_an_empty_reason_is_refused_before_an_id_is_given() {
    let project = Project::new();
    project
        .run(
            "anna",
            &["decide", "Use the transient runs.", "--reason", "  "],
        )
        .failure()
        .code(1)
        .stderr(contains("cannot approve decision: missing section Reason"));
    assert!(no_decision_written(&project));
    assert!(!project.root().join("DOSSIER/.state/ids.json").exists());
}

#[test]
fn the_title_is_the_first_80_characters_of_the_decision_cut_at_a_character() {
    let project = Project::new();
    // 79 letters A-umlaut, then sharp s, then more text: the 80th character is the sharp s.
    let decision = format!("{}ß and more text after the cut", "Ä".repeat(79));
    project.stdout(
        "anna",
        &["decide", &decision, "--reason", "Because the test says so."],
    );

    let text = decision_text(&project, "DEC-001");
    let title = format!("{}ß", "Ä".repeat(79));
    assert!(text.starts_with(&format!(
        "<!-- dossier-format: 1 -->\n# DEC-001 · {title}\n"
    )));
    assert!(text.contains(&format!("\n## Decision\n\n{decision}\n")));
}

#[test]
fn an_explicit_title_and_the_tags_and_task_are_written_as_given() {
    let project = Project::new();
    project.stdout(
        "anna",
        &[
            "decide",
            "Use the transient runs.",
            "--reason",
            "Steady runs converged.",
            "--title",
            "Transient tail",
            "--task",
            " t-042 ",
            "--machine",
            " axial compressor ",
            "--analysis",
            "steady RANS, speedline",
            "--software",
            "   ",
            "--tags",
            "speedline,tail",
        ],
    );

    let text = decision_text(&project, "DEC-001");
    assert!(text.starts_with("<!-- dossier-format: 1 -->\n# DEC-001 · Transient tail\n"));
    assert!(
        project
            .entry_file("DEC-001")
            .ends_with("DEC-001-transient-tail.md")
    );
    assert!(text.contains("\n- task: T-042\n"));
    assert!(text.contains("\n- machine: axial compressor\n"));
    assert!(text.contains("\n- analysis: steady RANS, speedline\n"));
    assert!(text.contains("\n- tags: speedline,tail\n"));
    assert!(!text.contains("- software:"), "a blank value is left out");
}

/// Writes `deciders = ["anna"]` into dossier.toml, after the `code` line, so that it is a
/// top-level key before the [tags] table (format.md §19).
fn only_anna_decides(project: &Project) {
    let text = project.read("DOSSIER/dossier.toml");
    let mut edited = String::new();
    for line in text.split_inclusive('\n') {
        edited.push_str(line);
        if line.starts_with("code = ") {
            edited.push_str("deciders = [\"anna\"]\n");
        }
    }
    assert!(edited.contains("deciders = [\"anna\"]\n"), "{edited}");
    project.write("DOSSIER/dossier.toml", &edited);
}

#[test]
fn a_decision_by_someone_not_in_deciders_is_a_proposal_and_the_output_says_so() {
    let project = Project::new();
    only_anna_decides(&project);
    let output = project.stdout(
        "ben",
        &[
            "decide",
            "Use the transient runs for the last three points.",
            "--reason",
            "Steady runs converged where the transient run already showed rotating stall.",
        ],
    );
    assert_eq!(
        output,
        "DEC-001: proposed (ben is not in deciders; a decider accepts it with: dossier accept DEC-001)\n"
    );

    let text = decision_text(&project, "DEC-001");
    assert!(text.contains("\n- status: proposed\n"));
    assert!(text.contains("\n- author: ben\n"));
    assert!(
        !text.contains("\n- approved:"),
        "a proposal is not approved"
    );
}

#[test]
fn a_proposal_from_decide_gives_the_status_proposed_in_json() {
    let project = Project::new();
    only_anna_decides(&project);
    let stdout = project.stdout(
        "ben",
        &[
            "decide",
            "Use the transient runs for the last three points.",
            "--reason",
            "Steady runs converged.",
            "--json",
        ],
    );
    let value: serde_json::Value = serde_json::from_str(stdout.trim()).expect("one line of JSON");
    assert_eq!(value["ok"], true);
    assert_eq!(value["data"]["id"], "DEC-001");
    assert_eq!(value["data"]["status"], "proposed");
}

#[test]
fn a_decider_decides_at_once_and_the_output_says_added_approved() {
    let project = Project::new();
    only_anna_decides(&project);
    let output = project.stdout(
        "anna",
        &[
            "decide",
            "Use the transient runs for the last three points.",
            "--reason",
            "Steady runs converged.",
        ],
    );
    assert_eq!(output, "DEC-001: added (approved)\n");
}

/// The number of files in the decisions folder.
fn decision_files(project: &Project) -> usize {
    let folder = project.root().join("DOSSIER").join("decisions");
    std::fs::read_dir(folder)
        .expect("the decisions folder")
        .count()
}

/// Anna decides DEC-001 at once, as a decider, so that there is an approved decision to replace.
fn anna_decides_dec_001(project: &Project) {
    project.stdout(
        "anna",
        &[
            "decide",
            "Use the transient runs for the last three points.",
            "--reason",
            "Steady runs converged.",
        ],
    );
}

/// The refusal of a proposal that would replace DEC-001, by `author`.
fn proposal_refusal(author: &str) -> String {
    format!(
        "{author} is not in deciders: a proposal cannot replace DEC-001; propose it, and once it is accepted run: dossier supersede DEC-001 --by <new ID>"
    )
}

#[test]
fn a_proposal_cannot_replace_an_approved_decision_and_nothing_is_written() {
    let project = Project::new();
    only_anna_decides(&project);
    anna_decides_dec_001(&project);
    let decision = decision_text(&project, "DEC-001");
    let ids_path = project.root().join("DOSSIER/.state/ids.json");
    let ids = std::fs::read(&ids_path).expect("the ID counter");
    let journal = project.entry_journal().len();

    project
        .run(
            "ben",
            &[
                "decide",
                "Use the steady runs for the last three points.",
                "--reason",
                "Cheaper.",
                "--replaces",
                "DEC-001",
            ],
        )
        .failure()
        .code(1)
        .stderr(contains(proposal_refusal("ben")));

    assert_eq!(decision_text(&project, "DEC-001"), decision);
    assert_eq!(decision_files(&project), 1, "no new decision file");
    assert_eq!(
        std::fs::read(&ids_path).expect("the ID counter"),
        ids,
        "no ID was given out"
    );
    assert_eq!(project.entry_journal().len(), journal);
}

#[test]
fn an_llm_decision_said_by_someone_who_may_not_decide_cannot_replace_either() {
    let project = Project::new();
    only_anna_decides(&project);
    anna_decides_dec_001(&project);
    let decision = decision_text(&project, "DEC-001");

    project
        .run(
            "anna-claude",
            &[
                "decide",
                "Use the steady runs for the last three points.",
                "--reason",
                "Cheaper.",
                "--said-by",
                "ben",
                "--replaces",
                "DEC-001",
            ],
        )
        .failure()
        .code(1)
        .stderr(contains(proposal_refusal("ben")));

    assert_eq!(decision_text(&project, "DEC-001"), decision);
    assert_eq!(decision_files(&project), 1, "no new decision file");
}

#[test]
fn an_llm_replacing_without_said_by_is_still_told_to_name_the_person() {
    let project = Project::new();
    only_anna_decides(&project);
    anna_decides_dec_001(&project);
    let decision = decision_text(&project, "DEC-001");

    project
        .run(
            "ben-codex",
            &[
                "decide",
                "Use the steady runs for the last three points.",
                "--reason",
                "Cheaper.",
                "--replaces",
                "DEC-001",
            ],
        )
        .failure()
        .code(1)
        .stderr(contains("--said-by"));

    assert_eq!(decision_text(&project, "DEC-001"), decision);
    assert_eq!(decision_files(&project), 1, "no new decision file");
}

#[test]
fn a_decider_replaces_an_approved_decision_as_before() {
    let project = Project::new();
    only_anna_decides(&project);
    anna_decides_dec_001(&project);

    let output = project.stdout(
        "anna",
        &[
            "decide",
            "Use the steady runs for the last three points.",
            "--reason",
            "Cheaper.",
            "--replaces",
            "DEC-001",
        ],
    );
    assert_eq!(
        output,
        "DEC-002: added (approved)\nDEC-001: superseded by DEC-002\n"
    );
}

#[test]
fn a_standing_decision_is_written_with_the_field_standing_yes() {
    let project = Project::new();
    let output = project.stdout(
        "anna",
        &[
            "decide",
            "Every run uses the project's mesh rules.",
            "--reason",
            "The whole project compares against one mesh.",
            "--standing",
        ],
    );
    assert_eq!(output, "DEC-001: added (approved)\n");

    let text = decision_text(&project, "DEC-001");
    assert!(
        text.contains("\n- standing: yes\n"),
        "a standing decision has the field: {text}"
    );
}

#[test]
fn a_decision_without_standing_has_no_standing_field() {
    let project = Project::new();
    project.stdout(
        "anna",
        &[
            "decide",
            "Use the transient runs for the last three points.",
            "--reason",
            "Steady runs converged.",
        ],
    );

    let text = decision_text(&project, "DEC-001");
    assert!(
        !text.contains("standing"),
        "a decision without --standing has no such field: {text}"
    );
}

#[test]
fn set_adds_standing_to_an_existing_decision() {
    let project = Project::new();
    project.stdout(
        "anna",
        &[
            "decide",
            "Use the transient runs for the last three points.",
            "--reason",
            "Steady runs converged.",
        ],
    );
    assert!(!decision_text(&project, "DEC-001").contains("standing"));

    project
        .run("anna", &["set", "DEC-001", "--field", "standing=yes"])
        .success();

    let text = decision_text(&project, "DEC-001");
    assert!(
        text.contains("\n- standing: yes\n"),
        "set adds the field: {text}"
    );
}

/// Writes `topics = [...]` as the first line of dossier.toml: a top-level key before any table.
fn project_has_topics(project: &Project, names: &[&str]) {
    let list = names
        .iter()
        .map(|name| format!("\"{name}\""))
        .collect::<Vec<_>>()
        .join(", ");
    let text = project.read("DOSSIER/dossier.toml");
    project.write(
        "DOSSIER/dossier.toml",
        &format!("topics = [{list}]\n{text}"),
    );
}

#[test]
fn an_llm_decision_without_a_topic_is_refused_when_the_project_has_topics() {
    let project = Project::new();
    project_has_topics(&project, &["pumps", "rig"]);
    project
        .run(
            "anna-claude",
            &[
                "decide",
                "Use the transient runs.",
                "--reason",
                "Steady runs converged.",
                "--said-by",
                "anna",
            ],
        )
        .code(1)
        .stderr("error: missing: --topic <one of pumps, rig>\n");
    assert!(no_decision_written(&project));
}

#[test]
fn an_llm_decision_with_a_topic_on_the_list_gets_the_topic_line() {
    let project = Project::new();
    project_has_topics(&project, &["pumps", "rig"]);
    let output = project.stdout(
        "anna-claude",
        &[
            "decide",
            "Use the transient runs.",
            "--reason",
            "Steady runs converged.",
            "--said-by",
            "anna",
            "--topic",
            "pumps",
        ],
    );
    assert_eq!(output, "DEC-001: added (approved)\n");

    let text = decision_text(&project, "DEC-001");
    assert!(text.contains("\n- topic: pumps\n"), "{text}");
}

#[test]
fn a_topic_off_the_list_is_a_usage_error_and_nothing_is_written() {
    let project = Project::new();
    project_has_topics(&project, &["pumps", "rig"]);
    project
        .run(
            "anna",
            &[
                "decide",
                "Use the transient runs.",
                "--reason",
                "Steady runs converged.",
                "--topic",
                "valves",
            ],
        )
        .code(2)
        .stderr(contains("unknown topic valves"));
    assert!(no_decision_written(&project));
}

#[test]
fn a_persons_decision_without_a_topic_is_written_when_the_project_has_topics() {
    let project = Project::new();
    project_has_topics(&project, &["pumps", "rig"]);
    let output = project.stdout(
        "anna",
        &[
            "decide",
            "Use the transient runs.",
            "--reason",
            "Steady runs converged.",
        ],
    );
    assert_eq!(output, "DEC-001: added (approved)\n");

    let text = decision_text(&project, "DEC-001");
    assert!(!text.contains("- topic:"), "{text}");
}

#[test]
fn without_topics_in_the_settings_an_llm_decision_without_a_topic_is_written() {
    let project = Project::new();
    let output = project.stdout(
        "anna-claude",
        &[
            "decide",
            "Use the transient runs.",
            "--reason",
            "Steady runs converged.",
            "--said-by",
            "anna",
        ],
    );
    assert_eq!(output, "DEC-001: added (approved)\n");

    let text = decision_text(&project, "DEC-001");
    assert!(!text.contains("- topic:"), "{text}");
}

#[test]
fn code_gives_the_code_field_with_slashes_and_the_pointers_joined_and_which_lists_the_decision() {
    let project = Project::new();
    let output = project.stdout(
        "anna",
        &[
            "decide",
            "Use the transient runs for the last three points.",
            "--reason",
            "Steady runs converged.",
            "--title",
            "Seal leak",
            "--code",
            "src\\pump, src/rig/valve.rs::open",
        ],
    );
    assert_eq!(output, "DEC-001: added (approved)\n");

    let text = decision_text(&project, "DEC-001");
    assert!(
        text.contains("\n- code: src/pump, src/rig/valve.rs::open\n"),
        "{text}"
    );
    assert_eq!(
        project.stdout("anna", &["which", "src/pump/seal.rs"]),
        "not attached to any task\nentries: DEC-001 Seal leak\n"
    );
}

#[test]
fn without_code_no_code_line_is_written() {
    let project = Project::new();
    project.stdout(
        "anna",
        &[
            "decide",
            "Use the transient runs for the last three points.",
            "--reason",
            "Steady runs converged.",
        ],
    );

    let text = decision_text(&project, "DEC-001");
    assert!(!text.contains("\n- code:"), "{text}");
}

/// The title of the dead end that the revisit tests record (invented text).
const DEAD_END: &str = "Rebuilding the mesh stalled the rig at the second run.";

/// The decision that the revisit tests record or refuse; it shares the words "mesh" and "rig"
/// with DEAD_END (invented text).
const MESH_DECISION: &str = "Keep the mesh fixed for the rig.";

/// Records DEAD_END as a dead end by anna, which is approved at once: it is FND-001.
fn anna_records_dead_end(project: &Project) {
    project.stdout("anna", &["found", DEAD_END, "--dead-end"]);
}

#[test]
fn revisit_if_is_written_as_the_field_of_the_decision() {
    let project = Project::new();
    let output = project.stdout(
        "anna",
        &[
            "decide",
            MESH_DECISION,
            "--reason",
            "The rig runs were checked on it.",
            "--revisit-if",
            "the solver supports sliding meshes",
        ],
    );
    assert_eq!(output, "DEC-001: added (approved)\n");
    assert!(
        decision_text(&project, "DEC-001")
            .contains("\n- revisit-if: the solver supports sliding meshes\n"),
        "the decision holds the revisit-if field"
    );
}

#[test]
fn a_dead_end_with_a_revisit_if_is_named_by_decide_with_its_condition() {
    let project = Project::new();
    anna_records_dead_end(&project);
    project
        .run(
            "anna",
            &[
                "set",
                "FND-001",
                "--field",
                "revisit-if=the mesh is rebuilt",
            ],
        )
        .success();

    project
        .run(
            "anna",
            &[
                "decide",
                MESH_DECISION,
                "--reason",
                "The rig runs were checked on it.",
            ],
        )
        .success()
        .stdout(contains("DEC-001: added (approved)"))
        .stderr(contains("ruled out: FND-001"))
        .stderr(contains("revisit if: the mesh is rebuilt"));
}

#[test]
fn a_dead_end_without_a_revisit_if_is_named_with_no_condition_recorded() {
    let project = Project::new();
    anna_records_dead_end(&project);

    project
        .run(
            "anna",
            &[
                "decide",
                MESH_DECISION,
                "--reason",
                "The rig runs were checked on it.",
            ],
        )
        .success()
        .stderr(contains("ruled out: FND-001"))
        .stderr(contains("no condition recorded"));
}

#[test]
fn a_dead_end_about_something_else_is_not_named() {
    let project = Project::new();
    project.stdout(
        "anna",
        &["found", "Gearbox oil foamed at the start.", "--dead-end"],
    );

    project
        .run(
            "anna",
            &[
                "decide",
                MESH_DECISION,
                "--reason",
                "The rig runs were checked on it.",
            ],
        )
        .success()
        .stderr(contains("ruled out:").not());
}

#[test]
fn a_related_dead_end_alone_does_not_refuse_an_llm_decision() {
    let project = Project::new();
    anna_records_dead_end(&project);

    project
        .run(
            "anna-claude",
            &[
                "decide",
                MESH_DECISION,
                "--reason",
                "The rig runs were checked on it.",
                "--said-by",
                "anna",
            ],
        )
        .success()
        .stdout(contains("DEC-001: added (approved)"))
        .stderr(contains("ruled out: FND-001"));
    assert_eq!(decision_files(&project), 1);
}

#[test]
fn a_related_decision_in_force_refusal_names_its_revisit_if() {
    let project = Project::new();
    project.stdout(
        "anna",
        &[
            "decide",
            MESH_DECISION,
            "--reason",
            "The rig runs were checked on it.",
            "--revisit-if",
            "the solver supports sliding meshes",
        ],
    );

    project
        .run(
            "anna-claude",
            &[
                "decide",
                "Rebuild the mesh on every run for the rig.",
                "--reason",
                "Each run starts from a clean mesh.",
                "--said-by",
                "anna",
            ],
        )
        .failure()
        .code(1)
        .stderr(contains(
            "DEC-001 Keep the mesh fixed for the rig. — revisit if: the solver supports sliding meshes",
        ));
    assert_eq!(decision_files(&project), 1, "nothing was written");
}
