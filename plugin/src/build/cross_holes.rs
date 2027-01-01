//! Round holes across a turned part (#378): the view from the side shows each as a whole circle on the axis. They are taken out of the
//! views, with their walls in the other views, so that the part is turned without them; cross_build.rs cuts them. A second view from
//! the side, which has the mouth of a hole as a curve, a straight line or a gap, is put aside until the comparison (look_curve.rs).
//! Provenance: original code; plane geometry. The rule is docs/decisions/378-cross-holes.md.

use super::axis_holes::is_at;
use super::far_wall::ONE_WALL;
use super::given::Turn;
use super::lack::Lack;
use super::page::{Arc, Line, Role, TOUCH, View, circle, dist, near};
use super::plan::{Plan, Which};
use super::views::Chosen;
use super::which_end::of_chosen;
use super::{Given, Res, Stop};
use crate::file::{File, Kind};

/// Points: a circle that is so near to the axis stands on it.
const EVEN: f64 = 0.2;
/// Points: two views that stand in line, and are as large.
const IN_LINE: f64 = 1.0;
/// Nobody sees it: the first question stays.
pub const NO_HOLE: &str = "a turned part without a hole across it";

pub struct CrossHoles {
    /// The number of the view from the side.
    pub side: usize,
    pub holes: Vec<Arc>,
    /// The other views' dashed lines of the holes, with the number of the view in `drawn`.
    pub walls: Vec<(usize, Line)>,
    /// A view of an end has a round that the view from the side does not show: the part can be hollow.
    pub unseen: bool,
    /// The views as they are drawn. The second one from the side is the last.
    pub drawn: Vec<View>,
    /// Where that one stands below the other one.
    second: Option<bool>,
}

/// The plan of a turned part with holes across its axis, when the sheet makes none without them. `out`: what came of it before. Its
/// question stays, also when something can be taken for it, unless only a size is missing at the turned part. Its part stays too,
/// unless a view shows a hole in one wall only of a hollow one.
pub(super) fn with_cross_holes(
    file: &File,
    turn: &Turn,
    which: Which,
    out: Res<Plan>,
) -> Res<Plan> {
    let why = match out {
        Ok(plan) => return Ok(or_one_wall(file, turn, which, plan)),
        Err(why) => why,
    };
    let can = |s: &Stop| {
        let lack = s.lack.as_deref();
        !matches!(lack, None | Some(Lack::Not(_) | Lack::Round(..)))
    };
    if can(&why) || file.plate.is_some() || file.not_round {
        return Err(why);
    }
    let Ok(mut chosen) = Chosen::new(file, turn) else {
        return Err(why);
    };
    chosen.across = true;
    of_chosen(file, &chosen, which).map_err(|other| if can(&other) { other } else { why })
}

/// The same part, unless a view shows that a hole goes through one wall only. Most sheets have no circle on the middle of a view with
/// edges, and nothing is tried for them.
fn or_one_wall(file: &File, turn: &Turn, which: Which, plan: Plan) -> Plan {
    let views = &plan.sheet.views;
    let has_hole = views.iter().any(|v| {
        let y = middle(&v.view());
        let on_axis = |c: &Arc| c.whole() && near(c.centre[1], y, EVEN);
        !v.seen.lines.is_empty() && v.seen.arcs.iter().any(on_axis)
    });
    let may = has_hole && (2..=3).contains(&views.len());
    if file.plate.is_some() || file.not_round || !may {
        return plan;
    }
    let made = Chosen::new(file, turn).and_then(|mut chosen| {
        chosen.across = true;
        of_chosen(file, &chosen, which)
    });
    let is = |p: &Plan| p.assumed.iter().any(|t| t.contains(ONE_WALL));
    made.ok().filter(is).unwrap_or(plan)
}

fn middle(v: &View) -> f64 {
    (v.y0 + v.y1) / 2.0
}

pub fn level((a, b): &Line) -> bool {
    near(a[1], b[1], 0.05)
}

/// What another view is to the one from the side.
enum Other {
    End,
    Side,
}

fn other(v: &View, side: &View) -> Option<Other> {
    let high = side.size()[1];
    let round = v.arcs.iter().map(|c| c.radius).fold(0.0, f64::max);
    let is_end = v.lines.is_empty()
        && !v.arcs.is_empty()
        && v.arcs.iter().all(Arc::whole)
        && near(2.0 * round, high, IN_LINE)
        && near(middle(v), middle(side), IN_LINE);
    let is_side = near(v.x0, side.x0, IN_LINE)
        && near(v.x1, side.x1, IN_LINE)
        && near(v.size()[1], high, IN_LINE)
        && !v.arcs.iter().any(Arc::whole);
    match (is_end, is_side) {
        (true, _) => Some(Other::End),
        (_, true) => Some(Other::Side),
        _ => None,
    }
}

impl CrossHoles {
    /// Takes the holes out of the views; none when they show no turned part with holes that are known here.
    pub fn taken(views: &mut Vec<View>, sizes: &[Given]) -> Option<Self> {
        let (out, clean) = (0..views.len()).find_map(|at| CrossHoles::at(views, at, sizes))?;
        *views = clean;
        Some(out)
    }

    fn at(views: &[View], at: usize, sizes: &[Given]) -> Option<(Self, Vec<View>)> {
        let side = &views[at];
        let (y, high) = (middle(side), side.size()[1]);
        let holes: Vec<Arc> = side.arcs.iter().copied().filter(Arc::whole).collect();
        let on_axis = |c: &Arc| near(c.centre[1], y, EVEN) && c.radius < 0.49 * high;
        // The outside of a thread stands around its drill.
        let of_thread = |d: &Arc| {
            let is = |c: &Arc| dist(d.centre, c.centre) < TOUCH && d.radius > c.radius;
            d.whole() && holes.iter().any(is)
        };
        let apart = |(i, c): (usize, &Arc)| {
            let mut others = holes[..i].iter();
            others.all(|o| (o.centre[0] - c.centre[0]).abs() > o.radius + c.radius + TOUCH)
        };
        if holes.is_empty()
            || side.lines.is_empty()
            || !holes.iter().all(on_axis)
            || !side.dashed_arcs.iter().all(of_thread)
            || !holes.iter().enumerate().all(apart)
        {
            return None;
        }
        let mut clean = views.to_vec();
        clean[at].arcs.retain(|c| !c.whole());
        clean[at].dashed_arcs.clear();
        let widest = side.dashed_arcs.iter().chain(&holes);
        let widest = widest.map(|c| c.radius).fold(0.0, f64::max);
        let (mut walls, mut second, mut has_end, mut unseen) = (Vec::new(), None, false, false);
        for (i, v) in clean.iter_mut().enumerate().filter(|(i, _)| *i != at) {
            match other(v, side)? {
                Other::End => {
                    let is_wall = |l: &mut Line| {
                        level(l) && [l.0, l.1].iter().all(|p| (p[1] - y).abs() < widest + TOUCH)
                    };
                    walls.extend(v.dashed.extract_if(.., is_wall).map(|l| (i, l)));
                    let lines = || side.lines.iter().chain(&side.dashed);
                    let shown = |c: &Arc| {
                        let at = |l: &Line| {
                            let far = [l.0, l.1].map(|p| (p[1] - y).abs());
                            far.iter().any(|r| near(*r, c.radius, TOUCH))
                        };
                        lines().any(at)
                    };
                    unseen |= !v.arcs.iter().chain(&v.dashed_arcs).all(shown);
                    has_end = true;
                }
                Other::Side if second.is_none() => second = Some(i),
                Other::Side => return None,
            }
        }
        // Without the view of an end the sign of a diameter says that it is round.
        let is_outside = |s: &&Given| {
            let round = circle(&s.points).filter(|_| s.kind == Kind::Diameter);
            round.is_some_and(|(c, r)| {
                let edge = |sign: f64| {
                    let at = |l: &Line| level(l) && near(l.0[1], y + sign * r, TOUCH);
                    side.lines.iter().any(at)
                };
                near(c[1], y, 1.0)
                    && !holes.iter().any(|h| is_at(h, c, r))
                    && edge(1.0)
                    && edge(-1.0)
            })
        };
        if !has_end && !sizes.iter().any(|s| is_outside(&s)) {
            return None;
        }
        let mut drawn = views.to_vec();
        let mut place = at;
        let below = second.map(|i| {
            clean.remove(i);
            let v = drawn.remove(i);
            place -= usize::from(i < at);
            walls
                .iter_mut()
                .for_each(|(n, _)| *n -= usize::from(i < *n));
            walls.extend(v.dashed.iter().map(|l| (clean.len(), *l)));
            let below = v.y0 > side.y0;
            drawn.push(v);
            below
        });
        let out = CrossHoles {
            side: place,
            holes,
            walls,
            unseen,
            drawn,
            second: below,
        };
        Some((out, clean))
    }

    /// Gives the drawn views the sides that the others have now. `first`: in first-angle projection.
    pub fn roles(&mut self, views: &[View], first: bool) {
        for (d, v) in self.drawn.iter_mut().zip(views) {
            d.role = v.role;
        }
        if let (Some(below), Some(last)) = (self.second, self.drawn.last_mut()) {
            last.role = if below == first {
                Role::Above
            } else {
                Role::Below
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::unplaced::marks;
    use super::*;
    use std::f64::consts::TAU;

    fn round(x: f64, radius: f64) -> Arc {
        Arc {
            centre: [x, 50.0],
            radius,
            from: 0.0,
            sweep: TAU,
            id: 0,
            other: None,
        }
    }

    /// 100 long and 40 high, the axis at 50.
    fn side(arcs: &[Arc]) -> View {
        let corners = [[0.0, 30.0], [100.0, 30.0], [100.0, 70.0], [0.0, 70.0]];
        let lines = (0..4).map(|i| (corners[i], corners[(i + 1) % 4]));
        View::new(lines.collect(), arcs)
    }

    fn diameter(x: f64, r: f64) -> Given {
        Given {
            points: marks([x, 50.0], r),
            ..Given::new(0, Kind::Diameter)
        }
    }

    #[test]
    fn a_circle_on_the_axis_is_a_hole_only_when_the_body_is_round() {
        let views = vec![side(&[round(60.0, 6.0)])];
        assert!(CrossHoles::taken(&mut views.clone(), &[]).is_none());
        // The diameter of the hole itself says nothing about the body.
        assert!(CrossHoles::taken(&mut views.clone(), &[diameter(60.0, 6.0)]).is_none());
        let mut own = views.clone();
        let found = CrossHoles::taken(&mut own, &[diameter(0.0, 20.0)]).unwrap();
        assert_eq!((found.holes.len(), own[0].arcs.len()), (1, 0));
        let end = View::new(Vec::new(), &[round(200.0, 20.0)]);
        let found = CrossHoles::taken(&mut vec![views[0].clone(), end], &[]).unwrap();
        assert!(!found.unseen);
        // A bore that only the view of the end has.
        let end = View::new(Vec::new(), &[round(200.0, 20.0), round(200.0, 12.0)]);
        let found = CrossHoles::taken(&mut vec![views[0].clone(), end], &[]).unwrap();
        assert!(found.unseen);
    }

    #[test]
    fn beside_the_axis_or_in_each_other_they_are_left_alone() {
        let given = [diameter(0.0, 20.0)];
        let off = Arc {
            centre: [60.0, 54.0],
            ..round(60.0, 6.0)
        };
        for arcs in [vec![off], vec![round(60.0, 6.0), round(60.0, 9.0)]] {
            assert!(CrossHoles::taken(&mut vec![side(&arcs)], &given).is_none());
        }
    }

    #[test]
    fn a_dashed_circle_is_the_outside_of_a_thread_only_around_a_hole() {
        let given = [diameter(0.0, 20.0)];
        for (x, is) in [(60.0, true), (30.0, false)] {
            let mut v = side(&[round(60.0, 6.0)]);
            v.dashed_arcs.push(round(x, 7.0));
            assert_eq!(CrossHoles::taken(&mut vec![v], &given).is_some(), is);
        }
    }
}
