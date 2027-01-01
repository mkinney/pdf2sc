//! The rows of the report (report.rs): how long each one is, which come first, and which are cut off when a sheet has too many.
//! Provenance: original code; the fields are those of SolidCraft's report for importers (docs/plugins.md, v0.75.0).

use crate::thoughts::{pieces, row};
use pdf2sc_plugin::short;
use serde_json::{Value, json};
use std::collections::HashSet;

/// Letters that a row shows for sure. SolidCraft 0.75.0 cuts a longer one off with "...": its own test
/// `import_report_shows_whole_type_labels_and_notes` holds a row of 68 in a window of 1280 x 720. A smaller one can cut it off.
pub const ROW: usize = 68;
/// Rows. A sheet with more is no simple part, or it is meant to do harm. A question about a size is never cut off.
const MOST: usize = 200;
/// Letters of the text behind a row.
const LONG: usize = 900;
/// Letters of a list behind a row: 200 sizes, each with its number. It stands behind more than one row then.
const LIST: usize = 5000;

/// Something that is not in the part: SolidCraft puts "Left out" before it, and shows these first.
pub const LEFT: &str = "dropped";
/// Something to look at: "Note".
pub const LOOK: &str = "info";
/// What the reason is about.
pub const ABOUT: &str = "about";

/// One message, and one row.
struct Point {
    severity: &'static str,
    code: &'static str,
    text: String,
    behind: String,
}

impl Point {
    /// Which points are cut off first when there are too many: texts of the sheet, then others. None: never.
    fn cut(&self) -> Option<u8> {
        match self.code {
            "hidden" => Some(0),
            "check" | "find" | "part" | "pages" | "odd" | "guess" | "notes" | "second" | ABOUT
            | "unit" | "drawing" => None,
            _ => Some(1),
        }
    }
}

#[derive(Default)]
pub struct Points(Vec<Point>);

impl Points {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Nothing is left out: all are notes, or there are none.
    pub fn are_notes(&self) -> bool {
        self.0.iter().all(|p| p.severity == LOOK)
    }

    pub fn add(&mut self, severity: &'static str, code: &'static str, text: &str, behind: &str) {
        // SolidCraft opens no design whose report has an empty message.
        let behind = if behind.is_empty() { text } else { behind };
        self.0.push(Point {
            severity,
            code,
            text: short(text, LONG),
            behind: short(behind, LIST),
        });
    }

    /// The points with this code go behind the others that are there.
    pub fn last(&mut self, code: &str) {
        self.0.sort_by_key(|p| p.code == code);
    }

    /// These, and then the others.
    pub fn and(mut self, others: Points) -> Points {
        self.0.extend(others.0);
        self
    }

    /// So many points that the rest fits, the last ones first.
    fn cut(&mut self) {
        let before = self.0.len();
        for turn in [0, 1] {
            for i in (0..self.0.len()).rev() {
                if self.0.len() <= MOST {
                    break;
                }
                if self.0[i].cut() == Some(turn) {
                    self.0.remove(i);
                }
            }
        }
        let row = match before - self.0.len() {
            0 => return,
            1 => "1 more point: this sheet has too many to list".to_string(),
            n => format!("{n} more points: this sheet has too many to list"),
        };
        self.add(LEFT, "more", &row, "Look at the drawing itself.");
    }

    pub fn items(mut self) -> Vec<Value> {
        self.cut();
        let mut there = HashSet::new();
        let mut items = Vec::new();
        for p in &self.0 {
            let title = row(&p.text, ROW, p.severity, &mut there);
            // What does not fit into the row stands under Details as a whole.
            let message = if title == p.text || p.behind.starts_with(&p.text) {
                p.behind.clone()
            } else {
                format!("{}. {}", p.text.trim_end_matches('.'), p.behind)
            };
            for (i, part) in pieces(&message, LONG).into_iter().enumerate() {
                let title = match i {
                    0 => title.clone(),
                    // With its own row in it, since SolidCraft makes one of two that are equal.
                    n => {
                        let text = format!("Part {} of: {title}", n + 1);
                        row(&text, ROW, p.severity, &mut there)
                    }
                };
                items.push(json!({
                    "severity": p.severity, "code": p.code, "title": title, "subject": "", "message": part,
                }));
            }
        }
        items
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The person can see all of them before the tick.
    #[test]
    fn a_long_list_of_sizes_is_whole_behind_its_row() {
        let all: Vec<String> = (0..200).map(|i| format!("{}.25 mm", 1000 + i)).collect();
        let mut points = Points::default();
        points.add(LEFT, "part", "No part.", &all.join(", "));
        let items = points.items();
        let behind: Vec<&str> = items.iter().filter_map(|i| i["message"].as_str()).collect();
        assert!(behind.iter().all(|m| m.chars().count() <= LONG));
        let has = |size: &String| behind.iter().any(|m| m.contains(size));
        assert!(all.iter().all(has), "{behind:#?}");
        // Two such lists: no row is there twice.
        let mut points = Points::default();
        let long = "Check 200 sizes: measured from the upper edge of the front view";
        for row in [
            "No part.",
            long,
            "Check 200 sizes: measured from the upper edge of the view",
        ] {
            points.add(LOOK, "check", row, &all.join(", "));
        }
        let items = points.items();
        let titles: HashSet<&str> = items.iter().filter_map(|i| i["title"].as_str()).collect();
        assert_eq!(titles.len(), items.len(), "{titles:#?}");
        assert!(titles.iter().all(|t| t.chars().count() <= ROW));
    }

    #[test]
    fn a_long_text_is_one_row_and_whole_under_details() {
        let long = "Not in the part: the note \"DIMENSIONS IN INCHES, UNLESS OTHERWISE SPECIFIED TOLERANCES DECIMALS ±.005\"";
        let mut points = Points::default();
        points.add(LEFT, "notes", long, "Nothing was made from it.");
        let items = points.items();
        assert_eq!(items.len(), 1);
        let title = items[0]["title"].as_str().unwrap_or_default();
        assert!(title.ends_with(" \u{2026}\"") && title.chars().count() <= ROW);
        let behind = items[0]["message"].as_str().unwrap_or_default();
        assert!(behind.starts_with(long) && behind.ends_with("Nothing was made from it."));
    }
}
