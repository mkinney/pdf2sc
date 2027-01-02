//! Texts that are about the sheet and not about the part: its number, its date, its scale.
//! Provenance: original code; moved out of asides.rs.

use super::asides::is_more_than_scale;
use super::letters::tidy;
use super::pattern::patterns;
use super::rows::is_month;

patterns! {
    /// 2026-12-24 and SHEET 1 OF 2 say nothing about the shape. 1-1/16 and 2-10-32 can, so a date needs its whole year.
    OF_SHEET = any_case(r"^\d{{4}}[-./]\d{{1,2}}[-./]\d{{1,2}}$|^\d{{1,2}}[-./]\d{{1,2}}[-./]\d{{4}}$|^(?:(?:SHEET|PAGE|BLATT):? ?)?\d{{1,3}} (?:OF|VON) \d{{1,3}}$");
}

/// Whether the whole text is the number of the sheet or a date, as in a title block that goes to the edge of the sheet.
pub(super) fn is_sheet_or_date(text: &str) -> bool {
    OF_SHEET.is(&tidy(text))
}

/// Whether the whole text is a scale, by its sign or its word: 1:2, SCALE 1/2. Nothing else stands there, but the name of a view.
pub(super) fn is_only_scale(text: &str) -> bool {
    let is_said = text.contains(':') || text.to_uppercase().contains("SCALE");
    is_said && !is_more_than_scale(text)
}

/// Whether it is the date or the number of the sheet and nothing else: no size of a part.
pub fn counts_sheets(text: &str) -> bool {
    let text = tidy(text);
    OF_SHEET.is(&text) || is_month(&text)
}
