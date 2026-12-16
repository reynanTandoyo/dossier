//! The `where` command: the project folder, the DOSSIER folder, the state folder and the project
//! code that a command run here would work on (R-PLACE-7). No name is needed.

use crate::cli::Global;
use crate::ctx::Ctx;
use crate::error::Result;
use crate::output::Output;
use crate::worktree;
use serde_json::json;

/// The arguments of `where`.
#[derive(clap::Args, Debug)]
pub struct Args {}

/// Runs `where`: finds the dossier from the current folder and prints its four paths and code.
pub fn run(_args: &Args, g: &Global) -> Result<Output> {
    let ctx = Ctx::load(g, "where")?;
    let project = ctx.root.display().to_string();
    let dossier = ctx.dossier.display().to_string();
    let state = ctx.state.display().to_string();
    let code = ctx.cfg.code.clone();
    let mut text = format!("project: {project}\ndossier: {dossier}\nstate: {state}\ncode: {code}");
    let mut data = json!({
        "project": project,
        "dossier": dossier,
        "state": state,
        "code": code,
    });
    // In a linked git worktree the dossier of the main checkout is used (D72): say which worktree.
    if let Some(redirect) = worktree::active() {
        let tree = redirect.worktree.display().to_string();
        text.push_str(&format!(
            "\nworktree: {tree} (this linked worktree works on the dossier of the main checkout)"
        ));
        data["worktree"] = json!(tree);
    }
    Ok(Output::with(text, data))
}
