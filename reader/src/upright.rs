//! Turns a sheet upright that lies on its side, on its head, or a little askew: which way is up say its letters, and by how
//! much it is askew say its long lines and its letters together.
//! Provenance: original code.

use crate::Page;
use crate::shapes::{Point, distance};
use std::f64::consts::{FRAC_PI_2, TAU};

/// Of all letters, so many have to stand one way. Numbers beside upright lines are read from the right on many sheets.
const MOST: f64 = 0.75;
/// Fewer letters say nothing about a whole sheet.
const LETTERS: f64 = 12.0;
/// Radians: a sheet that is farther off is drawn so.
const ASKEW: f64 = 0.09;
/// Radians: less than this is none. Over a sheet of 1 m it is a third of a millimeter.
const LEVEL: f64 = 0.0003;
/// Of the length of all long lines, so much has to lie the same way.
const LINES: f64 = 0.8;
/// Radians: how far lines, and letters, of one sheet lie apart.
const SAME: f64 = 0.0015;
const SAME_LETTERS: f64 = 0.01;

/// A turn of the page, clockwise as a person sees it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Turn {
    pub quarters: u8,
    pub askew: f64,
}

/// What a turn does to a place on a page of one size.
#[derive(Clone, Copy)]
pub struct Turned {
    cos: f64,
    sin: f64,
    from: Point,
    to: Point,
}

impl Turned {
    /// The page has room for all of it, and its middle stays the middle.
    pub fn new(turn: Turn, [width, height]: Point) -> Self {
        let (s, c) = turn.askew.sin_cos();
        let (cos, sin) = match turn.quarters % 4 {
            0 => (c, s),
            1 => (-s, c),
            2 => (-c, -s),
            _ => (s, -c),
        };
        let wide = width * cos.abs() + height * sin.abs();
        let high = width * sin.abs() + height * cos.abs();
        Self {
            cos,
            sin,
            from: [width / 2.0, height / 2.0],
            to: [wide / 2.0, high / 2.0],
        }
    }

    pub fn size(&self) -> Point {
        self.to.map(|n| n * 2.0)
    }

    fn way(&self, [x, y]: Point) -> Point {
        [x * self.cos - y * self.sin, x * self.sin + y * self.cos]
    }

    pub fn on(&self, p: Point) -> Point {
        let [x, y] = self.way([p[0] - self.from[0], p[1] - self.from[1]]);
        [x + self.to[0], y + self.to[1]]
    }

    /// Where a place of the turned page was before.
    #[cfg(feature = "picture")]
    pub fn back(&self, p: Point) -> Point {
        let [x, y] = [p[0] - self.to[0], p[1] - self.to[1]];
        let [u, v] = [x * self.cos + y * self.sin, y * self.cos - x * self.sin];
        [u + self.from[0], v + self.from[1]]
    }
}

/// From the nearest quarter: which one it is, and how far off.
fn quarter(angle: f64) -> (u8, f64) {
    let near = (angle / FRAC_PI_2).round();
    (near.rem_euclid(4.0) as u8, angle - near * FRAC_PI_2)
}

/// The value in the middle by weight, and how much of the weight lies within `apart` of it.
fn middle(mut all: Vec<(f64, f64)>, apart: f64) -> Option<(f64, f64)> {
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    let whole: f64 = all.iter().map(|a| a.1).sum();
    let mut sum = 0.0;
    let middle = all.iter().find(|a| {
        sum += a.1;
        sum >= whole / 2.0
    })?;
    let near = all.iter().filter(|a| (a.0 - middle.0).abs() <= apart);
    let (weight, all) = near.fold((0.0, 0.0), |(w, s), a| (w + a.1, s + a.0 * a.1));
    Some((all / weight, weight / whole))
}

impl Page {
    /// How far it has to be turned to stand upright; `None` when it does, or when nobody can say.
    pub fn turn(&self) -> Option<Turn> {
        let letters = |t: &crate::Text| t.text.chars().filter(|c| !c.is_whitespace()).count();
        let texts: Vec<(u8, f64, f64)> = self
            .texts
            .iter()
            .map(|t| {
                let (way, off) = quarter(t.along[1].atan2(t.along[0]));
                (way, off, letters(t) as f64)
            })
            .collect();
        let whole: f64 = texts.iter().map(|t| t.2).sum();
        let of = |way: u8| texts.iter().filter(move |t| t.0 == way);
        let way = (0..4).find(|w| of(*w).map(|t| t.2).sum::<f64>() >= MOST * whole)?;
        if whole < LETTERS {
            return None;
        }
        let turn = Turn {
            quarters: (4 - way) % 4,
            askew: self
                .askew(of(way).map(|t| (t.1, t.2)).collect())
                .unwrap_or(0.0),
        };
        (turn.quarters != 0 || turn.askew != 0.0).then_some(turn)
    }

    /// `letters`: how far each text is off its quarter, and its weight.
    fn askew(&self, letters: Vec<(f64, f64)>) -> Option<f64> {
        let long = 0.05 * self.width.max(self.height);
        let line = |[a, b]: &[Point; 2]| {
            let off = quarter((b[1] - a[1]).atan2(b[0] - a[0])).1;
            (off, distance(*a, *b))
        };
        // A slanted line of the part is not askew.
        let lines = self.lines.iter().map(|l| line(&l.0));
        let lines = lines.filter(|l| l.1 >= long && l.0.abs() <= ASKEW);
        let (lines, share) = middle(lines.collect(), SAME)?;
        let (letters, agree) = middle(letters, SAME_LETTERS)?;
        let sure = share >= LINES && agree >= LINES && (lines - letters).abs() <= SAME_LETTERS;
        (sure && lines.abs() > LEVEL).then_some(-lines)
    }

    pub(crate) fn turned(&mut self, turn: Turn) {
        let to = Turned::new(turn, [self.width, self.height]);
        let on = |p: &mut Point| *p = to.on(*p);
        let by = f64::from(turn.quarters) * FRAC_PI_2 + turn.askew;
        for text in &mut self.texts {
            on(&mut text.at);
            text.along = to.way(text.along);
        }
        for comment in &mut self.comments {
            comment.corners.iter_mut().for_each(on);
        }
        self.lines
            .iter_mut()
            .for_each(|l| l.0.iter_mut().for_each(on));
        for (arc, _) in &mut self.arcs {
            on(&mut arc.centre);
            arc.flat
                .iter_mut()
                .for_each(|f| f.ring.iter_mut().for_each(on));
            // A whole round begins where it began: it has no ends that count.
            if arc.sweep < TAU {
                arc.from =
                    (arc.from + by + std::f64::consts::PI).rem_euclid(TAU) - std::f64::consts::PI;
            }
        }
        let shapes = self.fills.iter_mut().chain(&mut self.blot_shapes);
        shapes.flatten().for_each(on);
        let opaque = self.opaque.0.iter_mut().chain(&mut self.picture_boxes.0);
        let boxes = self.blots.iter_mut().chain(opaque);
        for [left, top, right, bottom] in boxes {
            let corners = [
                [*left, *top],
                [*right, *top],
                [*right, *bottom],
                [*left, *bottom],
            ]
            .map(|p| to.on(p));
            let ends = |k: usize| {
                let all = corners.iter().map(move |p| p[k]);
                (
                    all.clone().fold(f64::MAX, f64::min),
                    all.fold(f64::MIN, f64::max),
                )
            };
            ((*left, *right), (*top, *bottom)) = (ends(0), ends(1));
        }
        [self.width, self.height] = to.size();
    }
}
