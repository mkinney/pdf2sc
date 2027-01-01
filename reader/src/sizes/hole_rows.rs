//! The rows of a table of holes (#201) as sizes at the circles that they fit. What the sheet says beside the table counts first: a
//! circle keeps the size that it has, a number at a line is no name, and a circle that something points at is no mark.
//! Provenance: original code; plane geometry. The rules are docs/decisions/201-hole-table.md.

use super::arrows::arrows_of;
use super::doubt::Doubt;
use super::drawn_words::is_in_row;
use super::finish::doubt_file;
use super::geometry::{Area, box_of, holds, round};
use super::ground::Ground;
use super::hole_cells::GAP;
use super::hole_table::{Holes, Off, Row, Table, number, table_of, whole};
use super::leaders::{circles_at, circles_of, leaders_of};
use super::letters::tidy;
use super::tries::read_page;
use super::{Kind, Size, Sizes, Unit};
use crate::shapes::{Arc, Point, distance};
use crate::{Page, Refusal, Text};
use std::collections::HashSet;

/// Points: so far a circle may lie from its place, and a share of the way from the origin.
const SLIP: f64 = 0.6;
const SHARE: f64 = 0.001;
/// Points: by so much its radius may differ.
const ROUND: f64 = 0.4;
/// Points: how far a mark of a size may be from its circle.
const ON: f64 = 0.3;

/// How long a point is, by the longest length that fits. A doubt about the whole file says nothing against its number.
fn per_point(all: &Sizes) -> Option<f64> {
    let of_file = |d: &Doubt| {
        matches!(
            d,
            Doubt::UnsureLines | Doubt::MoreComments | Doubt::FontMissing
        )
    };
    let is_good = |s: &&Size| {
        let fits = s.fits == Some(true) && !s.reference && !s.points.is_empty();
        s.kind == Kind::Length && fits && s.doubts.iter().all(of_file)
    };
    let lengths = all.sizes.iter().filter(is_good);
    let long = lengths.filter_map(|s| Some((distance(s.points[0], s.points[1]), s.value?)));
    let longest = long.max_by(|a, b| a.0.total_cmp(&b.0));
    longest.map(|(points, value)| value / points)
}

/// Whether this size of a round stands at this circle.
fn is_at(s: &Size, centre: Point, radius: f64) -> bool {
    let on = |p: &Point| (distance(*p, centre) - radius).abs() < ON;
    let is_round = matches!(s.kind, Kind::Diameter | Kind::Radius);
    is_round && !s.points.is_empty() && s.points.iter().all(on)
}

/// Whether it is one that counts, and says this diameter.
fn says(s: &Size, across: f64) -> bool {
    let by = if s.kind == Kind::Radius { 2.0 } else { 1.0 };
    !s.reference && s.value.is_some_and(|v| (by * v - across).abs() < 1e-6)
}

/// Whether an arrow points at the mark of the origin, and does not come from its own text.
fn is_pointed_at(page: &Page, holes: &Holes, own: &Text) -> bool {
    let ground = Ground::new(page);
    let circles = circles_of(&ground, &HashSet::new());
    let arrows = arrows_of(&ground);
    let [x, y] = own.at;
    let text = [x, y - own.height, x + own.width, y];
    arrows.all.iter().any(|a| {
        let at = circles_at(&ground, a, &circles).into_iter();
        let mut at = at.map(|t| &circles[t.circle]);
        let is_mark = at
            .any(|c| distance(c.centre, holes.origin) < ON && (c.radius - holes.radius).abs() < ON);
        let from = || leaders_of(&ground, &arrows.ends, a).into_iter();
        let from_own = || {
            let mut ends = from().filter_map(|path| path.last().copied());
            ends.any(|end| holds(text, end, 2.0 * own.height))
        };
        is_mark && !from_own()
    })
}

impl Row {
    fn size(&self, page: &Page, kind: Kind, text: &str, value: f64, points: Vec<Point>) -> Size {
        let at = round(self.at);
        let mut size = Size {
            kind,
            text: text.into(),
            value: Some(value),
            tolerance: None,
            count: 1,
            counted: true,
            others: Vec::new(),
            words: Vec::new(),
            points: points.into_iter().map(round).collect(),
            fits: Some(true),
            reference: false,
            basic: false,
            from_zero: false,
            doubts: Vec::new(),
            told: vec![format!("From the row {} of the table of holes.", self.name)],
            alike: Vec::new(),
            corners: [at; 4],
            at,
        };
        doubt_file(page, &mut size);
        size
    }

    /// What stands in it beside its numbers, and letters that are only drawn there.
    fn doubts(&self, wide: Point, drawn: &[Area]) -> Vec<Doubt> {
        let [x, y] = [wide, [self.at[1] - self.high, self.at[1]]];
        let far = GAP * self.high;
        let is_drawn = is_in_row(drawn, &[x[0] - far, y[0], x[1] + far, y[1]]);
        let its = self.more.iter().cloned().map(Doubt::Row);
        its.chain(is_drawn.then_some(Doubt::DrawnText)).collect()
    }
}

impl Table {
    /// The circle of each row, when it is exactly there and no other row has it. `by`: how long a point is.
    fn circles<'a>(&self, page: &'a Page, by: f64) -> Vec<Option<&'a Arc>> {
        let origin = self.holes.origin;
        let mut out: Vec<Option<&Arc>> = Vec::new();
        for row in &self.rows {
            let [x, y, across] = row.value;
            let at = [origin[0] + x / by, origin[1] - y / by];
            let slip = SLIP + SHARE * distance(origin, at);
            let fits = |c: &&Arc| {
                let mut taken = out.iter().flatten();
                distance(c.centre, at) < slip
                    && (c.radius - across / by / 2.0).abs() < ROUND
                    && taken.all(|t| distance(t.centre, c.centre) > slip)
            };
            let found = whole(page).find(fits);
            out.push(found);
        }
        out
    }

    /// Which size of the sheet each row has already: the one at its circle, or an equal one that counts more holes than its own.
    fn sized(&self, circles: &[Option<&Arc>], all: &[Size]) -> Vec<Option<usize>> {
        let at = |s: &Size, i: usize| circles[i].is_some_and(|c| is_at(s, c.centre, c.radius));
        let across = |i: usize| self.rows[i].value[2];
        let mut out = vec![None; circles.len()];
        for (n, s) in all.iter().enumerate() {
            let mut its = (0..circles.len()).filter(|i| at(s, *i) && says(s, across(*i)));
            let Some(own) = its.next().filter(|i| out[*i].is_none()) else {
                continue;
            };
            out[own] = Some(n);
            let free = |i: &usize| {
                let is_free = circles[*i].is_some() && !all.iter().any(|o| at(o, *i));
                is_free && across(*i) == across(own)
            };
            let more = (0..circles.len())
                .filter(free)
                .filter(|i| out[*i].is_none());
            let more: Vec<usize> = more.take(s.count.saturating_sub(1) as usize).collect();
            more.into_iter().for_each(|i| out[i] = Some(n));
        }
        out
    }

    /// Whether the circle at the origin is only its mark: smaller than each hole of the table, and no size or arrow is at it.
    fn is_mark(&self, page: &Page, circles: &[Option<&Arc>], all: &Sizes, by: f64) -> bool {
        let Holes { origin, radius, .. } = self.holes;
        let rows = self.rows.iter().zip(circles);
        let radii = rows.map(|(r, c)| c.map_or(r.value[2] / by / 2.0, |c| c.radius));
        let least = radii.fold(f64::INFINITY, f64::min);
        let mut taken = circles.iter().flatten();
        radius < least - ON
            && !taken.any(|c| distance(c.centre, origin) < SLIP)
            && !all.sizes.iter().any(|s| is_at(s, origin, radius))
            && !is_pointed_at(page, &self.holes, &page.texts[self.mark])
    }

    /// Puts the rows to the sizes.
    fn put(mut self, page: &Page, all: &mut Sizes, by: f64) {
        let origin = self.holes.origin;
        let circles = self.circles(page, by);
        if !self.is_mark(page, &circles, all, by) {
            self.holes.radius = 0.0;
        }
        let sized = self.sized(&circles, &all.sizes);
        let mut placed: [Vec<(f64, usize)>; 2] = Default::default();
        for ((row, circle), sized) in self.rows.iter().zip(circles).zip(sized) {
            let Some(c) = circle else {
                let [x, y, across] = &row.said;
                let across = across.trim_start_matches('Ø');
                let ([left, right], low) = (self.wide, row.at[1]);
                let high = low - row.high;
                self.holes.off.push(Off {
                    name: row.name.clone(),
                    text: format!("{}: X {x}, Y {y}, Ø{across}", row.name),
                    corners: [[left, low], [right, low], [right, high], [left, high]].map(round),
                });
                continue;
            };
            let doubts = row.doubts(self.wide, &all.drawn);
            if let Some(i) = sized {
                all.sizes[i].doubts.extend(doubts);
            } else {
                let on = |turn: f64| {
                    let (sin, cos) = (turn * std::f64::consts::TAU).sin_cos();
                    [c.centre[0] + c.radius * cos, c.centre[1] + c.radius * sin]
                };
                let said = format!("Ø{}", row.said[2].trim_start_matches('Ø').trim());
                let marks = [0.1, 0.45, 0.8].map(on).to_vec();
                let mut size = row.size(page, Kind::Diameter, &said, row.value[2], marks);
                size.doubts.extend(doubts);
                all.sizes.push(size);
            }
            for (k, name) in ["X", "Y"].into_iter().enumerate() {
                let v = row.value[k];
                // Holes in one line share the length to it.
                if let Some((_, i)) = placed[k].iter().find(|p| p.0 == v) {
                    all.sizes[*i].told[0] += &format!(", {}", row.name);
                } else if v != 0.0 {
                    let mut from = c.centre;
                    from[k] = origin[k];
                    let said = row.said[k].trim_start_matches(['+', '-']);
                    let ends = vec![from, c.centre];
                    let mut size = row.size(page, Kind::Length, said, v.abs(), ends);
                    size.told = vec![format!("From the table of holes: {name} of {}", row.name)];
                    placed[k].push((v, all.sizes.len()));
                    all.sizes.push(size);
                }
            }
        }
        all.holes = Some(self.holes);
    }

    /// The names of the holes that stand beside their circles in the view too. A number can be a size as well: it is a name only when
    /// no line has it, and when each hole has exactly one such number.
    fn labels(&self, page: &Page, all: &Sizes, by: f64) -> Vec<usize> {
        let middle = |t: &Text| [t.at[0] + t.width / 2.0, t.at[1] - t.height / 2.0];
        let at_line = |t: &Text| {
            let here = |s: &Size| holds(box_of(&s.corners), middle(t), 0.0);
            all.sizes.iter().any(|s| !s.points.is_empty() && here(s))
        };
        let (mut out, mut numbers, mut each) = (Vec::new(), Vec::new(), true);
        for (row, circle) in self.rows.iter().zip(self.circles(page, by)) {
            let is = |(i, t): &(usize, &Text)| {
                let near = |c: &Arc| distance(c.centre, middle(t)) < c.radius + 3.0 * t.height;
                !self.texts.contains(i) && tidy(&t.text) == row.name && circle.is_some_and(near)
            };
            let its = page.texts.iter().enumerate().filter(is);
            if number(&row.name).is_none() {
                out.extend(its.map(|t| t.0));
                continue;
            }
            let its: Vec<usize> = its.filter(|t| !at_line(t.1)).map(|t| t.0).collect();
            each &= its.len() == 1;
            numbers.extend(its);
        }
        if each {
            out.extend(numbers);
        }
        out
    }
}

/// The sizes of the page, those of a table of holes among them. `chosen`: the unit that a person chose, or a guess (`is_guess`).
pub fn read(page: &Page, chosen: Option<Unit>, is_guess: bool) -> Result<Sizes, Refusal> {
    if let Some(mut table) = table_of(page) {
        let mut all = read_page(page, chosen, is_guess, &table.texts)?;
        // When no length says the scale, nothing is known about the circles.
        if let Some(mut by) = per_point(&all) {
            let labels = table.labels(page, &all, by);
            if !labels.is_empty() {
                table.texts.extend(labels);
                all = read_page(page, chosen, is_guess, &table.texts)?;
                by = per_point(&all).unwrap_or(by);
            }
            table.put(page, &mut all, by);
            return Ok(all);
        }
    }
    read_page(page, chosen, is_guess, &HashSet::new())
}
