//! The true answer of the slices that say something about holes (#301): which there are and where (10), how deep they are (10b), and what
//! the words at them mean (4).
//! Provenance: original code.

use super::{Known, list};
use crate::add::{self, is_near, on};
use pdf2sc_plugin::file::{Dimension, File};
use serde_json::Value;

impl Known<'_> {
    /// Slice 10: each hole has its diameter and its place from two edges, where the sheet has no size for them.
    pub(super) fn features(&self, file: &mut File) {
        let (views, long) = (self.views(), self.long());
        for hole in list(self.truth, "holes_mm").map(Hole::of) {
            let Some(v) = views.iter().find(|v| !v.axes.contains(&hole.axis)) else {
                continue;
            };
            let at = v.at(hole.from, long);
            let scale = (v.area[2] - v.area[0]) / long[v.axes[0]];
            self.sized(file, &hole);
            let start = [v.area[0], v.area[3]];
            // What is in the middle of a turned part has no size for its place.
            let turned = self.truth["kind"] == "turned" || self.truth["kind"].is_null();
            let middle = [v.area[0] + v.area[2], v.area[1] + v.area[3]].map(|n| n / 2.0);
            let is_axis = turned && (0..2).all(|k| is_near(at[k], middle[k]));
            for k in (0..2).filter(|_| self.way != 0 && !is_axis) {
                let is_placed = |d: &Dimension| {
                    d.points.len() == 2 && d.points.iter().any(|q| is_near(q[k], at[k]))
                };
                if !file.dimensions.iter().any(is_placed) {
                    let mut edge = at;
                    edge[k] = start[k];
                    let mm = (at[k] - start[k]).abs() / scale;
                    add::size(file, "length", mm, self.unit(), &[edge, at]);
                }
            }
        }
    }

    /// The holes, and the texts of the sheet that name their diameter.
    fn holes(&self) -> Vec<(Hole, Vec<&str>)> {
        let by = add::mm_of(self.unit());
        let texts: Vec<&str> = list(self.truth, "sizes")
            .filter(|t| t["circle"].is_array())
            .filter_map(|t| t["text"].as_str())
            .collect();
        let names = |text: &&&str, hole: &Hole| {
            let is = |n: &f64| (n * by / hole.wide - 1.0).abs() < 0.01;
            numbers(text).iter().any(is)
        };
        let all = list(self.truth, "holes_mm").map(Hole::of);
        all.map(|h| {
            let its = texts.iter().filter(|t| names(t, &h)).copied().collect();
            (h, its)
        })
        .collect()
    }

    /// Slice 4: what the words of a note at a hole say: each diameter in them with its depth, and no other word.
    pub(super) fn words(&self, file: &mut File) {
        for (hole, texts) in self.holes() {
            if !texts.is_empty() {
                self.sized(file, &hole);
                if let Some(i) = add::of_width(file, hole.wide, self.unit()) {
                    *file.dimensions[i].words = None;
                }
            }
        }
        self.depth(file, true);
    }

    /// The hole has its diameter.
    fn sized(&self, file: &mut File, hole: &Hole) {
        let (views, long) = (self.views(), self.long());
        let view = views.iter().find(|v| !v.axes.contains(&hole.axis));
        let Some(v) = view.filter(|_| add::of_width(file, hole.wide, self.unit()).is_none()) else {
            return;
        };
        let scale = (v.area[2] - v.area[0]) / long[v.axes[0]];
        let round = on(v.at(hole.from, long), hole.wide * scale / 2.0);
        add::size(file, "diameter", hole.wide, self.unit(), &round);
    }

    /// Slice 10b: each hole says how deep it is, in words at its diameter. `said`: only those that a text names.
    pub(super) fn depth(&self, file: &mut File, said: bool) {
        let (long, all) = (self.long(), self.holes());
        for (hole, texts) in all.iter().filter(|(_, texts)| !said || !texts.is_empty()) {
            let Some(i) = add::of_width(file, hole.wide, self.unit()) else {
                continue;
            };
            let on_it = || all.iter().map(|(h, _)| h).filter(|h| h.is_around(hole));
            let is_mouth = on_it().any(|h| h.wide < hole.wide - 1e-6);
            // A hole is measured from the face in which its mouths are.
            let ends = on_it()
                .filter(|h| h.wide >= hole.wide - 1e-6)
                .flat_map(Hole::ends);
            let [low, high] = ends.fold([f64::MAX, f64::MIN], |[a, b], n| [a.min(n), b.max(n)]);
            let says = texts.iter().any(|t| t.contains("THR")) || says_through(&file.dimensions[i]);
            if high - low > long[hole.axis] - 1e-3 || says && !is_mouth {
                add::through(file, i);
            } else {
                add::depth(file, i, high - low, self.unit());
            }
        }
    }
}

fn says_through(size: &Dimension) -> bool {
    let words = size.words.as_deref().unwrap_or_default();
    words.to_uppercase().contains("THRU")
}

/// The numbers in a text.
fn numbers(text: &str) -> Vec<f64> {
    let words = text.split(|c: char| !c.is_ascii_digit() && c != '.');
    words.filter_map(|word| word.parse().ok()).collect()
}

/// A hole of the truth, in mm.
struct Hole {
    from: [f64; 3],
    to: [f64; 3],
    wide: f64,
    axis: usize,
}

impl Hole {
    fn ends(&self) -> [f64; 2] {
        [self.from[self.axis], self.to[self.axis]]
    }

    /// On the same line.
    fn is_around(&self, other: &Hole) -> bool {
        let same = |k: usize| k == self.axis || (self.from[k] - other.from[k]).abs() < 1e-3;
        self.axis == other.axis && (0..3).all(same)
    }

    fn of(v: &Value) -> Self {
        let p = |key: &str| [0, 1, 2].map(|k| v[key][k].as_f64().unwrap_or_default());
        let (from, to) = (p("from"), p("to"));
        let long = |k: &usize| (to[*k] - from[*k]).abs();
        let axis = (0..3).max_by(|a, b| long(a).total_cmp(&long(b)));
        let (axis, wide) = (
            axis.unwrap_or(0),
            v["diameter"].as_f64().unwrap_or_default(),
        );
        Hole {
            from,
            to,
            wide,
            axis,
        }
    }
}
