//! The views of one part put together the way they belong, when no part can be made (#360): the view from the front on the plane XZ, the one
//! from above on XY and the one from the side on YZ, folded round one common corner. A further part stands beside the first.
//! Provenance: original code; where views stand in first and in third angle is the rule of the builder (build/sides.rs).

use crate::build::page::{Bounds, P};
use crate::build::together::Together;
use crate::file::Projection;

/// mm between two parts.
const APART: f64 = 20.0;

/// From where a view is seen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seen {
    Front,
    Above,
    Below,
    Right,
    Left,
    /// It belongs to the part, and stands beside no other view as one of its sides would: it stays where it is on the sheet.
    Beside,
}

/// Where the lines of a view go in its sketch.
#[derive(Clone, Debug)]
pub struct Place {
    pub plane: &'static str,
    /// mm from the plane of the design.
    pub offset: f64,
    pub seen: Seen,
    /// Where the corner of the part lies in the sketch.
    pub corner: P,
    /// The two ways of the sketch: how much of the paper's x and y, and what is added.
    ways: [[f64; 3]; 2],
}

impl Seen {
    /// Where the view stands in first-angle projection it is seen from the other side.
    fn of(side: usize, projection: Projection) -> Self {
        let third = [Seen::Left, Seen::Right, Seen::Above, Seen::Below];
        let is_third = projection == Projection::Third;
        third[if is_third { side } else { side ^ 1 }]
    }

    pub fn words(self) -> &'static str {
        match self {
            Seen::Front => ", from the front",
            Seen::Above => ", from above",
            Seen::Below => ", from below",
            Seen::Right => ", from the right",
            Seen::Left => ", from the left",
            Seen::Beside => "",
        }
    }
}

impl Place {
    /// As it stands on the sheet. `page`: its left, upper, right and lower end.
    pub fn flat(page: Bounds, by: f64) -> Self {
        Place {
            plane: "XY",
            offset: 0.0,
            seen: Seen::Beside,
            corner: [0.0, 0.0],
            ways: [[by, 0.0, -page[0] * by], [0.0, -by, page[3] * by]],
        }
    }

    /// mm for one unit of the page.
    pub fn by(&self) -> f64 {
        self.ways[0][0].abs()
    }

    /// `own`: the box of the view; `front`: that of the front view, whose lower left corner is the corner of the part. `size`: how wide and
    /// high the front view is, when the opposite side is drawn too: then this one stands on the far side.
    fn new(seen: Seen, [own, front]: [&Bounds; 2], by: f64, far: bool) -> Self {
        let across = [by, 0.0, -front[0] * by];
        let up = [0.0, -by, front[3] * by];
        let [wide, high] = [0, 1].map(|k| (front[k + 2] - front[k]) * by);
        let (plane, ways, far_off) = match seen {
            // On this plane the second way is that of -Z.
            Seen::Front | Seen::Beside => ("XZ", [across, up.map(|v| -v)], 0.0),
            Seen::Above => ("XY", [across, [0.0, -by, own[3] * by]], high),
            Seen::Below => ("XY", [across, [0.0, by, -own[1] * by]], 0.0),
            Seen::Right => ("YZ", [[by, 0.0, -own[0] * by], up], wide),
            Seen::Left => ("YZ", [[-by, 0.0, own[2] * by], up], 0.0),
        };
        Place {
            plane,
            offset: if far { far_off } else { 0.0 },
            seen,
            corner: [0.0, 0.0],
            ways,
        }
    }

    /// A place of the page in the sketch.
    pub fn at(&self, p: P) -> P {
        self.ways.map(|[x, y, more]| x * p[0] + y * p[1] + more)
    }

    /// The place of the page that lies here in the sketch.
    pub fn back(&self, p: P) -> P {
        let [[x, _, left], [_, y, up]] = self.ways;
        [(p[0] - left) / x, (p[1] - up) / y]
    }

    /// Whether what runs clockwise on the paper runs so in the sketch too.
    pub fn is_same_way(&self) -> bool {
        let [[a, b, _], [c, d, _]] = self.ways;
        a * d - b * c > 0.0
    }

    /// From where to where along X the view goes.
    fn along(&self, b: &Bounds) -> [f64; 2] {
        if self.plane == "YZ" {
            return [self.offset, self.offset];
        }
        let [p, q] = [self.at([b[0], b[1]])[0], self.at([b[2], b[3]])[0]];
        [p.min(q), p.max(q)]
    }

    fn move_by(&mut self, x: f64) {
        if self.plane == "YZ" {
            self.offset += x;
        } else {
            self.ways[0][2] += x;
            self.corner[0] += x;
        }
    }
}

/// On which side of the front view a view in line with it stands: left, right, above, below.
fn side(front: &Bounds, b: &Bounds, k: usize) -> usize {
    match (k, b[1 - k] < front[1 - k]) {
        (1, true) => 0,
        (1, false) => 1,
        (_, true) => 2,
        (_, false) => 3,
    }
}

/// The view that most others stand in line with. Of two it is the left one, and the one that the other is seen from above of.
fn front(part: &[usize], together: &Together, boxes: &[Bounds], projection: Projection) -> usize {
    let its = |i: usize| together.links.iter().filter(move |(of, _)| of.contains(&i));
    let area = |i: usize| (boxes[i][2] - boxes[i][0]) * (boxes[i][3] - boxes[i][1]);
    if let (&[a, b], Some((_, k))) = (part, its(part[0]).next()) {
        let first = boxes[a][1 - k] < boxes[b][1 - k];
        let takes_first = *k == 1 || projection == Projection::First;
        return if first == takes_first { a } else { b };
    }
    let most = part.iter().copied().max_by(|a, b| {
        let n = its(*a).count().cmp(&its(*b).count());
        n.then(area(*a).total_cmp(&area(*b)))
    });
    most.unwrap_or_default()
}

/// The projection of a sheet that does not say it. Hardly anybody draws a view from below: so the one that stands above or below a front view
/// is taken as seen from above. `usual`: when no view says it, or two say something else.
pub fn guess(together: &Together, boxes: &[Bounds], usual: Projection) -> Projection {
    let mut found: Option<Projection> = None;
    // Of two views each can be the front view.
    for part in together.parts.iter().filter(|p| p.len() > 2) {
        let front = front(part, together, boxes, usual);
        for (of, _) in together
            .links
            .iter()
            .filter(|(of, k)| *k == 0 && of.contains(&front))
        {
            let other = if of[0] == front { of[1] } else { of[0] };
            let is_above = boxes[other][1] < boxes[front][1];
            let its = if is_above {
                Projection::Third
            } else {
                Projection::First
            };
            if found.is_some_and(|f| f != its) {
                return usual;
            }
            found = Some(its);
        }
    }
    found.unwrap_or(usual)
}

/// How the views of one part stand, each with its number.
fn of_a_part(
    part: &[usize],
    together: &Together,
    boxes: &[Bounds],
    projection: Projection,
    by: f64,
) -> Vec<(usize, Place)> {
    let front = front(part, together, boxes, projection);
    let its = &boxes[front];
    let mut sides: [Option<(f64, usize)>; 4] = [None; 4];
    for (of, k) in &together.links {
        let other = match *of {
            [a, b] if a == front => b,
            [a, b] if b == front => a,
            _ => continue,
        };
        let b = &boxes[other];
        let far = (b[1 - k] - its[3 - k]).max(its[1 - k] - b[3 - k]);
        let on = &mut sides[side(its, b, *k)];
        if on.is_none_or(|(near, _)| far < near) {
            *on = Some((far, other));
        }
    }
    let one = |i: &usize| {
        let own = [&boxes[*i], its];
        let on = sides.iter().position(|s| s.is_some_and(|(_, v)| v == *i));
        let place = match on {
            _ if *i == front => Place::new(Seen::Front, own, by, false),
            Some(on) => {
                let far = sides[on ^ 1].is_some();
                Place::new(Seen::of(on, projection), own, by, far)
            }
            None => Place::new(Seen::Beside, own, by, false),
        };
        (*i, place)
    };
    part.iter().map(one).collect()
}

/// The place of each view, with its number from 0. None when no part has two views: then they stay as they stand on the sheet.
/// `boxes`: those of all shapes.
pub fn folded(
    together: &Together,
    boxes: &[Bounds],
    projection: Projection,
    by: f64,
) -> Option<Vec<(usize, Place)>> {
    if !together.parts.iter().any(|p| p.len() > 1) {
        return None;
    }
    let mut out: Vec<(usize, Place)> = Vec::new();
    let mut end: Option<f64> = None;
    for part in &together.parts {
        let mut its = of_a_part(part, together, boxes, projection, by);
        let ends = its.iter().map(|(i, p)| p.along(&boxes[*i]));
        let [low, high] = ends.fold([f64::INFINITY, f64::NEG_INFINITY], |[a, b], [c, d]| {
            [a.min(c), b.max(d)]
        });
        // The corner of the first part is the origin of the design.
        let by = end.map_or(0.0, |end| end + APART - low);
        its.iter_mut().for_each(|(_, p)| p.move_by(by));
        end = Some(high + by);
        out.extend(its);
    }
    Some(out)
}

/// Where the views begin along X, so that the sheet can stand beside them.
pub fn begins(all: &[(usize, Place)], boxes: &[Bounds]) -> f64 {
    let lows = all.iter().map(|(i, p)| p.along(&boxes[*i])[0]);
    lows.fold(0.0, f64::min)
}
