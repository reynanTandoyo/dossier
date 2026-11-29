//! The `confidential` command (docs/design.md section 12, format.md §24): the confidential terms of
//! the project. Anyone in the project may add a term, an LLM too (D32, R-CONF-1), and `list` shows
//! the terms and whether a person stated there are none. A person at a terminal, or an LLM with
//! `--said-by <person>` (D57), removes a term or states that there are none (D32, R-CONF-5). `scan`
//! looks for the terms in the team dossier, for the terms added after a team write (R-CONF-6).
//! The terms belong to the project, so `--team` is refused.

use crate::blockfile::BlockFile;
use crate::cli::Global;
use crate::conf;
use crate::ctx::Ctx;
use crate::error::{Code, Error, Result};
use crate::glossary;
use crate::names::{self, Who};
use crate::output::Output;
use crate::store;
use crate::teamfiles;
use crate::term;
use crate::tx::{self, Change};
use serde_json::json;
use std::path::{MAIN_SEPARATOR, Path};

/// The file of the project dossier that holds the terms (format.md §24).
const FILE: &str = "confidential.md";

/// The ID of the terms file in the journal and the snapshots.
const ITEM: &str = "CONFIDENTIAL";

/// What `--team` gets: the terms are the project's, not the team's.
const TEAM_REFUSED: &str = "confidential terms belong to a project; run without --team";

/// The arguments of `confidential`.
#[derive(clap::Args, Debug)]
pub struct Args {
    #[command(subcommand)]
    pub action: Action,
}

/// What `confidential` does.
#[derive(clap::Subcommand, Debug)]
pub enum Action {
    /// Adds a confidential term of the project; anyone may add one, also an LLM
    Add {
        /// The term, such as NT-450 or a customer's name
        term: String,
    },
    /// Removes a confidential term of the project; a person, or an LLM with --said-by
    Remove {
        /// The term as listed; any spelling of its separators and case finds it
        term: String,
        /// The person who decided this; needed when an LLM runs the command (D57)
        #[arg(long, value_name = "PERSON")]
        said_by: Option<String>,
    },
    /// Lists the confidential terms, and whether a person stated there are none
    List,
    /// States that the project has no confidential terms; a person, or an LLM with --said-by, with --yes
    None {
        /// Confirms the statement; without it nothing is written
        #[arg(long)]
        yes: bool,
        /// The person who decided this; needed when an LLM runs the command (D57)
        #[arg(long, value_name = "PERSON")]
        said_by: Option<String>,
    },
    /// Looks for the project's terms in the team dossier; exit 1 with each hit when there are some
    Scan,
}

/// Runs `confidential`. `--team` is refused before anything is loaded, for every subcommand. An LLM
/// runs `remove` and `none` with `--said-by <person>` (D57).
pub fn run(args: &Args, g: &Global) -> Result<Output> {
    if g.team {
        return Err(Error::new(Code::Usage, TEAM_REFUSED));
    }
    let ctx = Ctx::load(g, "confidential")?;
    match &args.action {
        Action::Add { term } => add(&ctx, term),
        Action::Remove { term, said_by } => remove(&ctx, term, said_by.as_deref()),
        Action::List => list(&ctx),
        Action::None { yes, said_by } => none(&ctx, *yes, said_by.as_deref()),
        Action::Scan => scan(&ctx),
    }
}

/// Adds a term. A blank term, a term with a line break, and the statement that there are none are
/// refused before anything is written. A term already listed, in any spelling of its separators
/// and case (see `same_term`), is refused (Code::Exists). A removed term is added again by taking
/// its `removed` field away. Every addition gets a history line with who and when, and a journal
/// line.
fn add(ctx: &Ctx, term: &str) -> Result<Output> {
    let who = ctx.writer()?.clone();
    let term = term.trim();
    if conf::normalize(term).is_empty() {
        return Err(bad("the term is empty"));
    }
    if term.contains(['\r', '\n']) {
        return Err(bad("a confidential term is one line"));
    }
    if same_term(term, conf::NONE) {
        return Err(bad(format!(
            "{term} is the statement that there are none, not a term"
        )));
    }

    tx::write(ctx, |tx| {
        let (mut file, old) = conf::load(&tx.ctx().dossier, &tx.ctx().cfg.code)?;
        if let Some(key) = conf::terms(&file).iter().find(|key| same_term(key, term)) {
            return Err(Error::new(
                Code::Exists,
                format!("{key} is already a confidential term"),
            ));
        }
        let now = tx.time().to_string();
        let stored = match file.keys().into_iter().find(|key| same_term(key, term)) {
            Some(key) => {
                file.set_field(&key, "removed", "");
                key
            }
            None => {
                file.add_block(term, &[]);
                term.to_string()
            }
        };
        file.add_history(&stored, &now, &who, "added", "");
        tx.put_raw(
            tx.ctx().dossier.join(FILE),
            old,
            file.text().into_bytes(),
            Change {
                id: ITEM.to_string(),
                event: "added".to_string(),
                detail: stored.clone(),
            },
        );
        Ok(Output::with(
            format!("{stored}: added"),
            json!({"term": stored, "status": "added"}),
        ))
    })
}

/// Removes a term, for a person at a terminal (D32). The term is found in any spelling of its
/// separators and case, as `add` finds it. A term that is not listed, or is listed and already
/// removed, is Code::NotFound and nothing is written. The block keeps its history and gets the
/// field `removed: <time> by <person>` and a history line `removed` (format.md §24).
fn remove(ctx: &Ctx, term: &str, said_by: Option<&str>) -> Result<Output> {
    let who = acting_person(ctx, "confidential remove", said_by)?;
    let term = term.trim();
    if conf::normalize(term).is_empty() {
        return Err(bad("the term is empty"));
    }

    tx::write(ctx, |tx| {
        let (mut file, old) = conf::load(&tx.ctx().dossier, &tx.ctx().cfg.code)?;
        let key = listed_key(&file, term)?;
        let now = tx.time().to_string();
        file.set_field(&key, "removed", &format!("{now} by {}", who.person));
        file.add_history(&key, &now, &who, "removed", "");
        tx.put_raw(
            tx.ctx().dossier.join(FILE),
            old,
            file.text().into_bytes(),
            Change {
                id: ITEM.to_string(),
                event: "removed".to_string(),
                detail: key.clone(),
            },
        );
        Ok(Output::with(
            format!("{key}: removed"),
            json!({"term": key, "status": "removed"}),
        ))
    })
}

/// Lists the terms, one per line. Then, when no term is listed and a person stated there are none,
/// the statement with who and when; otherwise the count.
fn list(ctx: &Ctx) -> Result<Output> {
    let (file, _) = conf::load(&ctx.dossier, &ctx.cfg.code)?;
    let terms = conf::terms(&file);
    let stated = conf::stated_none(&file);
    let data = json!({"terms": terms, "none_stated": stated});
    let mut lines = terms.clone();
    if terms.is_empty() && stated {
        let value = file.field(conf::NONE, "stated").unwrap_or_default();
        lines.push(stated_line(&value));
    } else {
        lines.push(count(terms.len()));
    }
    Ok(Output::with(lines.join("\n"), data))
}

/// States that the project has no confidential terms (R-CONF-5, format.md §24), for a person at a
/// terminal with `--yes`. Refused while a term is listed. The block `(no confidential terms)` gets
/// the field `stated: <time> by <person>` and a history line `stated`; stating again moves the
/// time on.
fn none(ctx: &Ctx, yes: bool, said_by: Option<&str>) -> Result<Output> {
    let who = acting_person(ctx, "confidential none", said_by)?;
    if !yes {
        return Err(Error::new(
            Code::Usage,
            "confidential none states that there are none; add --yes",
        ));
    }

    tx::write(ctx, |tx| {
        let (mut file, old) = conf::load(&tx.ctx().dossier, &tx.ctx().cfg.code)?;
        if !conf::terms(&file).is_empty() {
            return Err(Error::new(
                Code::Refused,
                "this project has confidential terms; remove the terms first",
            ));
        }
        let now = tx.time().to_string();
        file.add_block(conf::NONE, &[]);
        file.set_field(conf::NONE, "stated", &format!("{now} by {}", who.person));
        file.add_history(conf::NONE, &now, &who, "stated", "");
        tx.put_raw(
            tx.ctx().dossier.join(FILE),
            old,
            file.text().into_bytes(),
            Change {
                id: ITEM.to_string(),
                event: "stated".to_string(),
                detail: conf::NONE.to_string(),
            },
        );
        Ok(Output::with(
            format!("{}: stated", conf::NONE),
            json!({"term": conf::NONE, "status": "stated"}),
        ))
    })
}

/// Looks for the project's terms in the team dossier (R-CONF-6), so that a term added after a team
/// write is still found. Every entry of the team is searched, then the team's glossary, usage index
/// and project list when they exist (a missing block file holds only its heading, so it is not
/// searched). Each hit is `<path>:<line>: <term>`, the path relative to the team folder with `/`,
/// and the count follows: `0 matches` for none. Hits fail with Code::Refused (exit 1), so that a
/// script notices. The terms are read as `conf::gate` reads them: a project with no terms and no
/// statement of none is refused, since a scan with nothing to look for would look clean.
fn scan(ctx: &Ctx) -> Result<Output> {
    let terms = conf::gate(&ctx.dossier, &ctx.cfg.code)?;
    let team = ctx.team_ctx()?;
    let (items, warnings) = store::all(&team.dossier);
    let mut hits: Vec<String> = Vec::new();
    for item in &items {
        let path = shown_path(&team.root, &item.path);
        hits_in(&terms, &path, &item.entry.text(), &mut hits);
    }
    let code = team.cfg.code.as_str();
    let blocks = [
        ("glossary.md", glossary::load(&team.dossier, code)?),
        ("usage-index.md", teamfiles::usage(&team.dossier, code)?),
        ("projects.md", teamfiles::projects(&team.dossier, code)?),
    ];
    for (name, (file, bytes)) in blocks {
        if bytes.is_some() {
            let path = shown_path(&team.root, &team.dossier.join(name));
            hits_in(&terms, &path, &file.text(), &mut hits);
        }
    }

    if !hits.is_empty() {
        let count = hits.len();
        hits.push(count_matches(count));
        return Err(Error::new(Code::Refused, hits.join("\n")));
    }
    let mut output = Output::with(count_matches(0), json!({"count": 0}));
    for warning in &warnings {
        output = output.warn(shown_warning(&team.root, warning));
    }
    Ok(output)
}

/// Appends `<path>:<line>: <term>` to `hits` for each term that `conf::find` finds in `text`.
fn hits_in(terms: &[String], path: &str, text: &str, hits: &mut Vec<String>) {
    for (term, line) in conf::find(terms, text) {
        hits.push(format!("{path}:{line}: {term}"));
    }
}

/// A path as people see it: relative to the team folder, with `/` as the separator.
fn shown_path(root: &Path, path: &Path) -> String {
    let relative = path.strip_prefix(root).unwrap_or(path);
    relative.to_string_lossy().replace(MAIN_SEPARATOR, "/")
}

/// A warning of the store, `<path>: <message>` or `<path>:<line>: <message>`, with its path shown
/// relative to the team folder as `shown_path` does. A warning without the folder in front is kept.
fn shown_warning(root: &Path, warning: &str) -> String {
    let root_text = root.display().to_string();
    let Some(rest) = warning.strip_prefix(root_text.as_str()) else {
        return warning.to_string();
    };
    let rest = rest.strip_prefix(['\\', '/']).unwrap_or(rest);
    match rest.split_once(": ") {
        Some((path, message)) => format!("{}: {message}", path.replace(MAIN_SEPARATOR, "/")),
        None => warning.to_string(),
    }
}

/// `1 match`, or `<n> matches`.
fn count_matches(n: usize) -> String {
    if n == 1 {
        "1 match".to_string()
    } else {
        format!("{n} matches")
    }
}

/// The name that acts. names::said_by_gate decides who may act (D57): an LLM carries out its
/// person's decision with `said_by`. A run that is not said_by an LLM and has no terminal to answer
/// at is Code::NeedsTerminal (D32). `what` names the subcommand in the refusals.
fn acting_person(ctx: &Ctx, what: &str, said_by: Option<&str>) -> Result<Who> {
    let who = ctx.writer()?.clone();
    let said = names::said_by_gate(&who, said_by, what)?;
    if !said && !term::is_terminal() {
        return Err(Error::new(
            Code::NeedsTerminal,
            "this command must be run by a person at a terminal",
        ));
    }
    Ok(who)
}

/// The key of the listed term that `term` names, in any spelling (`same_term`). Code::NotFound
/// when no listed term is: the message says whether the term is removed, or is not a term at all.
fn listed_key(file: &BlockFile, term: &str) -> Result<String> {
    if let Some(key) = conf::terms(file)
        .into_iter()
        .find(|key| same_term(key, term))
    {
        return Ok(key);
    }
    let removed = file
        .keys()
        .into_iter()
        .find(|key| key.as_str() != conf::NONE && same_term(key, term));
    Err(match removed {
        Some(key) => Error::new(Code::NotFound, format!("{key} is already removed")),
        None => Error::new(Code::NotFound, format!("{term} is not a confidential term")),
    })
}

/// Whether two terms are the same term: equal after `conf::normalize`, or equal once every white
/// space, '-' and '_' is removed from the lower-cased text. This is the comparison of `conf::find`
/// (format.md §24), so that a term refused here is one the check would find in the text.
fn same_term(a: &str, b: &str) -> bool {
    conf::normalize(a) == conf::normalize(b) || packed(a) == packed(b)
}

/// Lower case with every white space, '-' and '_' removed: the spelling of a term without its
/// separators. The same rule as `conf::find` uses, which keeps it private.
fn packed(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .filter(|&c| !(c.is_whitespace() || c == '-' || c == '_'))
        .collect()
}

/// The statement that there are none, with who and when, from the field `<time> by <person>`
/// (format.md §24): `no confidential terms stated by anna at <time>`.
fn stated_line(value: &str) -> String {
    match value.split_once(" by ") {
        Some((when, who)) => format!("no confidential terms stated by {who} at {when}"),
        None => format!("no confidential terms stated at {value}"),
    }
}

/// `1 term`, or `<n> terms`.
fn count(n: usize) -> String {
    if n == 1 {
        "1 term".to_string()
    } else {
        format!("{n} terms")
    }
}

/// A failure for a term the person gave, Code::BadValue.
fn bad(message: impl Into<String>) -> Error {
    Error::new(Code::BadValue, message)
}
