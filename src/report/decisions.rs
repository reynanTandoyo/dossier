//! *Decisions in force* on the overview page (R-REPORT-2): the approved decisions grouped by
//! topic, each with its decision and its reason, and for what was ruled out the condition to look
//! again (R-RULED-1). Not built yet.

use super::Model;

/// The part, or an empty string when no decision is in force.
pub fn render(_model: &Model) -> String {
    String::new()
}
