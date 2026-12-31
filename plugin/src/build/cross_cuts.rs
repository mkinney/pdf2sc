//! Cuts across the axis of a turned part (#378): round holes whose circle stands on the axis in the view from the side, and a slot along
//! the axis that is open at an end. They are taken out of the views, with their walls in the other views, so that the part is turned
//! without them; cross_build.rs cuts them. A second view from the side, which has the mouth of a hole as a curve, a straight line or a
//! gap, is put aside until the comparison.
//! Provenance: original code; plane geometry. The rule is docs/decisions/378-cross-holes.md.

use super::Given;
use super::axis_holes::is_at;
use super::page::{Arc, Line, TOUCH, View, circle, near};
use crate::file::Kind;

/// Points: a circle that is so near to the axis stands on it.
const EVEN: f64 = 0.2;

pub const NO_CUT: &str = "a turned part without a cut across it";

/// A slot from one end of the part, from side to side through it.
#[derive(Clone, Copy)]
pub struct Slot {
    /// Where the part ends, and the floor of the slot, along x on the paper.
    pub end: f64,
    pub floor: f64,
    /// Half of how wide it is.
    pub half: f64,
}

pub struct CrossCuts {
    /// The number of the view from the side.
    pub side: usize,
    pub holes: Vec<Arc>,
    pub slot: Option<Slot>,
    /// The other views' lines of the cuts, with the number of the view: `views.len()` is the one that was put aside.
    pub walls: Vec<(usize, Line)>,
    /// The second view from the side, without the lines of the cuts.
    aside: Option<View>,
    /// The views as they are drawn.
    pub drawn: Vec<View>,
}

fn middle(v: &View) -> f64 {
    (v.y0 + v.y1) / 2.0
}

fn upright((a, b): &Line) -> bool {
    near(a[0], b[0], 0.05)
}

pub fn level((a, b): &Line) -> bool {
    near(a[1], b[1], 0.05)
}

/// The slot that is open at this end of the view: two lines along the axis as far from it, a floor between them, and no line where the
/// part ends.
fn slot_at(v: &View, end: f64) -> Option<Slot> {
    let y = middle(v);
    let at_end = |l: &&Line| upright(l) && near(l.0[0], end, TOUCH);
    let far = |l: &Line| [(l.0[1] - y).abs(), (l.1[1] - y).abs()];
    let sides = v.lines.iter().filter(|l| {
        let ends = [l.0[0], l.1[0]];
        level(l) && ends.iter().any(|x| near(*x, end, TOUCH)) && far(l)[0] + TOUCH < v.y1 - y
    });
    let mut all = sides.filter_map(|l| {
        let half = far(l)[0];
        let floor = if near(l.0[0], end, TOUCH) {
            l.1[0]
        } else {
            l.0[0]
        };
        let is_other = |o: &&Line| {
            let ends = [o.0[0].min(o.1[0]), o.0[0].max(o.1[0])];
            level(o)
                && near(o.0[1] - y, y - l.0[1], TOUCH)
                && near(ends[0], floor.min(end), TOUCH)
                && near(ends[1], floor.max(end), TOUCH)
        };
        let is_floor = |o: &&Line| {
            upright(o)
                && near(o.0[0], floor, TOUCH)
                && far(o).iter().all(|r| near(*r, half, TOUCH))
                && (o.0[1] - y) * (o.1[1] - y) < 0.0
        };
        let there = v.lines.iter().any(|o| is_other(&o)) && v.lines.iter().any(|o| is_floor(&o));
        // The end of the part has a line above the slot and one below, and none within.
        let mut open = v.lines.iter().filter(at_end);
        let open = open
            .all(|o| (o.0[1] - y) * (o.1[1] - y) > 0.0 && far(o).iter().all(|r| *r > half - TOUCH));
        (half > TOUCH && there && open).then_some(Slot { end, floor, half })
    });
    let first = all.next()?;
    all.all(|s| near(s.half, first.half, TOUCH))
        .then_some(first)
}

/// The view from the side without the lines of a slot, and with a whole line where the part ends.
fn closed(v: &mut View, slot: &Slot) {
    let y = middle(v);
    let far = |p: [f64; 2]| (p[1] - y).abs();
    let own = |l: &Line| {
        let on_side = level(l) && near(far(l.0), slot.half, TOUCH);
        let is_floor = upright(l) && near(l.0[0], slot.floor, TOUCH);
        let is_end = upright(l) && near(l.0[0], slot.end, TOUCH);
        let within = [l.0[0], l.1[0]].iter().all(|x| {
            let (low, high) = (slot.floor.min(slot.end), slot.floor.max(slot.end));
            low - TOUCH < *x && *x < high + TOUCH
        });
        within && (on_side || is_end || is_floor && far(l.0).max(far(l.1)) < slot.half + TOUCH)
    };
    let ends: Vec<Line> = v
        .lines
        .iter()
        .copied()
        .filter(|l| upright(l) && near(l.0[0], slot.end, TOUCH))
        .collect();
    let widest = ends
        .iter()
        .flat_map(|l| [far(l.0), far(l.1)])
        .fold(0.0, f64::max);
    v.lines.retain(|l| !own(l));
    v.lines
        .push(([slot.end, y - widest], [slot.end, y + widest]));
}

impl CrossCuts {
    /// Takes the cuts out of the views; none when they show no turned part with cuts that are known here.
    pub fn taken(views: &mut Vec<View>, sizes: &[Given]) -> Option<Self> {
        let (out, clean) = (0..views.len()).find_map(|at| CrossCuts::at(views, at, sizes))?;
        *views = clean;
        Some(out)
    }

    fn at(views: &[View], at: usize, sizes: &[Given]) -> Option<(Self, Vec<View>)> {
        let side = &views[at];
        let (y, high) = (middle(side), side.y1 - side.y0);
        let holes: Vec<Arc> = side.arcs.iter().copied().filter(Arc::whole).collect();
        let on_axis = |c: &Arc| near(c.centre[1], y, EVEN) && c.radius < 0.49 * high;
        if side.lines.is_empty() || !side.dashed_arcs.is_empty() || !holes.iter().all(on_axis) {
            return None;
        }
        let apart = |(i, c): (usize, &Arc)| {
            let mut others = holes[..i].iter();
            others.all(|o| (o.centre[0] - c.centre[0]).abs() > o.radius + c.radius + TOUCH)
        };
        if !holes.iter().enumerate().all(apart) {
            return None;
        }
        // In a view with hidden or slanted lines the open end can be that of a bore in a section.
        let slot = if side.dashed.is_empty() {
            match [slot_at(side, side.x0), slot_at(side, side.x1)] {
                [Some(_), Some(_)] => return None,
                [one, other] => one.or(other),
            }
        } else {
            None
        };
        if holes.is_empty() && slot.is_none() {
            return None;
        }
        let mut clean = views.to_vec();
        clean[at].arcs.retain(|c| !c.whole());
        if let Some(slot) = &slot {
            closed(&mut clean[at], slot);
        }
        let widest = holes.iter().map(|c| c.radius).fold(0.0, f64::max);
        let (mut walls, mut second, mut has_end) = (Vec::new(), None, false);
        for (i, v) in clean.iter_mut().enumerate().filter(|(i, _)| *i != at) {
            let around = v.arcs.iter().map(|c| c.radius).fold(0.0, f64::max);
            let is_end = !v.arcs.is_empty()
                && v.arcs.iter().all(Arc::whole)
                && near(2.0 * around, high, 1.0)
                && near(middle(v), y, 1.0);
            if is_end {
                let far = |l: &Line| [(l.0[1] - y).abs(), (l.1[1] - y).abs()];
                let of_slot =
                    |l: &Line| slot.is_some_and(|s| level(l) && near(far(l)[0], s.half, TOUCH));
                let of_hole = |l: &Line| far(l).iter().all(|r| *r < widest + TOUCH);
                walls.extend(v.lines.extract_if(.., |l| of_slot(l)).map(|l| (i, l)));
                let is_wall = |l: &mut Line| of_slot(l) || of_hole(l);
                walls.extend(v.dashed.extract_if(.., is_wall).map(|l| (i, l)));
                has_end = true;
                continue;
            }
            let is_side = near(v.x0, side.x0, 1.0)
                && near(v.x1, side.x1, 1.0)
                && near(v.y1 - v.y0, high, 1.0)
                && !v.arcs.iter().any(Arc::whole);
            // With a slot nobody has looked at such a view yet.
            if !is_side || slot.is_some() || second.is_some() {
                return None;
            }
            second = Some(i);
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
        let aside = second.map(|i| {
            let v = clean.remove(i);
            let as_drawn = drawn.remove(i);
            drawn.push(as_drawn);
            place -= usize::from(i < at);
            let moved = |n: &mut usize| *n -= usize::from(i < *n);
            walls.iter_mut().for_each(|(n, _)| moved(n));
            walls.extend(v.dashed.iter().map(|l| (clean.len(), *l)));
            v
        });
        let out = CrossCuts {
            side: place,
            holes,
            slot,
            walls,
            aside,
            drawn,
        };
        Some((out, clean))
    }

    /// Gives the drawn views the sides that the others have now. `first`: in first-angle projection.
    pub fn roles(&mut self, views: &[View], first: bool) {
        let top = views[self.side].y0;
        for (d, v) in self.drawn.iter_mut().zip(views) {
            d.role = v.role;
        }
        if let (Some(v), Some(last)) = (&self.aside, self.drawn.last_mut()) {
            last.role = if (v.y1 < top) != first {
                super::page::Role::Above
            } else {
                super::page::Role::Below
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
        assert!(CrossCuts::taken(&mut views.clone(), &[]).is_none());
        // The diameter of the hole itself says nothing about the body.
        assert!(CrossCuts::taken(&mut views.clone(), &[diameter(60.0, 6.0)]).is_none());
        let mut own = views.clone();
        let found = CrossCuts::taken(&mut own, &[diameter(0.0, 20.0)]).unwrap();
        assert_eq!((found.holes.len(), own[0].arcs.len()), (1, 0));
        let mut two = vec![
            views[0].clone(),
            View::new(Vec::new(), &[round(200.0, 20.0)]),
        ];
        assert!(CrossCuts::taken(&mut two, &[]).is_some());
    }

    #[test]
    fn beside_the_axis_or_in_each_other_they_are_left_alone() {
        let given = [diameter(0.0, 20.0)];
        let off = Arc {
            centre: [60.0, 54.0],
            ..round(60.0, 6.0)
        };
        for arcs in [vec![off], vec![round(60.0, 6.0), round(60.0, 9.0)]] {
            assert!(CrossCuts::taken(&mut vec![side(&arcs)], &given).is_none());
        }
    }

    #[test]
    fn a_slot_is_open_at_the_end_of_the_part() {
        let mut v = side(&[]);
        v.lines.remove(1);
        let more = [
            ([100.0, 30.0], [100.0, 45.0]),
            ([100.0, 55.0], [100.0, 70.0]),
            ([70.0, 45.0], [100.0, 45.0]),
            ([70.0, 55.0], [100.0, 55.0]),
            ([70.0, 45.0], [70.0, 55.0]),
        ];
        v.lines.extend(more);
        let slot = slot_at(&v, 100.0).unwrap();
        assert_eq!((slot.floor, slot.half), (70.0, 5.0));
        assert!(slot_at(&v, 0.0).is_none());
        let mut whole = v.clone();
        closed(&mut whole, &slot);
        assert_eq!(whole.lines.len(), 4);
        // With a line at its mouth something stands behind it.
        v.lines.push(([100.0, 45.0], [100.0, 55.0]));
        assert!(slot_at(&v, 100.0).is_none());
    }
}
