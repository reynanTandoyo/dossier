//! *Last 7 days* on the overview page (R-REPORT-2): the events of the journal of the last seven
//! days, newest first. Not built yet.

use super::Model;

/// The part, or an empty string when the journal has no event of the last seven days.
pub fn render(_model: &Model) -> String {
    String::new()
}
