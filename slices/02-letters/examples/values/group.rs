//! From the rows of a page to its values: a size with its limits above each other, a note of two rows, a sign with its number, a
//! frame with all its boxes. Each is one value.
//! Provenance: original code. How limits stand beside a size is ISO 129-1; that a sign and its number are one value is #525.

use crate::boxes::{Around, Lines};
use crate::cells::place;
use crate::left::{Left, Why, has_tip, is_mixed};
use crate::rows::{Row, Sign};
use hayro::hayro_interpret::kurbo::{Affine, Rect, Shape};

/// A limit is at most this part of its size as high.
const SMALL: f64 = 0.88;
/// A note has at most so many rows; more are a text of the sheet, and each row is a value of its own.
const MOST_ROWS: usize = 3;

/// One sign at its place, turned so that it is read level, with its shape.
pub struct Placed {
    pub sign: Sign,
    pub shape: usize,
}

/// Signs in one row and of one height.
pub struct Part {
    pub signs: Vec<Placed>,
    pub area: Rect,
    pub foot: f64,
    pub cap: f64,
    pub turned: f64,
    /// It stands beside a text and in no row, as the sign of a surface finish does.
    pub alone: bool,
    /// The box or ring around it.
    pub around: Option<Around>,
}

/// Parts that are one value, the main one first.
pub struct Value {
    pub parts: Vec<Part>,
}

pub fn level(turned: f64) -> Affine {
    Affine::rotate(turned.to_radians())
}

fn whole<'a>(signs: impl Iterator<Item = &'a Placed>) -> Rect {
    signs
        .map(|s| s.sign.area)
        .reduce(|a, b| a.union(b))
        .unwrap_or(Rect::ZERO)
}

/// How high the letters of its font are, when it is in one.
fn em(sign: &Sign) -> Option<f64> {
    sign.em.as_ref().map(|m| {
        let [_, _, c, d, ..] = m.to_page.as_coeffs();
        c.hypot(d)
    })
}

/// Where the limits begin that the grouping by rows put behind their size (`4` and a lower limit of `0`).
fn limits_from(signs: &[Placed], foot: f64, cap: f64) -> Option<usize> {
    let most = signs.iter().filter_map(|s| em(&s.sign)).fold(0.0, f64::max);
    let small = |s: &Placed| match em(&s.sign) {
        Some(high) => high < SMALL * most,
        None => {
            let (high, off) = (s.sign.area.height(), (s.sign.area.y1 - foot).abs());
            most == 0.0 && (0.4 * cap..0.82 * cap).contains(&high) && off > 0.08 * cap
        }
    };
    let tiny = |s: &Placed| em(&s.sign).is_none() && s.sign.area.height() < 0.4 * cap;
    let run = signs.iter().rev().take_while(|s| small(s) || tiny(s));
    let mut from = signs.len() - run.count();
    while from < signs.len() && !small(&signs[from]) {
        from += 1;
    }
    (from > 0 && from < signs.len()).then_some(from)
}

fn inside(a: Rect, b: Rect) -> bool {
    a.x0 > b.x0 && a.y0 > b.y0 && a.x1 < b.x1 && a.y1 < b.y1
}

/// What the labels of the shapes say, where there are labels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Says {
    #[default]
    Unknown,
    /// No writing: an arrow, a piece of the drawing.
    Nothing,
    /// A digit, a point or a sign of degrees.
    Digit,
    /// The square before a size of a square section.
    Square,
    /// Any other sign.
    Sign,
}

/// A row at its place on the page: one part, or more when limits stand in it or the lines of a frame.
fn parts(
    row: Row,
    shapes: &[usize],
    lines: &Lines,
    says: &[Says],
    left: &mut Vec<Left>,
) -> Vec<Part> {
    let own = row.signs.iter().map(|s| s.area);
    let (Some(own), Some(there)) = (own.reduce(|a, b| a.union(b)), place(&row)) else {
        return Vec::new();
    };
    let to = there.origin() - own.origin();
    let cap = row.cap;
    let mut signs: Vec<Placed> = Vec::new();
    // Before which signs something stood that is no writing: an arrow between two sizes.
    let mut breaks: Vec<f64> = Vec::new();
    let mut no_writing: Vec<Left> = Vec::new();
    // A small box that stands close around its letter was put into their row: it is the box, and no sign.
    let areas: Vec<Rect> = row.signs.iter().map(|s| s.area).collect();
    let holds =
        |s: &Sign| s.em.is_none() && areas.iter().any(|a| s.area != *a && inside(*a, s.area));
    let all = row.signs.into_iter().zip(shapes).filter(|(s, _)| !holds(s));
    for (mut sign, shape) in all {
        sign.path = Affine::translate(to) * sign.path;
        sign.area = sign.path.bounding_box();
        if says[*shape] == Says::Nothing {
            breaks.push(sign.area.center().x);
            no_writing.push(Left {
                why: if has_tip(&sign.path) {
                    Why::Tip
                } else {
                    Why::Other
                },
                area: sign.area,
                turned: row.turned,
                signs: vec![Placed {
                    sign,
                    shape: *shape,
                }],
            });
            continue;
        }
        // The square of a size stands in its row: one that stands alone is a piece of the drawing.
        if row.alone && says[*shape] == Says::Square {
            continue;
        }
        // A letter that is drawn twice to make it bold is one letter.
        let twice = |s: &Placed| {
            s.shape == *shape && (s.sign.area.origin() - sign.area.origin()).hypot() < 0.1 * cap
        };
        if signs.iter().any(twice) {
            continue;
        }
        signs.push(Placed {
            sign,
            shape: *shape,
        });
    }
    // A row with nothing else in it is a piece of the drawing, and was never at a value.
    if !signs.is_empty() {
        left.append(&mut no_writing);
    }
    let foot = to.y;
    let part = |signs: Vec<Placed>, cap: f64, foot: f64| Part {
        area: whole(signs.iter()),
        signs,
        foot,
        cap,
        turned: row.turned,
        alone: row.alone,
        around: None,
    };
    let mut out = Vec::new();
    while !signs.is_empty() {
        let bar = |w: &[Placed]| {
            let (a, b) = (w[0].sign.area, w[1].sign.area);
            let broken = breaks.iter().any(|x| (a.x1..b.x0).contains(x));
            (broken && b.x0 - a.x1 > 0.9 * cap) || lines.parts(a, b, cap, row.turned)
        };
        let cell = signs.windows(2).position(bar);
        let rest = signs.split_off(cell.map_or(signs.len(), |n| n + 1));
        let small = limits_from(&signs, foot, cap).map(|at| signs.split_off(at));
        out.push(part(signs, cap, foot));
        if let Some(small) = small {
            let area = whole(small.iter());
            out.push(part(small, area.height(), area.y1));
        }
        signs = rest;
    }
    out
}

/// Nothing but a number: a size of its own, and no row of a note.
fn is_number(part: &Part, says: &[Says]) -> bool {
    part.signs.iter().all(|s| says[s.shape] == Says::Digit)
}

pub fn gap(a: Rect, b: Rect) -> f64 {
    let x = (a.x0.max(b.x0) - a.x1.min(b.x1)).max(0.0);
    let y = (a.y0.max(b.y0) - a.y1.min(b.y1)).max(0.0);
    x.hypot(y)
}

/// Is `b` a limit of `a`: lower letters right behind it, a little above or below?
fn is_limit(a: &Part, b: &Part) -> bool {
    let far = (b.area.x0 - a.area.x1) / a.cap;
    let (up, down) = (a.foot - a.cap - b.area.y0, b.area.y1 - a.foot);
    !a.alone
        && !b.alone
        && b.cap <= SMALL * a.cap
        && (-0.3..1.6).contains(&far)
        && up < 1.1 * a.cap
        && down < 1.1 * a.cap
}

/// Two limits as high as the size itself: one above its middle and one below, and both begin at one place.
fn are_limits(a: &Part, b: &Part, c: &Part) -> bool {
    let beside = |p: &Part| (-0.3..1.6).contains(&((p.area.x0 - a.area.x1) / a.cap));
    let like = |p: &Part| !p.alone && (SMALL..1.12).contains(&(p.cap / a.cap));
    let (up, down) = ((a.foot - b.foot) / a.cap, (c.foot - a.foot) / a.cap);
    like(b)
        && like(c)
        && beside(b)
        && beside(c)
        && (b.area.x0 - c.area.x0).abs() < 1.2 * a.cap
        && (0.3..1.1).contains(&up)
        && (0.3..1.1).contains(&down)
}

/// Two rows of one note: one right below the other, equally high.
fn is_note(a: &Part, b: &Part) -> bool {
    let down = (b.foot - a.foot) / a.cap;
    let shared = a.area.x1.min(b.area.x1) - a.area.x0.max(b.area.x0);
    let least = a.area.width().min(b.area.width());
    !a.alone
        && !b.alone
        && a.signs.len().min(b.signs.len()) > 1
        && (SMALL..1.13).contains(&(b.cap / a.cap))
        && (1.1..2.1).contains(&down)
        && shared > 0.5 * least
}

struct Groups(Vec<usize>);

impl Groups {
    fn join(&mut self, a: usize, b: usize) {
        let (from, to) = (self.0[a], self.0[b]);
        self.0
            .iter_mut()
            .filter(|g| **g == from)
            .for_each(|g| *g = to);
    }

    fn size(&self, a: usize) -> usize {
        self.0.iter().filter(|g| **g == self.0[a]).count()
    }
}

/// The values of a page, from its rows with the shapes of their signs, and what was left out. `says`: for each shape.
pub fn values(
    rows: Vec<(Row, Vec<usize>)>,
    lines: &Lines,
    says: &[Says],
) -> (Vec<Value>, Vec<Left>) {
    let mut all: Vec<Part> = Vec::new();
    let mut left: Vec<Left> = Vec::new();
    for (row, shapes) in rows {
        all.extend(parts(row, &shapes, lines, says, &mut left));
    }
    let (mixed, mut all): (Vec<Part>, Vec<Part>) = all.into_iter().partition(|p| is_mixed(p, says));
    left.extend(mixed.into_iter().map(|p| Left {
        why: Why::Mixed,
        area: p.area,
        turned: p.turned,
        signs: p.signs,
    }));
    for part in all.iter_mut().filter(|p| !p.alone) {
        part.around = lines.around(part.area, part.cap, part.turned);
    }
    let around: Vec<Around> = all.iter().filter_map(|p| p.around).collect();
    all.retain(|p| !p.alone || !around.iter().any(|a| a.is(p.area, p.cap)));
    let n = all.len();
    let mut groups = Groups((0..n).collect());
    let like = |a: usize, b: usize| a != b && (all[a].turned - all[b].turned).abs() < 0.6;
    for a in 0..n {
        let near: Vec<usize> = (0..n)
            .filter(|b| like(a, *b) && gap(all[a].area, all[*b].area) < 2.0 * all[a].cap)
            .collect();
        for b in &near {
            if is_limit(&all[a], &all[*b]) {
                groups.join(*b, a);
            }
            for c in &near {
                if b != c && are_limits(&all[a], &all[*b], &all[*c]) {
                    groups.join(*b, a);
                    groups.join(*c, a);
                }
            }
            if let (Some(one), Some(two)) = (&all[a].around, &all[*b].around)
                && one.is_beside(two, all[a].cap)
            {
                groups.join(*b, a);
            }
        }
        if all[a].alone {
            let far = |b: &usize| gap(all[a].area, all[*b].area);
            let texts = near.iter().filter(|b| !all[**b].alone);
            let next = texts.min_by(|b, c| far(b).total_cmp(&far(c)));
            if let Some(b) = next.filter(|b| far(b) < 0.7 * all[a].cap) {
                groups.join(a, *b);
            }
        }
    }
    // Rows below each other, each with what hangs on it: joined when they are a note and no text of many rows.
    let mut notes = Groups((0..n).collect());
    let mut pairs = Vec::new();
    for a in 0..n {
        for b in 0..n {
            let boxed = all[a].around.is_some() || all[b].around.is_some();
            let numbers = is_number(&all[a], says) || is_number(&all[b], says);
            if like(a, b) && !boxed && !numbers && is_note(&all[a], &all[b]) {
                notes.join(b, a);
                pairs.push((a, b));
            }
        }
    }
    for (a, b) in pairs {
        if notes.size(a) <= MOST_ROWS && groups.0[a] != groups.0[b] {
            groups.join(b, a);
        }
    }
    let mut out: Vec<(usize, Value)> = Vec::new();
    for (part, group) in all.into_iter().zip(groups.0) {
        match out.iter_mut().find(|(g, _)| *g == group) {
            Some((_, value)) => value.parts.push(part),
            None => out.push((group, Value { parts: vec![part] })),
        }
    }
    let mut out: Vec<Value> = out.into_iter().map(|(_, v)| v).collect();
    for value in &mut out {
        // As it is read: the size before its limits, the upper row before the lower one.
        let cap = value.parts.iter().map(|p| p.cap).fold(0.0, f64::max);
        let small = |p: &Part| p.cap <= SMALL * cap || p.alone;
        let row = |p: &Part| (3.0 * p.foot / cap).round();
        value.parts.sort_by(|a, b| {
            let by = small(a).cmp(&small(b));
            by.then(row(a).total_cmp(&row(b)))
                .then(a.area.x0.total_cmp(&b.area.x0))
        });
    }
    (out, left)
}
