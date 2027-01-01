//! The angles of a part that goes by its lengths (#148). An angle there says once more what the lengths say: nothing is built by
//! it, and it is compared with the finished places. One that says something else is a question, and what nobody could compare is
//! named. A flat part from one outline goes by its angles (flat.rs).
//! Provenance: original code; school geometry.

use super::lack::COARSE;
use super::num::{Num, sizes_in};
use super::page::{Line, P, View, dist, near};
use super::places::{AGREE, Solver};
use super::sides::runs;
use super::sure_scale::{Scale, scale_of};
use super::{Draft, Given, Res, stop};
use crate::measure::tidy;

/// Points: an edge lies along the arm of an angle when its ends are no farther from it.
const ALONG: f64 = 1.0;
/// Points: a shorter piece says too little about its direction.
const SHORT: f64 = 3.0;
/// The sine between an arm and an edge along it.
const SAME_WAY: f64 = 0.05;

/// The confirmed angles.
#[derive(Clone, Default)]
pub struct Angles {
    pub all: Vec<Given>,
    /// In degrees: how far the rounding of its own text can move each of them.
    rounded: Vec<f64>,
    /// In mm: how far the rounding of the drawing can move a length.
    pub slack: f64,
    /// In points: how far a line can be from its place (true_scale.rs).
    pub limit: f64,
}

/// Half of the last place of an angle as it is written: `37°`, `36,9°`, `36° 52'` or `36° 52' 12"`.
fn half_place(text: &str) -> f64 {
    let has = |signs: &[char]| text.contains(signs);
    if has(&['"', '\u{201d}', '\u{2033}']) || text.contains("''") {
        return 0.5 / 3600.0;
    }
    if has(&['\'', '\u{2019}', '\u{2032}']) {
        return 0.5 / 60.0;
    }
    let after = text.split_once(['.', ',']).map_or("", |(_, after)| after);
    let places = after.chars().take_while(char::is_ascii_digit).count();
    0.5 * 0.1_f64.powi(places as i32)
}

/// How far a length that was measured can be from the true one, in mm: the lines are so exact, and the number that was taken lies
/// as near to what they measure (neat.rs).
fn measured_off(s: &Given, views: &[View], sizes: &[Given], limit: f64) -> f64 {
    let known: Vec<&Given> = sizes.iter().collect();
    let off = |&p: &P, &q: &P| {
        let v = views.iter().find(|v| v.holds(&p) && v.holds(&q))?;
        let k = usize::from(!near(p[1], q[1], 0.3));
        match scale_of(v, &known, limit) {
            Scale::Sure(sure) if sure.runs(k) => Some(sure.measure(k, dist(p, q))[1]),
            _ => None,
        }
    };
    let its = match s.points.as_slice() {
        [p, q] => off(p, q),
        _ => None,
    };
    2.0 * its.unwrap_or(COARSE).min(COARSE)
}

/// Where an arm goes on the finished part, as the page is seen.
struct Way {
    to: P,
    /// In degrees.
    slack: f64,
}

/// How far the true ends of a line are apart, along the paper's x and y, when sizes lead to both. `at`: the view and its number.
fn apart(solver: &Solver, (at, view): (usize, &View), (a, b): Line) -> Option<[Num; 2]> {
    let along = |k: usize| {
        let [p, q] = [a, b].map(|e| solver.place(at, k, e[k]).ok());
        Some(q?.1.sub(&p?.1).times(runs(view.role)[k].1))
    };
    Some([along(0)?, along(1)?])
}

/// The same in the side view of a turned part. `radius`: how far from the middle a line of the upper half is at a place along it.
/// The half below the middle has the same radii.
pub fn apart_round(
    solver: &Solver,
    middle: f64,
    radius: &dyn Fn(P, P, &Num) -> Option<Num>,
    (a, b): Line,
) -> Option<[Num; 2]> {
    let up = |p: P| [p[0], middle - (middle - p[1]).abs()];
    let sign = if a[1].max(b[1]) > middle + SHORT / 2.0 {
        1.0
    } else {
        -1.0
    };
    let [x, y] = [a, b].map(|p| Some(solver.place(0, 0, p[0]).ok()?.1));
    let (x, y) = (x?, y?);
    let [r, s] = [&x, &y].map(|at| radius(up(a), up(b), at));
    Some([y.sub(&x), s?.sub(&r?).times(sign)])
}

/// The straight line of a view along the arm of an angle.
fn edge_along(view: &View, corner: P, arm: P) -> Option<Line> {
    let long = dist(corner, arm);
    let to = [(arm[0] - corner[0]) / long, (arm[1] - corner[1]) / long];
    let off = |p: P| ((p[0] - corner[0]) * to[1] - (p[1] - corner[1]) * to[0]).abs();
    let worst = |l: &Line| off(l.0).max(off(l.1));
    let fits = |l: &&Line| {
        let [x, y] = [l.1[0] - l.0[0], l.1[1] - l.0[1]];
        let far = dist(l.0, l.1);
        far > SHORT && worst(l) < ALONG && (x * to[1] - y * to[0]).abs() < SAME_WAY * far
    };
    let all = view.lines.iter().chain(&view.dashed).chain(&view.middles);
    let best = all
        .filter(fits)
        .min_by(|a, b| worst(a).total_cmp(&worst(b)));
    best.copied()
}

impl Angles {
    /// `text`: as the drawing has it.
    pub fn add(&mut self, angle: Given, text: &str) {
        self.all.push(angle);
        self.rounded.push(half_place(text));
    }

    /// `off`: how far the size with this number can be from the true one, in mm. `truth`: how far the true ends of a line of the
    /// view are apart, along the page's x and y.
    fn way(
        &self,
        view: &View,
        (corner, arm): (P, P),
        off: &dyn Fn(usize) -> f64,
        truth: &dyn Fn(Line) -> Option<[Num; 2]>,
    ) -> Option<Way> {
        let arm_to = [arm[0] - corner[0], arm[1] - corner[1]];
        if dist(corner, arm) < SHORT {
            return None;
        }
        // The other line of an angle can be one that only shows where the page's x or y runs.
        let line = edge_along(view, corner, arm).unwrap_or((corner, arm));
        if let Some(k) = (0..2).find(|k| near(line.0[*k], line.1[*k], 0.1)) {
            let mut to = [0.0; 2];
            to[1 - k] = arm_to[1 - k].signum();
            return Some(Way { to, slack: 0.0 });
        }
        let by = edge_along(view, corner, arm).and_then(truth)?;
        let [x, y] = [by[0].value, by[1].value];
        let sign = (x * arm_to[0] + y * arm_to[1]).signum();
        let slack = |n: &Num| sizes_in(&n.text()).map(off).sum::<f64>();
        let turned = (slack(&by[0]) * y.abs() + slack(&by[1]) * x.abs()) / (x * x + y * y);
        (x.hypot(y) > AGREE).then(|| Way {
            to: [x * sign, y * sign],
            slack: turned.to_degrees(),
        })
    }

    /// The same with the places of a part from its views, and into its `draft`.
    pub fn agree_with(
        &self,
        solver: &Solver,
        views: &[View],
        sizes: &[Given],
        draft: &mut Draft,
    ) -> Res<()> {
        let told = self.agree(views, sizes, &|v, l| apart(solver, (v, &views[v]), l))?;
        draft.not.extend(told);
        Ok(())
    }

    /// What the panel says about the angles, or which of them the finished part does not have. `truth`: as in `way`, for the view
    /// with this number.
    pub fn agree(
        &self,
        views: &[View],
        sizes: &[Given],
        truth: &dyn Fn(usize, Line) -> Option<[Num; 2]>,
    ) -> Res<Vec<String>> {
        let (mut same, mut open) = (Vec::new(), Vec::new());
        let off = |size: usize| {
            let measured = sizes.iter().find(|s| s.size == size && s.measured);
            measured.map_or(self.slack, |s| measured_off(s, views, sizes, self.limit))
        };
        for (angle, rounded) in self.all.iter().zip(&self.rounded) {
            let &[corner, p, q] = angle.points.as_slice() else {
                open.push(angle.name());
                continue;
            };
            let at = |i: usize| {
                let way = |arm: P| self.way(&views[i], (corner, arm), &off, &|l| truth(i, l));
                Some([way(p)?, way(q)?])
            };
            let Some([a, b]) = (0..views.len()).find_map(at) else {
                open.push(angle.name());
                continue;
            };
            let cross = a.to[0] * b.to[1] - a.to[1] * b.to[0];
            let dot = a.to[0] * b.to[0] + a.to[1] * b.to[1];
            let is = cross.abs().atan2(dot).to_degrees();
            // It can also be meant the long way round.
            let far = (is - angle.value)
                .abs()
                .min((360.0 - is - angle.value).abs());
            if far <= rounded + a.slack + b.slack + AGREE {
                same.push(angle.name());
            } else {
                let name = angle.name();
                let about = format!(
                    "{name} is {} degrees off from what the others say",
                    tidy(far, 3)
                );
                return Err(stop("sizes that do not add up", &about));
            }
        }
        // Each is a row of the importer's report, and short enough to be read whole there.
        let same = same
            .iter()
            .map(|name| format!("the angle {name} is not used: the lengths say the same"));
        let open = open
            .iter()
            .map(|name| format!("the angle {name} is not compared: does the part have it?"));
        Ok(same.chain(open).collect())
    }
}
