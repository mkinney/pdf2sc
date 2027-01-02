//! Ends of dimension lines that stand on the way of their line, which runs on over them: to the number beside a short length (#562), or
//! from the middle of an arc to its R (#587). One rule for each kind of end. The form alone says nothing there, for a small hole on a
//! middle line looks the same. So two things have to be there besides: what the end stands at (a line across it, or the arc), and the
//! number at the end of the line.
//! Provenance: original code; the forms are common practice on drawings.

use super::{Arrow, far_end};
use crate::Text;
use crate::shapes::{Point, distance};
use crate::sizes::ends::{dot_of, is_crossed};
use crate::sizes::geometry::{along, around, back, box_of, cross, dot, grown, middle, minus, unit};
use crate::sizes::ground::{Ground, Ink};
use crate::sizes::leaders::over_tip;
use crate::sizes::near::Near;
use crate::sizes::pairs::drawn;
use crate::sizes::round_ends::may_be_open;
use crate::sizes::wide_ends::wide_forms;
use std::f64::consts::{FRAC_1_SQRT_2, TAU};

/// Points: how long a slash is, each stroke of an arrow, and how wide an open circle.
const SLASH: [f64; 2] = [2.5, 16.0];
const STROKE: [f64; 2] = [1.2, 25.0];
const CIRCLE: [f64; 2] = [0.8, 6.0];
/// Points: how far a line is looked at to each side of an end.
const FAR: f64 = 400.0;
/// Points: two places that are one.
const SAME: f64 = 0.6;
/// More than this are a pattern.
const MOST: usize = 50_000;

#[derive(Clone, Copy)]
enum Form {
    /// The way along the stroke.
    Slash(Point),
    /// The way out over the tip.
    Open(Point),
    Dot,
    /// It can be a small hole as well (#559).
    Circle,
    /// A form of wide_ends.rs, and whether it is a slash: none here, but no size reaches over it.
    Wide(Point, bool),
}

struct Mark {
    tip: Point,
    long: f64,
    form: Form,
}

impl Mark {
    fn is_like(&self, other: &Self) -> bool {
        std::mem::discriminant(&self.form) == std::mem::discriminant(&other.form)
            && (self.long - other.long).abs() < 0.15 * self.long
    }

    /// Does it stand on a line of this way, through its tip, as an end does?
    fn fits(&self, way: Point) -> bool {
        match self.form {
            Form::Slash(on) | Form::Wide(on, true) => {
                (dot(on, way).abs() - FRAC_1_SQRT_2).abs() < 0.08
            }
            Form::Open(out) | Form::Wide(out, _) => cross(out, way).abs() < 0.08,
            Form::Dot | Form::Circle => true,
        }
    }

    /// The end of a line that comes in along `way`. An arrow says its way itself.
    fn end(&self, way: Point) -> Arrow {
        let (way, slash) = match self.form {
            Form::Open(out) if dot(out, way) < 0.0 => (back(way), false),
            Form::Open(_) => (way, false),
            _ => (way, true),
        };
        Arrow {
            tip: self.tip,
            way,
            long: self.long,
            slash,
        }
    }
}

/// Two strokes of the same length from one point, closer to each other than a right angle.
fn open_arrows(ground: &Ground, ends: &Near<usize>, out: &mut Vec<Mark>) {
    for (i, line) in ground.lines.iter().enumerate() {
        let long = distance(line.ends[0], line.ends[1]);
        if !(STROKE[0]..STROKE[1]).contains(&long) {
            continue;
        }
        for tip in line.ends {
            let u = unit(minus(tip, far_end(line.ends, tip)));
            for l in ends.within(around(tip, 0.4)) {
                let other = far_end(ground.lines[l].ends, tip);
                let (far, v) = (distance(other, tip), unit(minus(tip, other)));
                let way = unit([u[0] + v[0], u[1] + v[1]]);
                let is_arrow = dot(way, u) > 0.75 && cross(way, u).abs() > 0.08;
                if l > i && is_arrow && (far - long).abs() < 0.15 * long && out.len() < MOST {
                    out.push(Mark {
                        tip,
                        long,
                        form: Form::Open(way),
                    });
                }
            }
        }
    }
}

/// All that can be an end, wherever it stands.
fn marks(ground: &Ground, ends: &Near<usize>) -> Vec<Mark> {
    let mut out = Vec::new();
    open_arrows(ground, ends, &mut out);
    for line in ground.lines.iter().filter(|l| l.ink == Ink::Full) {
        let [a, b] = line.ends;
        let long = distance(a, b);
        if (SLASH[0]..=SLASH[1]).contains(&long) {
            out.push(Mark {
                tip: middle(a, b),
                long,
                form: Form::Slash(unit(minus(b, a))),
            });
        }
    }
    let shapes = ground.fills.iter().chain(ground.blot_shapes());
    out.extend(shapes.filter_map(|s| dot_of(s)).map(|(tip, long)| Mark {
        tip,
        long,
        form: if may_be_open(ground, tip, long) {
            Form::Circle
        } else {
            Form::Dot
        },
    }));
    let whole = ground.arcs.iter().filter(|a| !a.dash && a.sweep > 6.2);
    let small = whole.filter(|a| (CIRCLE[0]..=CIRCLE[1]).contains(&(2.0 * a.radius)));
    out.extend(small.map(|a| Mark {
        tip: a.centre,
        long: 2.0 * a.radius,
        form: Form::Circle,
    }));
    // A short line over the middle of a small circle is the middle line of a hole.
    let circles = out.iter().filter(|m| matches!(m.form, Form::Circle));
    let circles: Vec<Point> = circles.map(|m| m.tip).take(MOST).collect();
    let mut holes = Near::new(&ground.work);
    for (i, tip) in circles.into_iter().enumerate() {
        holes.at(i, tip);
    }
    out.retain(|m| {
        !matches!(m.form, Form::Slash(_)) || holes.within(around(m.tip, SAME)).is_empty()
    });
    out
}

/// The ways of the full lines that run through this end and on to both sides. A middle line and a hidden edge are no dimension lines.
fn ways_through(ground: &Ground, mark: &Mark) -> Vec<Point> {
    let mut out: Vec<Point> = Vec::new();
    for (i, [a, b]) in ground.lines_in(around(mark.tip, 0.3)) {
        let way = unit(minus(b, a));
        let on = [a, b].map(|p| dot(way, minus(p, mark.tip)));
        if ground.lines[i].ink == Ink::Full
            && distance(a, b) > 1.2 * mark.long
            && cross(way, minus(mark.tip, a)).abs() < 0.3
            && on[0] < -SAME
            && on[1] > SAME
            && mark.fits(way)
            && !out.iter().any(|o| cross(*o, way).abs() < 0.02)
        {
            out.push(way);
        }
    }
    out
}

/// Does a number say that the line from `from` to `to`, through `p`, has sizes? `row`: where its ends are. The number stands at an end of
/// the line, over its last piece, or in the middle between two ends. The line of a length points into its number; an extension line
/// that ends near one runs by at its side.
fn has_number(ground: &Ground, p: Point, way: Point, [from, to]: [f64; 2], row: &[f64]) -> bool {
    let (first, last) = (row[0], row[row.len() - 1]);
    ground.work.add(ground.texts.len());
    let with_digit = |t: &&Text| t.text.contains(|c: char| c.is_ascii_digit());
    ground.texts.iter().filter(with_digit).any(|t| {
        let em = t.height;
        let up = [0.72 * em * t.along[1], -0.72 * em * t.along[0]];
        let foot = along(t.at, t.along, t.width);
        let on = [t.at, foot, along(t.at, up, 1.0), along(foot, up, 1.0)].map(|c| {
            let c = minus(c, p);
            [dot(c, way), cross(way, c)]
        });
        let [t0, h0, t1, h1] = box_of(&on);
        let is_level = dot(t.along, way).abs() > 0.99;
        let more = if is_level { 0.5 * em } else { 0.0 };
        let is_behind = (to - last > SAME && (t0 - to).abs() < 1.3 * em)
            || (first - from > SAME && (from - t1).abs() < 1.3 * em);
        let is_over = (t0 > last - 0.5 * em && t1 < to + 0.8 * em)
            || (t1 < first + 0.5 * em && t0 > from - 0.8 * em);
        let is_between = row.windows(2).any(|w| {
            t0 > w[0] - 0.5 * em
                && t1 < w[1] + 0.5 * em
                && (t0 + t1 - w[0] - w[1]).abs() < 0.5 * (w[1] - w[0])
        });
        (is_behind && h0 - more < 0.0 && h1 + more > 0.0)
            || (is_level && h0.max(-h1) < 1.1 * em && (is_over || is_between))
    })
}

/// Does an R with its number stand here?
fn has_radius(ground: &Ground, end: Point) -> bool {
    let says = |text: &str| {
        let mut rest = text.split('R').skip(1).map(str::trim_start);
        text == "R" || rest.any(|t| t.starts_with(|c: char| c.is_ascii_digit() || ".,".contains(c)))
    };
    ground.texts.iter().filter(|t| says(&t.text)).any(|t| {
        let from = minus(end, t.at);
        let (u, v) = (dot(from, t.along), -cross(t.along, from));
        let off = (-u).max(u - t.width).max(0.0);
        off.hypot((-v).max(v - 0.72 * t.height).max(0.0)) < 1.1 * t.height
    })
}

struct Finder<'a> {
    ground: &'a Ground,
    ends: &'a Near<usize>,
    marks: Vec<Mark>,
    places: Near<usize>,
}

impl Finder<'_> {
    /// The ends of the lengths on the line that runs through this one: a number at the end of that line says that it has sizes. An end
    /// between two sizes is one of both. When one of the row is in doubt or of another kind, none counts: else a number would reach over it to
    /// the length of two sizes.
    fn lengths(&self, i: usize, way: Point, known: &[Arrow], tips: &Near<usize>) -> Vec<Arrow> {
        let (ground, mark) = (self.ground, &self.marks[i]);
        if !is_crossed(ground, mark.tip, way, mark.long) {
            return Vec::new();
        }
        let whole = drawn(ground, mark.tip, way, -FAR, FAR).into_iter();
        let Some([from, to]) = whole.into_iter().find(|p| p[0] < 0.0 && p[1] > 0.0) else {
            return Vec::new();
        };
        let area = grown(
            box_of(&[along(mark.tip, way, from), along(mark.tip, way, to)]),
            0.5,
        );
        let mut row: Vec<(f64, &Mark)> = (self.places.within(area).into_iter())
            .map(|k| &self.marks[k])
            .map(|m| (minus(m.tip, mark.tip), m))
            .filter(|(d, m)| cross(way, *d).abs() < 0.5 && m.fits(way))
            .map(|(d, m)| (dot(way, d), m))
            .collect();
        row.sort_by(|a, b| a.0.total_cmp(&b.0));
        let [(first, _), .., (last, _)] = row[..] else {
            return Vec::new();
        };
        if last - first < SAME {
            return Vec::new();
        }
        let at: Vec<f64> = row.iter().map(|(s, _)| *s).collect();
        let is_told = has_number(ground, mark.tip, way, [from, to], &at);
        // An end that was found before, on a line across this one: this one is its extension line.
        let is_of_other = |m: &Mark| {
            let mut here = tips.within(around(m.tip, SAME)).into_iter();
            here.any(|k| cross(known[k].way, way).abs() > 0.3)
        };
        let is_end =
            |m: &Mark| m.is_like(mark) && is_crossed(ground, m.tip, way, m.long) && !is_of_other(m);
        if !is_told || !row.iter().all(|(_, m)| is_end(m)) {
            return Vec::new();
        }
        let both = |(s, m): &(f64, &Mark)| {
            let out = (*s < last - SAME).then(|| m.end(back(way)));
            let more = (*s > first + SAME).then(|| m.end(way));
            [out, more].into_iter().flatten().collect::<Vec<_>>()
        };
        row.iter().flat_map(both).collect()
    }

    /// The end of the line of a radius: that line begins at the middle of an arc that goes through the end, and leads to an R.
    fn radius(&self, mark: &Mark, line: Point) -> Option<Arrow> {
        let arcs = self.ground.arcs_in(around(mark.tip, SAME)).into_iter();
        for (_, arc) in arcs.filter(|(_, a)| !a.dash && a.radius > mark.long) {
            let out = minus(mark.tip, arc.centre);
            let turn = (out[1].atan2(out[0]) - arc.from).rem_euclid(TAU);
            let way = if dot(out, line) < 0.0 {
                back(line)
            } else {
                line
            };
            let begins = |[a, b]: [Point; 2]| {
                let near = if distance(a, arc.centre) < distance(b, arc.centre) {
                    a
                } else {
                    b
                };
                distance(near, arc.centre) < SAME
            };
            let mut lines = self.ground.lines_in(around(mark.tip, 0.3)).into_iter();
            if (distance(mark.tip, arc.centre) - arc.radius).abs() > SAME
                || turn > arc.sweep
                || !lines
                    .any(|(_, l)| cross(line, unit(minus(l[1], l[0]))).abs() < 0.02 && begins(l))
                || (matches!(mark.form, Form::Circle) && self.may_be_hole(mark, arc.centre, line))
            {
                continue;
            }
            let end = mark.end(way);
            let path = over_tip(self.ground, self.ends, &Arrow { way, ..end });
            if path.is_some_and(|p| p.last().is_some_and(|p| has_radius(self.ground, *p))) {
                return Some(end);
            }
        }
        None
    }

    /// Does anything say that this circle is a hole: a middle line, or another one like it on the same round?
    fn may_be_hole(&self, mark: &Mark, centre: Point, line: Point) -> bool {
        let far = distance(mark.tip, centre);
        let is_twin = |m: &Mark| {
            let away = distance(m.tip, mark.tip);
            away > SAME
                && matches!(m.form, Form::Circle)
                && m.is_like(mark)
                && (distance(m.tip, centre) - far).abs() < SAME
        };
        let lines = self.ground.lines_in(around(mark.tip, 0.3)).into_iter();
        let mut more = lines.filter(|(_, [a, b])| {
            let way = unit(minus(*b, *a));
            let on = [*a, *b].map(|p| dot(way, minus(p, mark.tip)));
            cross(way, minus(mark.tip, *a)).abs() < 0.3
                && on[0] * on[1] < 0.0
                && cross(way, line).abs() > 0.02
        });
        let here = self.places.within(around(centre, far + 1.0)).into_iter();
        more.next().is_some() || here.into_iter().any(|k| is_twin(&self.marks[k]))
    }
}

/// The ends that `known` does not have. An open circle counts at an R only: two on a line with a number at its end can be holes in a row
/// of sizes from a zero.
pub fn on_the_way(
    ground: &Ground,
    ends: &Near<usize>,
    known: &[Arrow],
    tips: &Near<usize>,
) -> Vec<Arrow> {
    let mut out = Vec::new();
    let find = || out = found(ground, ends, known, tips);
    // A page with too much for this has its other sizes all the same.
    if ground.work.is_done_in_time(find) {
        out
    } else {
        Vec::new()
    }
}

fn found(ground: &Ground, ends: &Near<usize>, known: &[Arrow], tips: &Near<usize>) -> Vec<Arrow> {
    let mut marks = marks(ground, ends);
    if marks.len() > MOST {
        return Vec::new();
    }
    let mut places = Near::new(&ground.work);
    for (i, m) in marks.iter().enumerate() {
        places.at(i, m.tip);
    }
    let own = marks.len();
    let Some(wide) = wide_forms(ground) else {
        return Vec::new();
    };
    for (tip, long, way, is_slash) in wide {
        if !(places.within(around(tip, SAME)).iter()).any(|k| *k < own) {
            places.at(marks.len(), tip);
            let form = Form::Wide(way, is_slash);
            marks.push(Mark { tip, long, form });
        }
    }
    let finder = Finder {
        ground,
        ends,
        marks,
        places,
    };
    let mut out: Vec<Arrow> = Vec::new();
    for (i, mark) in finder.marks[..own].iter().enumerate() {
        for way in ways_through(ground, mark) {
            let mut all: Vec<Arrow> = finder.radius(mark, way).into_iter().collect();
            if all.is_empty() && !matches!(mark.form, Form::Circle) {
                all = finder.lengths(i, way, known, tips);
            }
            for a in all {
                let same = |b: &Arrow| distance(a.tip, b.tip) < SAME && dot(a.way, b.way) > 0.98;
                let here = tips.within(around(a.tip, SAME)).into_iter();
                if !out.iter().any(same) && !here.into_iter().any(|k| same(&known[k])) {
                    out.push(a);
                }
            }
        }
    }
    out
}
