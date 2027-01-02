//! What the sizes say about a ring that is drawn a little flatter than round (#598, flat_rounds.rs). A Ø or R at it that fits both its
//! ways by the scale says that it is a circle, and nothing is marked. Two different sizes at it say that it is none. Else it is a circle
//! with a mark: at its size, and for the whole sheet.
//! Provenance: original code.

use super::ground::{Ground, Round};
use super::scale::is_off;
use super::{Doubt, Kind, Size, Sizes, Unit};
use crate::shapes::{Flat, Point, distance};
use crate::{Page, Refusal};
use std::fmt;

/// Points: so near to a ring is what stands at it.
const AT: f64 = 0.5;
/// Two sizes of one ring differ by less than this share. What differs by more is a size of something else.
const NEAR: f64 = 0.06;

/// A ring that is taken as a circle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlatRound {
    pub centre: Point,
    /// As wide as it is drawn, in points.
    pub long: f64,
    pub percent: u32,
    pub is_narrow: bool,
    /// A size stands at it, which has the doubt then. It does not prove that the ring is round.
    pub has_size: bool,
}

impl FlatRound {
    fn of(round: &Round, flat: &Flat, has_size: bool) -> Self {
        Self {
            centre: round.centre,
            long: flat.long,
            percent: flat.percent(),
            is_narrow: flat.is_narrow(),
            has_size,
        }
    }
}

/// `2 % flatter than round`.
impl fmt::Display for FlatRound {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let how = if self.is_narrow {
            "narrower"
        } else {
            "flatter"
        };
        write!(f, "{} % {how} than round", self.percent)
    }
}

/// What came out for the rings of a page.
#[derive(Default)]
pub struct Judged {
    /// The circles that no size proves.
    pub unproved: Vec<FlatRound>,
    /// The middles of those that are no circles.
    pub ovals: Vec<Point>,
}

impl Judged {
    /// These circles but for those of a symbol of the projection: they lie inside of its box, whole. `symbols`: the lower and the higher
    /// corner of each box.
    pub fn outside(&self, symbols: &[[Point; 2]]) -> Vec<FlatRound> {
        let is_in = |f: &FlatRound, [low, high]: &[Point; 2]| {
            let half = f.long / 2.0;
            (0..2).all(|k| low[k] <= f.centre[k] - half && f.centre[k] + half <= high[k])
        };
        let is_of_part = |f: &&FlatRound| !symbols.iter().any(|s| is_in(f, s));
        self.unproved.iter().filter(is_of_part).copied().collect()
    }
}

/// Does this size stand at the ring: on its circle, among those that it counts, or across it from side to side?
fn is_at(s: &Size, round: &Round, flat: &Flat) -> bool {
    let on = |p: &Point| (distance(*p, round.centre) - round.radius).abs() < AT;
    match (s.kind, s.points.as_slice()) {
        (Kind::Diameter | Kind::Radius, points) => {
            !points.is_empty() && points.iter().all(on)
                || s.alike.iter().any(|p| distance(*p, round.centre) < AT)
        }
        (Kind::Length, &[a, b]) => {
            // Its line lies beside the ring, in line with the middle one way.
            let middle = [0, 1].map(|k| (a[k] + b[k]) / 2.0 - round.centre[k]);
            let [dx, dy] = [0, 1].map(|k| (b[k] - a[k]).abs());
            let along = usize::from(dy > dx);
            let long = distance(a, b);
            dx.min(dy) < AT
                && middle[along].abs() < AT
                && middle[1 - along].abs() < 3.0 * flat.long
                && (flat.short - AT..flat.long + AT).contains(&long)
        }
        _ => false,
    }
}

/// How far across the ring is by this size.
fn across(s: &Size) -> Option<f64> {
    let by = if s.kind == Kind::Radius { 2.0 } else { 1.0 };
    s.value.map(|v| by * v)
}

/// Does it say by its sign and its number that the ring is round?
fn confirms(s: &Size, flat: &Flat, per_point: Option<f64>) -> bool {
    let is_round = matches!(s.kind, Kind::Diameter | Kind::Radius);
    let by = if s.kind == Kind::Radius { 2.0 } else { 1.0 };
    let fits = |value: f64, per_point: f64| {
        let both = [flat.long, flat.short];
        both.iter().all(|long| !is_off(value, long / by, per_point))
    };
    let own = s.value.zip(per_point).is_some_and(|(v, p)| fits(v, p));
    is_round && own && !s.doubts.contains(&Doubt::NoSign)
}

fn differ(all: &[f64]) -> bool {
    all.iter().enumerate().any(|(i, a)| {
        all[..i].iter().any(|b| {
            let apart = (a - b).abs() / a.max(*b);
            apart > 1e-6 && apart < NEAR
        })
    })
}

/// Looks at each such ring, and marks the sizes at it that do not confirm it. It comes before the sizes are put in order.
pub fn judge(sizes: &mut [Size], ground: &Ground, per_point: Option<f64>) -> Judged {
    let mut out = Judged::default();
    for round in &ground.arcs {
        let Some(flat) = &round.flat else { continue };
        let its = |s: &&mut Size| is_at(s, round, flat);
        let at: Vec<&Size> = sizes.iter().filter(|s| is_at(s, round, flat)).collect();
        let values: Vec<f64> = at.iter().filter_map(|s| across(s)).collect();
        let is_oval = differ(&values);
        if is_oval {
            out.ovals.push(round.centre);
        } else if at.iter().any(|s| confirms(s, flat, per_point)) {
            continue;
        }
        let drawn = FlatRound::of(round, flat, !at.is_empty());
        // An oval too: in a second reading it stays a circle.
        out.unproved.push(drawn);
        for s in sizes.iter_mut().filter(its) {
            // Of several holes with one size the flattest one is named.
            let before = s.doubts.iter_mut().find_map(|d| match d {
                Doubt::DrawnFlat(of) => Some(of),
                _ => None,
            });
            match before {
                Some(of) if of.percent >= drawn.percent => {}
                Some(of) => *of = drawn,
                None => s.doubts.push(Doubt::DrawnFlat(drawn)),
            }
        }
    }
    out
}

fn said_of(all: &[FlatRound]) -> Option<String> {
    let most = all.iter().max_by_key(|f| f.percent)?;
    Some(match all.len() {
        1 => format!("1 round is drawn {most}, and no size proves that it is a circle"),
        n => format!(
            "{n} rounds are not drawn quite round, one of them {most}, and no size proves that they are circles"
        ),
    })
}

impl Sizes {
    /// What a person is told of the rings that were taken as circles and that no size proves.
    pub fn flat_said(&self) -> Option<String> {
        said_of(&self.flat)
    }

    /// The same of those without a size. Each other one is named at its size.
    pub fn flat_alone(&self) -> Option<(Vec<FlatRound>, String)> {
        let alone = self.flat.iter().filter(|f| !f.has_size).copied();
        let alone: Vec<FlatRound> = alone.collect();
        let said = said_of(&alone)?;
        Some((alone, said))
    }
}

impl Page {
    /// The sizes of the page as `sizes_in` gives them. A ring at which two different sizes stand is no circle: it becomes its strokes
    /// again, and then the page is read once more.
    pub fn sizes_settled(&mut self, unit: Option<Unit>) -> Result<Sizes, Refusal> {
        let all = self.sizes_in(unit)?;
        if all.ovals.is_empty() {
            return Ok(all);
        }
        let is_one = |c: Point| all.ovals.iter().any(|o| distance(*o, c) < 1e-6);
        let which: Vec<bool> = self.arcs.iter().map(|(a, _)| is_one(a.centre)).collect();
        self.as_strokes(&which);
        self.sizes_in(unit)
    }
}
