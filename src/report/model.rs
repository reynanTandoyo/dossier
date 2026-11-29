//! What the overview page is made from (docs/design.md section 26): the entries of the project
//! dossier, which of them changed after approval, and the journal, read once.

use crate::ctx::Ctx;
use crate::error::{Code, Error, Result};
use crate::journal::Record;
use crate::store::Item;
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
    /// Reads the project dossier of `ctx` once. Not built yet: the command that needs it is
    /// registered first, and a later task fills this in.
    pub fn load(_ctx: &Ctx) -> Result<Model> {
        Err(Error::new(
            Code::NotImplemented,
            "report is not available yet",
        ))
    }
}
