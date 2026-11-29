//! What the overview page is made from (docs/design.md section 26): the entries of the project
//! dossier, which of them changed after approval, and the journal, read once.

use crate::approval::{self, Mark};
use crate::ctx::Ctx;
use crate::entry::Status;
use crate::error::Result;
use crate::journal::{self, Record};
use crate::store::{self, Item};
use crate::time;
use std::collections::HashSet;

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
}

impl Model {
    /// Reads the project dossier of `ctx` once (docs/design.md section 26): every entry with the
    /// warnings of `store::all`, the time of the snapshot and its date, the project code, the IDs
    /// of the approved entries of a guarded kind whose file differs from the checksum recorded at
    /// their approval (`approval::mark` is `Changed`), and the journal. Reads only; a journal that
    /// cannot be read is the error of `journal::read`.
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
        Ok(Model {
            code: ctx.cfg.code.clone(),
            generated,
            today,
            items,
            changed,
            journal,
            warnings,
        })
    }
}
