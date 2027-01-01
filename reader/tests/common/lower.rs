//! Lines in the free lower part of a made-up sheet, and what the reader of pictures finds there. Original code.
#![allow(dead_code)] // each test file uses a part of it

use crate::faulty::made;
use crate::worn::{painted, worn};
use pdf2sc_reader::scan::Shot;

/// Below this nothing else stands on the sheet, in points from its lower edge.
pub const FREE: f64 = 170.0;
pub const LOOKS: [&str; 3] = ["clean", "noise", "thin"];

/// A line that was found: its ends from left to right in points of the sheet, and its dashes.
pub type Line = ([[f64; 2]; 2], String);

/// The lines in the free part of the sheet when this stands there.
pub fn lines(content: &str, look: &str) -> Vec<Line> {
    lines_at(content, look, 150.0).unwrap()
}

/// The same with so many pixels to the inch. `None`: the picture was refused.
pub fn lines_at(content: &str, look: &str, dpi: f64) -> Option<Vec<Line>> {
    let mut sheet = made("plain").sheet();
    sheet.content += content;
    let clean = painted(sheet.bytes(), dpi);
    let picture = worn(&clean, look, dpi, 7);
    let page = Shot::open(&picture.png()).and_then(|s| s.read()).ok()?;
    let times = 72.0 / dpi * picture.w as f64 / page.width;
    let high = page.height * times;
    let all = page.lines.iter().map(|(ends, pen)| {
        let mut ends = ends.map(|[x, y]| [x * times, high - y * times]);
        ends.sort_by(|a, b| a[0].total_cmp(&b[0]));
        let dash = pen.as_ref().map_or("none", |p| p.dash);
        (ends, dash.to_string())
    });
    let is_low = |(ends, _): &Line| ends.iter().all(|p| p[1] < FREE && p[1] > 5.0);
    Some(all.filter(is_low).collect())
}

/// Strokes along one line from `at`: how long each is, and how wide the gap behind it.
pub fn strokes(at: [f64; 2], way: [f64; 2], all: &[[f64; 2]]) -> String {
    let mut from = 0.0;
    let mut out = String::new();
    for [long, gap] in all {
        let [a, b] = [from, from + long].map(|s| [at[0] + s * way[0], at[1] + s * way[1]]);
        out += &format!("{} {} m {} {} l S\n", a[0], a[1], b[0], b[1]);
        from += long + gap;
    }
    out
}
