//! *Needs you* on the overview page (R-REPORT-2): drafts oldest first, proposals, open assumptions
//! with `settle-by`, lessons that owe a check, entries in force that contradict each other, and
//! entries changed after approval. Not built yet.

use super::Model;

/// The part, or an empty string when nothing needs a person.
pub fn render(_model: &Model) -> String {
    String::new()
}
