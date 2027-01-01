//! The part of the plan as the check takes it (slices/11-check): bodies that are added, kept or cut away, each number a sum of
//! sizes. A number that is no such sum (a root, an angle) or a shape that the check has no word for gives none, and then the check
//! says nothing about this part.
//! Provenance: original code; plane geometry. The steps are those of `plugin/src/build/steps.rs` of this repository.

use crate::again_loops::Loop;
use crate::again_num::{SAME, Sizes, Two, sum, times};
use crate::model::{Extent, Feature, How};
use crate::solid::{Solid, others};
use pdf2sc_check::part::{Body, Does, Num, Part, Shape};

/// Places in the box of the part at which it is asked whether both have the same.
const ASKED: u32 = 4000;

/// Places along each side of a cut at which it is asked whether the part is there.
const LOOKS: u32 = 12;

pub struct Reader<'a> {
    pub sizes: &'a Sizes<'a>,
    values: Vec<f64>,
    /// The two ends of the first body along each axis. What goes on past it ends there.
    room: Option<[Two; 3]>,
}

impl Reader<'_> {
    pub fn at(&self, n: &Num) -> f64 {
        n.at(&self.values)
    }

    pub fn same(&self, a: &Num, b: &Num) -> bool {
        (self.at(a) - self.at(b)).abs() < SAME
    }

    /// What goes past the first body ends at its face: how far a cut goes on in the air is no size of the part.
    fn within(&self, n: Num, axis: usize) -> Num {
        let Some(room) = &self.room else { return n };
        let [low, high] = &room[axis];
        let at = self.at(&n);
        if at < self.at(low) + SAME {
            low.clone()
        } else if at > self.at(high) - SAME {
            high.clone()
        } else {
            n
        }
    }

    /// The two ends of a feature along its axis, the first one where its sketch lies.
    fn ends(&self, feature: &Feature) -> Option<Two> {
        let at = match &feature.offset {
            Some(offset) => self.sizes.num(offset)?,
            None => Num::fixed(0.0),
        };
        Some(match &feature.extent {
            Extent::Through => [at, self.room.as_ref()?[feature.axis][1].clone()],
            Extent::Far {
                distance,
                negative,
                back,
                ..
            } => {
                let sign = if *negative { -1.0 } else { 1.0 };
                let to = sum(&at, sign, &self.sizes.num(distance)?);
                let from = match back {
                    Some(back) => sum(&at, -sign, &self.sizes.num(back)?),
                    None => at,
                };
                [from, to]
            }
            Extent::Around { .. } => return None,
        })
    }

    fn shape(&self, one: Loop, axis: usize, [from, to]: Two, narrower: bool) -> Option<Shape> {
        Some(match one {
            Loop::Circle(at, wide) => {
                let deep = sum(&to, -1.0, &from);
                let sign = self.at(&deep).signum();
                let end = if narrower {
                    sum(&wide, -2.0 * sign, &deep)
                } else {
                    wide.clone()
                };
                Shape::Round {
                    axis,
                    at,
                    wide: [wide, end],
                    from: self.within(from, axis),
                    to: self.within(to, axis),
                }
            }
            Loop::Corners(_) if narrower => return None,
            Loop::Corners(mut corners) => {
                let across = others(axis);
                for corner in &mut corners {
                    corner.at = [0, 1].map(|k| self.within(corner.at[k].clone(), across[k]));
                }
                Shape::Pushed {
                    axis,
                    corners,
                    from: self.within(from, axis),
                    to: self.within(to, axis),
                }
            }
        })
    }

    /// A cut that goes on through the air ends where the part does: there it could seem to cross another one. `made`: what is there
    /// before this cut.
    fn to_the_part(&self, shape: Shape, made: &[Body]) -> Shape {
        let (axis, from, to) = match &shape {
            Shape::Pushed { axis, from, to, .. } => (*axis, from, to),
            Shape::Round {
                axis,
                wide,
                from,
                to,
                ..
            } if self.same(&wide[0], &wide[1]) => (*axis, from, to),
            Shape::Round { .. } => return shape,
        };
        let alone = |shape: Shape| {
            let does = Does::Add;
            let bodies = vec![Body { shape, does }];
            Part { bodies }.made(&self.values)
        };
        let (cut, part) = (alone(shape.clone()), made.to_vec());
        let part = Part { bodies: part }.made(&self.values);
        let backwards = self.at(from) > self.at(to);
        let (low, high) = if backwards { (to, from) } else { (from, to) };
        let inside =
            |n: &Num| self.at(low) + SAME < self.at(n) && self.at(n) < self.at(high) - SAME;
        let mut levels = vec![low.clone(), high.clone()];
        levels.extend(places(made, axis).filter(inside));
        levels.sort_by(|a, b| self.at(a).total_cmp(&self.at(b)));
        let [a, b] = others(axis);
        let meets = |two: &[Num]| {
            let (from, to) = (self.at(&two[0]), self.at(&two[1]));
            (0..LOOKS.pow(2) * 3).any(|n| {
                let share = |n: u32, of: u32| (f64::from(n % of) + 0.5) / f64::from(of);
                let mut p = [0.0; 3];
                p[a] = cut.low[a] + (cut.high[a] - cut.low[a]) * share(n, LOOKS);
                p[b] = cut.low[b] + (cut.high[b] - cut.low[b]) * share(n / LOOKS, LOOKS);
                p[axis] = from + (to - from) * share(n / LOOKS.pow(2), 3);
                cut.inside(p) && part.inside(p)
            })
        };
        let full: Vec<bool> = levels.windows(2).map(meets).collect();
        let (Some(first), Some(last)) =
            (full.iter().position(|f| *f), full.iter().rposition(|f| *f))
        else {
            return shape;
        };
        let mut ends = [levels[first].clone(), levels[last + 1].clone()];
        if backwards {
            ends.reverse();
        }
        let mut out = shape;
        match &mut out {
            Shape::Pushed { from, to, .. } | Shape::Round { from, to, .. } => {
                [*from, *to] = ends;
            }
        }
        out
    }

    /// How large a loop is, to know the outer one.
    fn wide(&self, one: &Loop) -> f64 {
        match one {
            Loop::Circle(_, wide) => self.at(wide),
            Loop::Corners(corners) => {
                let all = corners.iter().map(|c| self.at(&c.at[0]));
                let low = all.clone().fold(f64::INFINITY, f64::min);
                all.fold(f64::NEG_INFINITY, f64::max) - low
            }
        }
    }

    /// The bodies of an extrusion. The loops inside of the outer one are holes in a body that is added or kept.
    fn pushed(&self, feature: &Feature, made: &[Body]) -> Option<Vec<Body>> {
        let ends = self.ends(feature)?;
        let lean = match &feature.extent {
            Extent::Far { lean, .. } => lean.as_ref(),
            _ => None,
        };
        // Around a mouth it leans by half a right angle. How long the point of a drill is goes by a tangent, and is no sum of sizes.
        if lean.is_some_and(|by| (by.value + 45.0).abs() > SAME) {
            return None;
        }
        let far = lean.is_some();
        let mut loops = self.loops(feature)?;
        loops.sort_by(|a, b| self.wide(b).total_cmp(&self.wide(a)));
        let shapes = loops.into_iter().enumerate();
        let body = |(n, one)| {
            let does = match feature.how {
                How::Cut => Does::Cut,
                How::New | How::Keep if n > 0 => Does::Cut,
                How::New | How::Join => Does::Add,
                How::Keep => Does::Keep,
            };
            let mut shape = self.shape(one, feature.axis, ends.clone(), far)?;
            if does == Does::Cut && !made.is_empty() {
                shape = self.to_the_part(shape, made);
            }
            Some(Body { shape, does })
        };
        shapes.map(body).collect()
    }

    /// The bodies of a profile that is turned around X: one round for each side of it that is not across the axis.
    fn turned(&self, feature: &Feature) -> Option<Vec<Body>> {
        let mut loops = self.loops(feature)?;
        let (Some(Loop::Corners(corners)), None) = (loops.pop(), loops.pop()) else {
            return None;
        };
        if corners.iter().any(|c| self.at(&c.round) != 0.0) {
            return None;
        }
        let n = corners.len();
        let at = |i: usize| [0, 1].map(|k| self.at(&corners[i % n].at[k]));
        let cross = |i: usize| at(i)[0] * at(i + 1)[1] - at(i + 1)[0] * at(i)[1];
        let around = (0..n).map(cross).sum::<f64>().signum();
        let mut out = Vec::new();
        for i in 0..n {
            let (a, b) = (at(i), at(i + 1));
            let long = b[0] - a[0];
            if long.abs() < SAME || a[1].max(b[1]) < SAME {
                continue;
            }
            // Along the outside a profile that runs against the clock goes back.
            let does = match (long * around < 0.0, feature.how) {
                (true, How::New | How::Join) => Does::Add,
                (true, How::Cut) | (false, How::New) => Does::Cut,
                _ => return None,
            };
            let (p, q) = (&corners[i].at, &corners[(i + 1) % n].at);
            let shape = Shape::Round {
                axis: 0,
                at: [Num::fixed(0.0), Num::fixed(0.0)],
                wide: [times(&p[1], 2.0), times(&q[1], 2.0)],
                from: self.within(p[0].clone(), 0),
                to: self.within(q[0].clone(), 0),
            };
            out.push(Body { shape, does });
        }
        Some(out)
    }

    /// The ends of these bodies along each axis, those that lie farthest out.
    fn reach(&self, bodies: &[Body]) -> Option<[Two; 3]> {
        let mut all: [Vec<Num>; 3] = Default::default();
        for body in bodies.iter().filter(|b| b.does == Does::Add) {
            match &body.shape {
                Shape::Pushed {
                    axis,
                    corners,
                    from,
                    to,
                } => {
                    all[*axis].extend([from.clone(), to.clone()]);
                    for (k, across) in others(*axis).into_iter().enumerate() {
                        all[across].extend(corners.iter().map(|c| c.at[k].clone()));
                    }
                }
                Shape::Round {
                    axis,
                    at,
                    wide,
                    from,
                    to,
                } => {
                    all[*axis].extend([from.clone(), to.clone()]);
                    for (k, across) in others(*axis).into_iter().enumerate() {
                        let side = |half| wide.iter().map(move |w| sum(&at[k], half, w));
                        all[across].extend(side(0.5).chain(side(-0.5)));
                    }
                }
            }
        }
        let ends = all.map(|mut one| {
            one.sort_by(|a, b| self.at(a).total_cmp(&self.at(b)));
            Some([one.first()?.clone(), one.last()?.clone()])
        });
        let [Some(x), Some(y), Some(z)] = ends else {
            return None;
        };
        Some([x, y, z])
    }
}

/// Where these bodies begin and end along an axis, or have a corner.
fn places(bodies: &[Body], axis: usize) -> impl Iterator<Item = Num> {
    let of = move |body: &Body| match &body.shape {
        Shape::Pushed {
            axis: its,
            corners,
            from,
            to,
        } => match others(*its).iter().position(|a| *a == axis) {
            None => vec![from.clone(), to.clone()],
            Some(k) => corners.iter().map(|c| c.at[k].clone()).collect(),
        },
        Shape::Round {
            axis: its,
            from,
            to,
            ..
        } if *its == axis => vec![from.clone(), to.clone()],
        Shape::Round { .. } => Vec::new(),
    };
    bodies.iter().flat_map(of)
}

/// Whether both have the same at places all over the box: a feature that was told wrongly here must not speak about the part.
fn alike(part: &Part, values: &[f64], unit: f64, solid: &Solid) -> bool {
    let made = part.made(values);
    let [low, high] = solid.ends;
    // Steps by roots that have no common measure never come back to a place.
    let steps = [2f64, 3.0, 5.0].map(f64::sqrt);
    (0..ASKED).all(|n| {
        let p = [0, 1, 2].map(|k| {
            let share = (0.5 + f64::from(n) * steps[k]).fract() * 1.04 - 0.02;
            low[k] + (high[k] - low[k]) * share
        });
        solid.has(p) == made.inside(p.map(|x| x / unit))
    })
}

/// A round bar is built as a block that a view keeps the round of. Then nothing of the block is left, and its sides are no numbers of
/// the part that a size could fix: the round alone is the same.
fn round_alone(bodies: &[Body]) -> Option<Vec<Body>> {
    let [first, round, rest @ ..] = bodies else {
        return None;
    };
    let is_round = matches!(round.shape, Shape::Round { .. }) && round.does == Does::Keep;
    let alone = Body {
        shape: round.shape.clone(),
        does: Does::Add,
    };
    (is_round && first.does == Does::Add).then(|| [&[alone], rest].concat())
}

/// The part, as long as the check can take it.
pub fn part(features: &[Feature], sizes: &Sizes, solid: &Solid) -> Option<Part> {
    let mut read = Reader {
        sizes,
        values: sizes.values(),
        room: None,
    };
    let mut bodies = Vec::new();
    for feature in features {
        let more = match feature.extent {
            Extent::Around { .. } => read.turned(feature)?,
            _ => read.pushed(feature, &bodies)?,
        };
        if read.room.is_none() {
            read.room = Some(read.reach(&more)?);
        }
        bodies.extend(more);
    }
    if let Some(bodies) = round_alone(&bodies) {
        let part = Part { bodies };
        if alike(&part, &read.values, sizes.unit, solid) {
            return Some(part);
        }
    }
    let part = Part { bodies };
    alike(&part, &read.values, sizes.unit, solid).then_some(part)
}
