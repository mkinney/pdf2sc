//! Sizes that a person could have marked on the sheet: a length from end to end, a diameter, a depth. They are put among those that the
//! reader found, as the web page writes them (docs/format.md). Shared by truth.rs and answers.rs.
//! Provenance: original code.

use pdf2sc_plugin::file::{About, Dimension, File};
use serde_json::json;
use std::f64::consts::TAU;

pub type P = [f64; 2];
pub type Box4 = [f64; 4];

/// Points: a place is the same one within this.
const NEAR: f64 = 1.5;

pub fn is_near(a: f64, b: f64) -> bool {
    (a - b).abs() < NEAR
}

/// How many mm one unit of the sheet is.
pub fn mm_of(unit: &str) -> f64 {
    if unit == "inch" { 25.4 } else { 1.0 }
}

/// Three places on a round.
pub fn on([x, y]: P, r: f64) -> [P; 3] {
    [0.0, TAU / 3.0, 2.0 * TAU / 3.0].map(|a| [x + r * a.cos(), y + r * a.sin()])
}

/// One more size, of `mm`.
pub fn size(file: &mut File, kind: &str, mm: f64, unit: &str, points: &[P]) {
    let n = file.dimensions.len() + 1;
    let value = (mm / mm_of(unit) * 1e5).round() / 1e5;
    let one = json!({
        "id": format!("t{n}"), "key": format!("{n:016x}"), "kind": kind, "about": null, "name": null, "text": value.to_string(), "words": null,
        "belongs_to": null, "value": value, "unit": unit, "tolerance": null, "count": 1, "points": points, "view": null,
        "read_by": {"who": "person", "name": null}, "confidence": null, "doubtful": false, "other_readings": [],
        "corrected_from": null, "confirmed": true,
    });
    match serde_json::from_value::<Dimension>(one) {
        Ok(one) => file.dimensions.push(one),
        // Else a true answer is worth nothing, and nobody sees why.
        Err(why) => eprintln!("a size that is known could not be added: {why}"),
    }
}

/// The length and the height of what stands in `area`, where no size goes from end to end. `long`: of the two, in mm; None where it is
/// not asked. Says which of them there are now.
pub fn ends(file: &mut File, area: Box4, long: [Option<f64>; 2], unit: &str) {
    let [x0, y0, x1, y1] = area;
    for (k, ends) in [[[x0, y1], [x1, y1]], [[x0, y1], [x0, y0]]]
        .iter()
        .enumerate()
    {
        let Some(mm) = long[k] else { continue };
        let (low, high) = (ends[0][k].min(ends[1][k]), ends[0][k].max(ends[1][k]));
        let is_whole = |d: &Dimension| match d.points.as_slice() {
            [p, q] => is_near(p[k].min(q[k]), low) && is_near(p[k].max(q[k]), high),
            _ => false,
        };
        if !file.dimensions.iter().any(is_whole) {
            size(file, "length", mm, unit, ends);
        }
    }
}

/// The size of the diameter `mm`.
pub fn of_width(file: &File, mm: f64, unit: &str) -> Option<usize> {
    let is = |d: &Dimension| {
        let value = d.value.filter(|_| d.points.len() == 3);
        value.is_some_and(|n| (n * mm_of(unit) - mm).abs() < 0.02 * mm)
    };
    file.dimensions.iter().position(is)
}

/// The hole of size `i` is so deep: a note that belongs to it, in place of what was said of its depth.
pub fn depth(file: &mut File, i: usize, mm: f64, unit: &str) {
    let hole = &file.dimensions[i];
    let (id, count, at) = (hole.id.clone(), hole.count, hole.points.first().copied());
    let Some(at) = at else { return };
    file.dimensions
        .retain(|d| d.belongs_to.as_deref() != Some(id.as_str()));
    let before = file.dimensions.len();
    size(file, "note", mm, unit, &[at]);
    if let Some(note) = file.dimensions.get_mut(before) {
        note.about = Some(About::Depth);
        note.text = Some(format!("{} DEEP", note.value.unwrap_or_default()));
        (note.value, note.unit, note.count) = (None, None, count);
        *note.belongs_to = Some(id);
    }
}

/// The hole of size `i` goes through.
pub fn through(file: &mut File, i: usize) {
    let words = &mut *file.dimensions[i].words;
    let said = words.clone().unwrap_or_default();
    if !said.to_uppercase().contains("THRU") {
        *words = Some(format!("{said} THRU").trim().into());
    }
}
