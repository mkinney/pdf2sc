//! What becomes of the numbers in circles that inspection.rs found (#366): each keeps the size beside it, the person reads how many
//! there are, and their circles are no lines of a view. A circle that an outline can be around can be a hole: `outside` says so. A sign
//! that nobody has read is a doubt at each size beside it: a letter in a circle changes what a size means.
//! Provenance: original code.

use super::doubt::Doubt;
use super::ground::{Ground, Shape};
use super::inspection::{ALIKE, BESIDE, Ring, gap};
use super::{Note, Size};
use crate::Page;
use crate::shapes::{Point, distance};
use std::collections::HashSet;

/// Points: how far the sizes are from a line that is around them all, as the frame of the sheet.
const APART: f64 = 3.0;
/// By the page: so near to its edge the frame of the sheet is, and at least so long is one side of it.
const FRAME: f64 = 0.1;
const LONG: f64 = 0.3;

/// A number in a circle, and the size that stands beside it.
#[derive(Clone, Debug, PartialEq)]
pub struct Numbered {
    /// Empty: its digits are drawn as lines, and nobody has read them.
    pub number: String,
    pub centre: Point,
    pub radius: f64,
    /// The text of the size or the note that stands beside it.
    pub beside: Option<String>,
    /// Nothing between it and the edge of the page can be an outline, on one side at least. The reader does not know where the views
    /// are, so this alone does not say that it is no hole: `plugin/src/sketches.rs` does.
    pub outside: bool,
}

/// Which size or note stands beside each of them: the nearest one. That one, and each that is as near as a sign of its own would be, is
/// in doubt when nobody has read the sign.
pub(super) fn pair(numbered: &mut [Numbered], sizes: &mut [Size], notes: &mut [Note]) {
    let texts = sizes
        .iter_mut()
        .map(|s| (&s.text, &s.corners, &mut s.doubts));
    let notes = notes
        .iter_mut()
        .map(|n| (&n.text, &n.corners, &mut n.doubts));
    let mut texts: Vec<_> = texts.chain(notes).collect();
    for n in numbered {
        let ring = Ring {
            centre: n.centre,
            radius: n.radius,
            own: HashSet::new(),
        };
        let gaps: Vec<f64> = texts.iter().map(|t| gap(&ring, t.1)).collect();
        let nearest = (0..gaps.len()).min_by(|a, b| gaps[*a].total_cmp(&gaps[*b]));
        let nearest = nearest.filter(|i| gaps[*i] < 2.0 * BESIDE * n.radius);
        n.beside = nearest.map(|i| texts[i].0.clone());
        if !n.number.is_empty() {
            continue;
        }
        for (i, (_, _, doubts)) in texts.iter_mut().enumerate() {
            let is_beside = nearest == Some(i) || gaps[i] < BESIDE * n.radius;
            if is_beside && !doubts.contains(&Doubt::UnreadSign) {
                doubts.push(Doubt::UnreadSign);
            }
        }
    }
}

/// Is this line the frame of the sheet: long and near the edge of the page on this side, with all these places on the side of the line where `c`
/// is, and none near it? The places alone do not say it: a view from above can have its depth at the view from the side only.
fn is_frame([a, b]: [Point; 2], c: Point, spots: &[Point], is_at_edge: bool) -> bool {
    let long = distance(a, b);
    let off = |p: Point| ((b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])) / long;
    let side = off(c).signum();
    is_at_edge && spots.iter().all(|p| off(*p) * side > APART)
}

/// Can one go from here to the edge of the page, straight along `axis`, and meet no line that can be an outline?
fn is_open(n: &Numbered, axis: usize, way: f64, spots: &[Point], ground: &Ground) -> bool {
    let (c, across) = (n.centre, 1 - axis);
    let page = [ground.width, ground.height][axis];
    let end = if way < 0.0 { 0.0 } else { page };
    let mut strip = [c[0] - 0.5, c[1] - 0.5, c[0] + 0.5, c[1] + 0.5];
    strip[axis] = c[axis].min(end);
    strip[axis + 2] = c[axis].max(end);
    ground.near.within(strip).into_iter().all(|s| match s {
        Shape::Line(i) => {
            let [a, b] = ground.lines[i].ends;
            let (low, high) = (a[across].min(b[across]), a[across].max(b[across]));
            if high < c[across] - 0.5 || low > c[across] + 0.5 {
                return true;
            }
            let part = ((c[across] - a[across]) / (b[across] - a[across])).clamp(0.0, 1.0);
            let at = if high - low < 1.0 {
                // It runs along the way.
                (way * a[axis]).max(way * b[axis])
            } else {
                way * (a[axis] + part * (b[axis] - a[axis]))
            };
            let is_at_edge = [a, b].iter().all(|p| (p[axis] - end).abs() < FRAME * page)
                && high - low > LONG * [ground.width, ground.height][across];
            at < way * c[axis] || is_frame([a, b], c, spots, is_at_edge)
        }
        Shape::Arc(i) => {
            let a = &ground.arcs[i];
            let reach = (a.centre[across] - c[across]).abs() > a.radius + 0.5;
            reach || way * a.centre[axis] + a.radius < way * c[axis]
        }
    })
}

/// Which of them no outline can be around. `ground`: without them and their circles.
pub(super) fn set_outside(numbered: &mut [Numbered], sizes: &[Size], ground: &Ground) {
    if sizes.iter().all(|s| s.points.is_empty()) {
        return;
    }
    let spots = sizes.iter().flat_map(|s| s.points.iter().chain(&s.corners));
    let spots: Vec<Point> = spots.copied().collect();
    for n in numbered {
        let ways = [(0, -1.0), (0, 1.0), (1, -1.0), (1, 1.0)];
        let mut ways = ways.into_iter();
        n.outside = ways.any(|(axis, way)| is_open(n, axis, way, &spots, ground));
    }
}

/// What the person reads about them: a sentence, and its short form in front of "taken as an inspection plan".
pub(super) fn told(plan: Option<usize>, numbered: &[Numbered]) -> Option<[String; 2]> {
    let unread = numbered.iter().filter(|n| n.number.is_empty()).count();
    let (stand, short) = match (plan, numbered.len()) {
        (Some(n), _) => (
            format!("The numbers 1 to {n} stand in circles, each once, and were"),
            format!("The numbers 1 to {n} in circles were"),
        ),
        (None, 0) => return None,
        (None, 1) => (
            "A number stands in a circle beside a size, and was".into(),
            "A number in a circle was".into(),
        ),
        (None, n) if unread == n => (
            format!(
                "{n} signs that are drawn as lines, and that nobody has read, stand in circles beside the sizes, and were"
            ),
            format!("{n} unread signs in circles were"),
        ),
        (None, n) if unread > 0 => (
            format!(
                "{n} numbers stand in circles beside the sizes, and were ({unread} are drawn as lines, and nobody has read them)"
            ),
            format!("{n} numbers in circles ({unread} not read) were"),
        ),
        (None, n) => (
            format!("{n} numbers stand in circles beside the sizes, none twice, and were"),
            format!("{n} numbers in circles were"),
        ),
    };
    let those = if numbered.len() == 1 && plan.is_none() {
        "that"
    } else {
        "those"
    };
    Some([
        format!("{stand} taken as {those} of an inspection plan."),
        short,
    ])
}

impl Page {
    /// Leaves out these circles with the numbers of an inspection: they are no edge, no hole and no line of a view. This is the one place
    /// that takes them out, for the importer and for the lines that the web page hands out. Who takes one out that can be a hole says so.
    pub fn without_numbers<'a>(&mut self, gone: impl IntoIterator<Item = &'a Numbered>) {
        let gone: Vec<&Numbered> = gone.into_iter().collect();
        let in_one = |points: &[Point]| {
            let holds = |n: &&Numbered| {
                let on = |p: &Point| distance(*p, n.centre) < n.radius * (1.0 + ALIKE);
                points.iter().all(on)
            };
            gone.iter().any(holds)
        };
        let lines = std::mem::take(&mut self.lines).into_iter();
        (self.taken_out.lines, self.lines) = lines.partition(|(ends, _)| in_one(ends));
        let arcs = std::mem::take(&mut self.arcs).into_iter();
        (self.taken_out.arcs, self.arcs) = arcs.partition(|(a, _)| {
            let at = |k: f64| {
                let turn = a.from + a.sweep * k / 8.0;
                [
                    a.centre[0] + a.radius * turn.cos(),
                    a.centre[1] + a.radius * turn.sin(),
                ]
            };
            let points: Vec<Point> = (0..=8).map(|k| at(f64::from(k))).collect();
            in_one(&points)
        });
    }
}
