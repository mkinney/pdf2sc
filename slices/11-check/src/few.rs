//! The bodies that can matter for the points of one curve: a part with a hundred holes is then asked about the few that are
//! near, and not about all at each point. A body whose box is not reached holds none of the points, and says nothing.
//! Provenance: original code; that a box around a body saves most of the questions is common knowledge of ray casting.

use crate::geo::V3;
use crate::outline::Edge;
use crate::part::Does;
use crate::solid::{Lump, Made, Solid, blocked, inside};

type Box3 = (V3, V3);

/// The box around all that a body holds. `Made::reach` measures an outline with its round corners cut straight; here the
/// arcs count too.
fn whole(made: &Made) -> Box3 {
    let (mut low, mut high) = made.reach();
    if let Made::Pushed { axis, outline, .. } = made {
        let (i, j) = crate::geo::across(*axis);
        let arcs = outline
            .edges
            .iter()
            .filter(|e| matches!(e, Edge::Arc { .. }));
        for (a, b) in arcs.map(Edge::reach) {
            (low[i], low[j]) = (low[i].min(a[0]), low[j].min(a[1]));
            (high[i], high[j]) = (high[i].max(b[0]), high[j].max(b[1]));
        }
    }
    (low, high)
}

/// All bodies of a part, each with its box.
pub struct Boxes<'a> {
    all: Vec<(&'a Lump, Box3)>,
}

/// The bodies near a curve, and those between it and the eye.
pub struct Few<'a> {
    near: Vec<&'a Lump>,
    before: Vec<&'a Lump>,
}

impl<'a> Boxes<'a> {
    pub fn of(solid: &'a Solid) -> Self {
        let all = solid.lumps.iter().map(|l| (l, whole(&l.made))).collect();
        Self { all }
    }

    /// For the points not farther than `room` from the box with the corners `a` and `b`, and an eye far off along `to_eye`.
    pub fn few(&self, a: V3, b: V3, room: f64, to_eye: V3) -> Few<'a> {
        let low: V3 = std::array::from_fn(|k| a[k].min(b[k]) - room);
        let high: V3 = std::array::from_fn(|k| a[k].max(b[k]) + room);
        let (mut far_low, mut far_high) = (low, high);
        for k in 0..3 {
            if to_eye[k] > 0.5 {
                far_high[k] = f64::INFINITY;
            } else if to_eye[k] < -0.5 {
                far_low[k] = f64::NEG_INFINITY;
            }
        }
        // What is outside of a body that is kept is gone: such a body matters everywhere.
        let those = |low: V3, high: V3| {
            self.all
                .iter()
                .filter(|(lump, (from, to))| {
                    lump.does == Does::Keep || (0..3).all(|k| from[k] <= high[k] && to[k] >= low[k])
                })
                .map(|(lump, _)| *lump)
                .collect()
        };
        Few {
            near: those(low, high),
            before: those(far_low, far_high),
        }
    }
}

impl Few<'_> {
    pub fn inside(&self, p: V3) -> bool {
        inside(self.near.iter().copied(), p)
    }

    pub fn blocked(&self, o: V3, w: V3, least: f64, breaks: &mut Vec<f64>) -> bool {
        blocked(self.before.iter().copied(), o, w, least, breaks)
    }
}

#[cfg(test)]
mod tests {
    use super::Boxes;
    use crate::outline::Outline;
    use crate::part::{Does, Part, block, rod};
    use crate::solid::{Lump, Made, Solid};

    /// Each point that is asked gets the answer that all bodies together give.
    #[test]
    fn the_few_say_what_all_say() {
        let hole = |x: f64, y: f64| rod(2, [x, y], [2.0, 2.0], 0.0, 10.0, true);
        let mut kept = block(38.0, 30.0, 9.0);
        kept.does = Does::Keep;
        let mut bodies = vec![block(40.0, 30.0, 10.0), kept];
        for n in 0..12 {
            bodies.push(hole(
                5.0 + 10.0 * f64::from(n % 4),
                5.0 + 10.0 * f64::from(n / 4),
            ));
        }
        bodies.push(rod(0, [15.0, 5.0], [1.5, 0.5], 0.0, 40.0, true));
        let solid = Part { bodies }.made(&[]);
        let boxes = Boxes::of(&solid);
        let (mut one, mut other) = (Vec::new(), Vec::new());
        let (mut filled, mut hidden, mut fewer, mut asked) = (0, 0, 0, 0);
        for n in 0..4000 {
            let at = |by: f64, long: f64| (f64::from(n) * by).fract() * (long + 4.0) - 2.0;
            let p = [
                at(0.6180339, 40.0),
                at(0.7548776, 30.0),
                at(0.5698402, 10.0),
            ];
            for eye in [[0.0, -1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]] {
                let few = boxes.few(p, p, 0.01, eye);
                assert_eq!(few.inside(p), solid.inside(p), "{p:?}");
                let all = solid.blocked(p, eye, 1e-6, &mut one);
                assert_eq!(few.blocked(p, eye, 1e-6, &mut other), all, "{p:?} {eye:?}");
                asked += 1;
                filled += usize::from(few.inside(p));
                hidden += usize::from(all);
                fewer += usize::from(few.before.len() < solid.lumps.len());
            }
        }
        for some in [filled, hidden] {
            assert!(some > asked / 10 && some < asked * 9 / 10, "{some}");
        }
        assert_eq!(fewer, asked);
    }

    /// The round tip of a triangle stands out beyond the straight cut of its corner.
    #[test]
    fn a_round_corner_is_in_the_box() {
        let made = Made::Pushed {
            axis: 2,
            outline: Outline::of(&[([0.0, 0.0], 0.0), ([10.0, 0.0], 0.0), ([5.0, 20.0], 2.0)]),
            from: 0.0,
            to: 5.0,
        };
        let p = [5.0, made.reach().1[1] + 0.1, 2.0];
        let does = Does::Add;
        let solid = Solid::of(vec![Lump { made, does }]);
        assert!(solid.inside(p));
        assert!(Boxes::of(&solid).few(p, p, 0.0, [0.0, 0.0, 1.0]).inside(p));
    }
}
