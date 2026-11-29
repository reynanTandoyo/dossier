//! What the overview page is made from (docs/design.md section 26): the entries of the project
//! dossier, which of them changed after approval, and the journal, read once.

use crate::approval::{self, Mark};
use crate::ctx::Ctx;
use crate::entry::{Kind, Status};
use crate::error::Result;
use crate::journal::{self, Record};
use crate::store::{self, Item};
use crate::{gitcommit, mapfile, time, todo_bridge};
use std::collections::{HashMap, HashSet};

/// One folder of the map of the code (`map.md`, R-CODE-1): its path and what it holds.
pub struct MapEntry {
    /// The folder, as the map names it, such as `src/remote`.
    pub folder: String,
    /// What the map says the folder holds.
    pub description: String,
}

/// One milestone of `todo`: how far it is.
pub struct Milestone {
    /// The task ID, such as `T-604`.
    pub id: String,
    /// Its title.
    pub title: String,
    /// The tasks below it that are done.
    pub done: usize,
    /// The tasks below it, done or not.
    pub total: usize,
}

/// The commit that was the newest when a finding was written, and how far the project has moved
/// since (D68).
pub struct Commit {
    /// The first seven characters of the commit hash.
    pub hash: String,
    /// The number of commits between it and HEAD.
    pub behind: usize,
}

/// The snapshot the page is built from.
pub struct Model {
    /// The project code (the settings).
    pub code: String,
    /// The time of the snapshot, as `time::now()` gives it.
    pub generated: String,
    /// Its date, YYYY-MM-DD.
    pub today: String,
    /// Every entry of the project dossier, in every status, as `store::all` reads them.
    pub items: Vec<Item>,
    /// The IDs of the approved entries, of the kinds `approval::guarded` names, that differ from
    /// the checksum recorded at their approval (R-LIFE-6).
    pub changed: HashSet<String>,
    /// The journal of the project, oldest first.
    pub journal: Vec<Record>,
    /// The warnings of `store::all`.
    pub warnings: Vec<String>,
    /// The folders of the map of the code (`map.md`), detached ones left out, sorted by path;
    /// empty when the project has no map or the map cannot be read.
    pub map: Vec<MapEntry>,
    /// The milestones of `todo` with the tasks below them that are done; empty when `todo` is not
    /// installed, fails or answers something unexpected, or has no milestone.
    pub milestones: Vec<Milestone>,
    /// By entry ID, the commit that was the newest when a finding was written and how many commits
    /// ago that was (D68); only for the 200 newest approved findings of a project in a git work
    /// tree, and only those for which git names a commit.
    pub commits: HashMap<String, Commit>,
}

impl Model {
    /// Reads the project dossier of `ctx` once (docs/design.md section 26): every entry with the
    /// warnings of `store::all`, the time of the snapshot and its date, the project code, the IDs
    /// of the approved entries of a guarded kind whose file differs from the checksum recorded at
    /// their approval (`approval::mark` is `Changed`), and the journal. It also reads the map of
    /// the code, the milestones of `todo` and the commit of each of the 200 newest approved
    /// findings (R-REPORT-2, D68); none of these three can make it fail: what cannot be read is
    /// left out. Reads only; a journal that cannot be read is the error of `journal::read`.
    pub fn load(ctx: &Ctx) -> Result<Model> {
        let (items, warnings) = store::all(&ctx.dossier);
        let generated = time::now();
        let today = time::date(&generated).to_string();
        let changed: HashSet<String> = items
            .iter()
            .filter(|item| {
                item.entry.kind().is_some_and(approval::guarded)
                    && item.entry.status() == Some(Status::Approved)
            })
            .filter_map(|item| {
                let id = item.entry.id();
                matches!(approval::mark(&ctx.state, &id, &item.raw), Mark::Changed).then_some(id)
            })
            .collect();
        let journal = journal::read(&ctx.state)?;
        let commits = load_commits(ctx, &items);
        Ok(Model {
            code: ctx.cfg.code.clone(),
            generated,
            today,
            items,
            changed,
            journal,
            warnings,
            map: load_map(ctx),
            milestones: load_milestones(ctx),
            commits,
        })
    }
}

/// How many of the newest approved findings get a commit.
const COMMIT_FINDINGS: usize = 200;

/// The folders of the map, the way `mapfile::lines` picks them (the blocks, not the text of the
/// lines): every block with a key, sorted by path, without a `detached` field; the description is
/// the purpose, empty when there is none. An empty map when it cannot be loaded.
fn load_map(ctx: &Ctx) -> Vec<MapEntry> {
    let Ok((file, _)) = mapfile::load(&ctx.dossier, &ctx.cfg.code) else {
        return Vec::new();
    };
    let present = |key: &str, name: &str| file.field(key, name).filter(|value| !value.is_empty());
    let mut keys: Vec<String> = file
        .keys()
        .into_iter()
        .filter(|key| !key.is_empty())
        .collect();
    keys.sort();
    keys.dedup();
    keys.into_iter()
        .filter(|key| present(key, "detached").is_none())
        .map(|key| MapEntry {
            description: present(&key, "purpose").unwrap_or_default(),
            folder: key,
        })
        .collect()
}

/// The tasks of the data of `todo list`, as the JSON objects it gives; None when the data is not
/// what `todo list` answers.
fn listed(data: &serde_json::Value) -> Option<&Vec<serde_json::Value>> {
    data.get("tasks").and_then(serde_json::Value::as_array)
}

/// A text field of a task of `todo list`, empty when it is missing or not text.
fn task_text<'a>(task: &'a serde_json::Value, name: &str) -> &'a str {
    task.get(name)
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default()
}

/// The milestones of `todo` with their progress. The tasks of `todo list --status all` whose type
/// is `milestone` are the milestones; the list does not say which milestone a task belongs to, so
/// the tasks directly below one are asked for with `--where milestone=<id>`. Empty when `todo`
/// is missing, fails, or answers something unexpected at any call.
fn load_milestones(ctx: &Ctx) -> Vec<Milestone> {
    if !todo_bridge::available() {
        return Vec::new();
    }
    let Ok(all) = todo_bridge::json(&ctx.root, &["list", "--status", "all"]) else {
        return Vec::new();
    };
    let Some(tasks) = listed(&all) else {
        return Vec::new();
    };
    let mut milestones = Vec::new();
    for task in tasks
        .iter()
        .filter(|task| task_text(task, "type") == "milestone")
    {
        let id = task_text(task, "id");
        if id.is_empty() {
            continue;
        }
        let filter = format!("milestone={id}");
        let args = ["list", "--status", "all", "--where", filter.as_str()];
        let Ok(below) = todo_bridge::json(&ctx.root, &args) else {
            return Vec::new();
        };
        let Some(children) = listed(&below) else {
            return Vec::new();
        };
        milestones.push(Milestone {
            id: id.to_string(),
            title: task_text(task, "title").to_string(),
            done: children
                .iter()
                .filter(|child| task_text(child, "status") == "done")
                .count(),
            total: children.len(),
        });
    }
    milestones
}

/// The commit of each of the 200 newest approved findings (by `created`, the ID breaking a tie):
/// `gitcommit::commit_at` for its date; a finding without an answer gets no entry.
fn load_commits(ctx: &Ctx, items: &[Item]) -> HashMap<String, Commit> {
    let mut findings: Vec<(String, String)> = items
        .iter()
        .filter(|item| {
            item.entry.kind() == Some(Kind::Finding)
                && item.entry.status() == Some(Status::Approved)
        })
        .filter_map(|item| Some((item.entry.field("created")?, item.entry.id())))
        .collect();
    findings.sort_by(|a, b| b.cmp(a));
    findings.truncate(COMMIT_FINDINGS);
    findings
        .into_iter()
        .filter_map(|(created, id)| {
            let (hash, behind) = gitcommit::commit_at(&ctx.root, &created)?;
            Some((id, Commit { hash, behind }))
        })
        .collect()
}
