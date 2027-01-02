//! What the true answer of one slice is worth (#301): the program runs as it is, and where that slice hands on its answer, the true one is
//! put in its place. All other slices stay as they are. What counts as the answer of which slice is written at each function, and in
//! tools/score/README.md. Some truths can be said in more than one way; each is tried, and the judge takes the best.
//! Provenance: original code. The truth comes from the makers of the sheets (tests/sheets), by tools/score/mix.py.

use crate::add::{self, Box4, P, is_near, on};
use pdf2sc_importer::score::{Made, Truth};
use pdf2sc_plugin::file::{File, Projection};
use pdf2sc_plugin::sketches::Sketches;
use pdf2sc_reader::sizes::{Kind, Size, Sizes, statements_of, texts_of};
use pdf2sc_reader::{Page, Text};
use serde_json::Value;
use std::collections::HashSet;
use std::f64::consts::TAU;

mod holes;
mod sheet;
pub use sheet::{ended, sheet};

/// Points: a place is in a view also so far beside it.
const NEAR: f64 = 1.5;
/// So many ways to say the truth of a slice.
const WAYS: usize = 3;

fn pair(v: &Value) -> P {
    [0, 1].map(|k| v[k].as_f64().unwrap_or_default())
}

fn four(v: &Value) -> Box4 {
    [0, 1, 2, 3].map(|k| v[k].as_f64().unwrap_or_default())
}

fn list<'a>(v: &'a Value, key: &str) -> impl Iterator<Item = &'a Value> {
    v[key].as_array().into_iter().flatten()
}

/// What is known of one sheet, and for which slices it is told.
struct Known<'a> {
    truth: &'a Value,
    of: HashSet<&'a str>,
    way: usize,
}

/// A view of the truth: its box on the page, and which axes of the part run to the right and up there.
struct View {
    area: Box4,
    axes: [usize; 2],
    /// Its left side, or its foot, is the far end of that axis.
    back: [bool; 2],
}

impl View {
    fn of(v: &Value) -> Option<Self> {
        let (axes, back) = match v["from"].as_str()? {
            "front" => ([0, 2], [false, false]),
            "right" => ([1, 2], [false, false]),
            "left" => ([1, 2], [true, false]),
            "above" => ([0, 1], [false, false]),
            "below" => ([0, 1], [false, true]),
            _ => return None,
        };
        let area = four(&v["box"]);
        Some(View { area, axes, back })
    }

    /// Where a place of the part is on the page. `long`: the box of the part in mm.
    fn at(&self, p: [f64; 3], long: [f64; 3]) -> P {
        let [x0, y0, x1, y1] = self.area;
        let share = |k: usize| {
            let part = p[self.axes[k]] / long[self.axes[k]];
            if self.back[k] { 1.0 - part } else { part }
        };
        [x0 + share(0) * (x1 - x0), y1 - share(1) * (y1 - y0)]
    }

    fn holds(&self, p: P) -> bool {
        let [x0, y0, x1, y1] = self.area;
        (x0 - NEAR..=x1 + NEAR).contains(&p[0]) && (y0 - NEAR..=y1 + NEAR).contains(&p[1])
    }
}

/// The size of the truth that a size of the reader is: one of the two texts has its middle in the other.
fn same<'a>(size: &Size, truth: &'a Value) -> Option<&'a Value> {
    let ends = |k: usize| {
        let all = size.corners.iter().map(|c| c[k]);
        all.fold([f64::MAX, f64::MIN], |[a, b], n| [a.min(n), b.max(n)])
    };
    let ([x0, x1], [y0, y1]) = (ends(0), ends(1));
    let is_in = |[x0, y0, x1, y1]: Box4, [a, b, c, d]: Box4| {
        let (x, y) = ((a + c) / 2.0, (b + d) / 2.0);
        (x0 - 3.0..=x1 + 3.0).contains(&x) && (y0 - 3.0..=y1 + 3.0).contains(&y)
    };
    list(truth, "sizes").find(|t| {
        let (its, mine) = (four(&t["box"]), [x0, y0, x1, y1]);
        is_in(its, mine) || is_in(mine, its)
    })
}

/// The two places, or the three on its round, that a size of the truth measures.
fn places(t: &Value) -> Vec<P> {
    if t["circle"].is_array() {
        let [x, y, r] = [0, 1, 2].map(|k| t["circle"][k].as_f64().unwrap_or_default());
        return on([x, y], r).into();
    }
    let points: Vec<P> = list(t, "points").map(pair).collect();
    match points.as_slice() {
        // A diameter that is seen from the side: the round on it, as the reader says it.
        &[p, q] if t["kind"] == "diameter" => {
            let middle = [(p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0];
            let way = [p[0] - middle[0], p[1] - middle[1]];
            [0.0, TAU / 3.0, 2.0 * TAU / 3.0]
                .map(|a| {
                    let (sin, cos) = f64::sin_cos(a);
                    [
                        middle[0] + cos * way[0] - sin * way[1],
                        middle[1] + sin * way[0] + cos * way[1],
                    ]
                })
                .into()
        }
        _ => points,
    }
}

fn kind_of(t: &Value) -> Option<Kind> {
    Some(match t["kind"].as_str()? {
        "length" => Kind::Length,
        "diameter" => Kind::Diameter,
        "radius" => Kind::Radius,
        _ => return None,
    })
}

/// A page that holds only this text, as slice 4 alone would get it.
fn alone(page: &Page, t: &Value) -> Page {
    let ([x0, y0, x1, y1], turned) = (four(&t["box"]), t["turn"].as_f64() == Some(90.0));
    let (along, at, width, height) = if turned {
        ([0.0, -1.0], [x1, y1], y1 - y0, x1 - x0)
    } else {
        ([1.0, 0.0], [x0, y1], x1 - x0, y1 - y0)
    };
    let mut out = Page::default();
    (out.width, out.height) = (page.width, page.height);
    out.texts.push(Text {
        text: t["text"].as_str().unwrap_or_default().into(),
        at,
        along,
        width,
        height,
        unsure: false,
        parts: Vec::new(),
        by_shape: Vec::new(),
        unclear: Vec::new(),
    });
    out
}

impl Known<'_> {
    fn has(&self, slice: &str) -> bool {
        self.of.contains(slice)
    }

    fn views(&self) -> Vec<View> {
        list(self.truth, "views").filter_map(View::of).collect()
    }

    fn long(&self) -> [f64; 3] {
        [0, 1, 2].map(|k| self.truth["box_mm"][k].as_f64().unwrap_or(1.0))
    }

    fn unit(&self) -> &str {
        self.truth["unit"].as_str().unwrap_or("mm")
    }

    /// Slice 3: a text that is no size of the part is taken out, and one that was lost is there, with what slice 4 says to it alone and
    /// without a place.
    fn texts(&self, page: &Page, all: &mut Sizes) {
        all.sizes
            .retain(|s| s.kind == Kind::Angle || same(s, self.truth).is_some());
        let lost = list(self.truth, "sizes").filter(|t| kind_of(t).is_some());
        let lost: Vec<&Value> = lost
            .filter(|t| !all.sizes.iter().any(|s| same(s, self.truth) == Some(t)))
            .collect();
        for t in lost {
            let page = alone(page, t);
            let said = statements_of(texts_of(&page, &HashSet::new()), all.unit);
            let readings = said.readings();
            let Some(read) = readings.first().map(|r| r.value()) else {
                continue;
            };
            let kind = match read.sort {
                pdf2sc_sheet::Sort::Length => Kind::Length,
                pdf2sc_sheet::Sort::Diameter => Kind::Diameter,
                pdf2sc_sheet::Sort::Radius => Kind::Radius,
                _ => continue,
            };
            all.sizes.push(self.size(t, kind, read.value, read.count));
        }
    }

    fn size(&self, t: &Value, kind: Kind, value: Option<f64>, count: u32) -> Size {
        let [x0, y0, x1, y1] = four(&t["box"]);
        Size {
            kind,
            text: t["text"].as_str().unwrap_or_default().into(),
            value,
            tolerance: None,
            count,
            counted: count > 1,
            others: Vec::new(),
            words: Vec::new(),
            points: Vec::new(),
            fits: None,
            reference: false,
            basic: false,
            from_zero: false,
            doubts: Vec::new(),
            told: Vec::new(),
            alike: Vec::new(),
            corners: [[x0, y0], [x1, y0], [x1, y1], [x0, y1]],
            at: [(x0 + x1) / 2.0, (y0 + y1) / 2.0],
        }
    }

    /// Slice 4: each size that was found says what its text means. Slice 6: one without a place has its own. Slice 7: one at another
    /// place stands at its own.
    fn each_size(&self, all: &mut Sizes) {
        for size in &mut all.sizes {
            let Some(t) = same(size, self.truth) else {
                continue;
            };
            let Some(kind) = kind_of(t) else { continue };
            if self.has("4") {
                let count = t["count"].as_u64().unwrap_or(1) as u32;
                (size.kind, size.value, size.count) = (kind, t["value"].as_f64(), count);
                size.others.clear();
            }
            let right = places(t);
            let lost = size.points.is_empty();
            if !right.is_empty()
                && (lost && self.has("6") || !lost && self.has("7") && !is_at(size, t, &right))
            {
                size.points = right;
                size.fits = None;
            }
        }
    }

    /// Slice 5: what is drawn in the pen of the edges and stands in no view is no edge; or only the true views are chosen; or both.
    fn view(&self, file: &mut File) {
        let views = self.views();
        if self.way != 1 {
            let widest = |k: &&pdf2sc_plugin::file::LineKind| {
                k.lines
                    .iter()
                    .any(|l| views.iter().any(|v| v.holds([l[0], l[1]])))
            };
            let kinds = file.drawing.lines.as_ref().into_iter().flatten();
            let wide = kinds.filter(widest).map(|k| k.width).fold(0.0, f64::max);
            for kind in file
                .drawing
                .lines
                .iter_mut()
                .flatten()
                .filter(|k| k.width > 0.8 * wide)
            {
                kind.lines.retain(|l| {
                    views
                        .iter()
                        .any(|v| v.holds([l[0], l[1]]) && v.holds([l[2], l[3]]))
                });
                kind.arcs
                    .retain(|a| views.iter().any(|v| v.holds([a[0], a[1]])));
            }
        }
        if self.way != 0
            && let Some(found) = Sketches::new(file, false)
        {
            let is = |b: &Box4, v: &View| (0..4).all(|k| is_near(b[k], v.area[k]));
            let all = found.outlines();
            let mine = all
                .iter()
                .filter(|o| views.iter().any(|v| is(&o.bounds, v)));
            let picked: Vec<usize> = mine.map(|o| o.number).collect();
            if picked.len() == views.len() {
                file.picked = picked;
            }
        }
    }

    /// Slice 9: what kind of part it is, and its three lengths outside, where the sheet has no size from end to end.
    fn outline(&self, file: &mut File) {
        let (long, turned) = (self.long(), self.truth["kind"] == "turned");
        file.not_round = self.truth["kind"].is_string() && !turned;
        let views = self.views();
        if self.truth["kind"] == "flat" && self.way == 1 {
            let thin = (0..3)
                .min_by(|a, b| long[*a].total_cmp(&long[*b]))
                .unwrap_or(1);
            if let Some(v) = views.iter().find(|v| !v.axes.contains(&thin)) {
                let [x0, y0, x1, y1] = v.area;
                file.plate = Some([(x0 + x1) / 2.0, (y0 + y1) / 2.0]);
            }
        }
        let mut done = HashSet::new();
        for v in &views {
            // Across its axis a turned part has diameters, and no lengths.
            let is_across =
                |k: usize| turned && (0..3).any(|i| i != k && is_near(long[i], long[k]));
            let ask = v
                .axes
                .map(|k| (!is_across(k) && done.insert(k)).then_some(long[k]));
            add::ends(file, v.area, ask, self.unit());
        }
    }
}

/// Whether the places of a size are the true ones: for a round the same circle, for a length the same two along its way. A diameter that
/// is seen from the side may stand beside its view: only along its way it has to be right.
fn is_at(size: &Size, t: &Value, right: &[P]) -> bool {
    match (size.points.as_slice(), right) {
        (&[a, b], &[p, q]) => {
            let meets = |k: usize| {
                is_near(a[k].min(b[k]), p[k].min(q[k])) && is_near(a[k].max(b[k]), p[k].max(q[k]))
            };
            meets(0) || meets(1)
        }
        (some @ [_, _, _], [_, _, _]) => {
            let circle = pdf2sc_plugin::build::page::circle;
            let side: Vec<P> = list(t, "points").map(pair).collect();
            let has = |k: usize| match side.as_slice() {
                [p, q] => is_near(p[1 - k], q[1 - k]),
                _ => true,
            };
            circle(some).zip(circle(right)).is_some_and(|(a, b)| {
                (0..2).all(|k| !has(k) || is_near(a.0[k], b.0[k])) && is_near(a.1, b.1)
            })
        }
        _ => false,
    }
}

impl Truth for Known<'_> {
    fn is_part(&self, made: &Made) -> bool {
        let sorted = |mut all: [f64; 3]| {
            all.sort_by(f64::total_cmp);
            all
        };
        let (a, b) = (sorted(made.long), sorted(self.long()));
        let volume = self.truth["volume_mm3"].as_f64().unwrap_or_default();
        self.has("11")
            && (0..3).all(|k| (a[k] - b[k]).abs() < 0.05)
            && (made.volume / volume - 1.0).abs() < 0.005
    }

    fn sizes(&self, page: &Page, sizes: &mut Sizes) {
        if self.has("3") {
            self.texts(page, sizes);
        }
        self.each_size(sizes);
    }

    fn file(&self, file: &mut File) {
        if self.has("8") {
            *file.drawing.projection = match self.truth["projection"].as_str() {
                Some("first") => Some(Projection::First),
                Some("third") => Some(Projection::Third),
                _ => *file.drawing.projection,
            };
        }
        if self.has("4") && self.way != 0 {
            self.words(file);
        }
        if self.has("5") {
            self.view(file);
        }
        if self.has("9") {
            self.outline(file);
        }
        if self.has("10") {
            self.features(file);
        }
        if self.has("10b") {
            self.depth(file, false);
        }
    }
}
