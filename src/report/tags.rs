//! *Tags* on the overview page (R-REPORT-2): the tags in use with the number of entries that carry each. Not built yet.

use super::Model;

/// The part, or an empty string when there is nothing to show (no entry has a tag).
pub fn render(_model: &Model) -> String {
    String::new()
}
