//! A closed outline of straight lines whose corners may be round: is a place inside of it, and where does a ray cross it.
//! A round corner is an arc that touches both of its lines. Inside is the outline with its corners cut straight, plus the
//! piece between that cut and the arc where the corner points outward, minus it where the corner points inward.
//! Provenance: original code; school geometry.

use crate::geo::{P2, far, on_arc, ray_circle, within};

#[derive(Clone, Debug, PartialEq)]
pub enum Edge {
    Line {
        a: P2,
        b: P2,
    },
    /// Around `c`, from the angle `from`, `sweep` far: against the clock when it is positive.
    Arc {
        c: P2,
        r: f64,
        from: f64,
        sweep: f64,
    },
}

impl Edge {
    /// The box around it: the least and the most of each number.
    pub fn reach(&self) -> (P2, P2) {
        match *self {
            Edge::Line { a, b } => (
                [a[0].min(b[0]), a[1].min(b[1])],
                [a[0].max(b[0]), a[1].max(b[1])],
            ),
            // Its two ends, and where it is farthest out along an axis.
            Edge::Arc { c, r, from, sweep } => {
                let at = |a: f64| [c[0] + r * a.cos(), c[1] + r * a.sin()];
                let quarters = (0..4).map(|n| f64::from(n) * crate::geo::FULL / 4.0);
                let out = quarters.filter(|a| on_arc(*a, from, sweep, 1e-9)).map(at);
                let all = out.chain([at(from), at(from + sweep)]);
                all.fold(
                    ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]),
                    |(low, high), p| {
                        (
                            [low[0].min(p[0]), low[1].min(p[1])],
                            [high[0].max(p[0]), high[1].max(p[1])],
                        )
                    },
                )
            }
        }
    }
}

/// The piece between the straight cut of a round corner and its arc.
#[derive(Clone, Debug, PartialEq)]
struct Bow {
    c: P2,
    r: f64,
    a: P2,
    b: P2,
    corner: P2,
    /// The corner points outward: the piece belongs to the inside.
    adds: bool,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Outline {
    pub edges: Vec<Edge>,
    /// Where two edges meet.
    pub joints: Vec<P2>,
    cut: Vec<P2>,
    bows: Vec<Bow>,
}

fn side(a: P2, b: P2, p: P2) -> f64 {
    (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])
}

impl Outline {
    /// `corners`: each with the radius of its round, 0 for a sharp one. Fewer than three give an outline with nothing inside.
    pub fn of(corners: &[(P2, f64)]) -> Self {
        let n = corners.len();
        let mut out = Self::default();
        if n < 3 {
            return out;
        }
        let area: f64 = (0..n)
            .map(|i| side([0.0, 0.0], corners[i].0, corners[(i + 1) % n].0))
            .sum();
        // Where the outline comes into each corner and where it leaves it; the same point for a sharp one.
        let mut ends = Vec::with_capacity(n);
        for i in 0..n {
            let (p, r) = corners[i];
            let (a, b) = (corners[(i + n - 1) % n].0, corners[(i + 1) % n].0);
            let (la, lb) = (far(a, p), far(b, p));
            let round = (r > 1e-12 && la > 1e-12 && lb > 1e-12).then(|| {
                let (u, v) = (
                    [(a[0] - p[0]) / la, (a[1] - p[1]) / la],
                    [(b[0] - p[0]) / lb, (b[1] - p[1]) / lb],
                );
                let angle = (u[0] * v[0] + u[1] * v[1]).clamp(-1.0, 1.0).acos();
                (u, v, angle)
            });
            match round {
                Some((u, v, angle)) if angle > 1e-6 && angle < std::f64::consts::PI - 1e-6 => {
                    let half = (angle / 2.0).tan();
                    let t = (r / half).min(la).min(lb);
                    let r = t * half;
                    let (t1, t2) = (
                        [p[0] + u[0] * t, p[1] + u[1] * t],
                        [p[0] + v[0] * t, p[1] + v[1] * t],
                    );
                    let (mx, my) = (u[0] + v[0], u[1] + v[1]);
                    let ml = mx.hypot(my);
                    let d = r / (angle / 2.0).sin();
                    let c = [p[0] + mx / ml * d, p[1] + my / ml * d];
                    let from = (t1[1] - c[1]).atan2(t1[0] - c[0]);
                    let mut sweep = (t2[1] - c[1]).atan2(t2[0] - c[0]) - from;
                    while sweep > std::f64::consts::PI {
                        sweep -= crate::geo::FULL;
                    }
                    while sweep <= -std::f64::consts::PI {
                        sweep += crate::geo::FULL;
                    }
                    out.edges.push(Edge::Arc { c, r, from, sweep });
                    out.bows.push(Bow {
                        c,
                        r,
                        a: t1,
                        b: t2,
                        corner: p,
                        adds: side(a, p, b) * area > 0.0,
                    });
                    out.cut.extend([t1, t2]);
                    ends.push((t1, t2));
                }
                _ => {
                    out.cut.push(p);
                    ends.push((p, p));
                }
            }
        }
        for i in 0..n {
            let (a, b) = (ends[i].1, ends[(i + 1) % n].0);
            if far(a, b) > 1e-12 {
                out.edges.push(Edge::Line { a, b });
            }
            out.joints.push(ends[i].0);
            if far(ends[i].0, ends[i].1) > 1e-12 {
                out.joints.push(ends[i].1);
            }
        }
        out
    }

    pub fn inside(&self, p: P2) -> bool {
        for bow in &self.bows {
            if within(p, bow.c, bow.r)
                && side(bow.a, bow.b, p) * side(bow.a, bow.b, bow.corner) > 0.0
            {
                return bow.adds;
            }
        }
        let n = self.cut.len();
        let mut odd = false;
        for i in 0..n {
            let (a, b) = (self.cut[i], self.cut[(i + 1) % n]);
            if (a[1] > p[1]) != (b[1] > p[1])
                && p[0] < a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0])
            {
                odd = !odd;
            }
        }
        odd
    }

    /// How far along the ray from `o` along `w` each crossing of the outline is.
    pub fn breaks(&self, o: P2, w: P2, out: &mut Vec<f64>) {
        for edge in &self.edges {
            match *edge {
                Edge::Line { a, b } => {
                    let e = [b[0] - a[0], b[1] - a[1]];
                    let turn = w[0] * e[1] - w[1] * e[0];
                    if turn.abs() < 1e-14 {
                        continue;
                    }
                    let (u, v) = (a[0] - o[0], a[1] - o[1]);
                    let s = (u * w[1] - v * w[0]) / turn;
                    if (-1e-12..=1.0 + 1e-12).contains(&s) {
                        out.push((u * e[1] - v * e[0]) / turn);
                    }
                }
                Edge::Arc { c, r, from, sweep } => {
                    for t in ray_circle(o, w, c, r) {
                        let at = [o[0] + t * w[0], o[1] + t * w[1]];
                        if on_arc((at[1] - c[1]).atan2(at[0] - c[0]), from, sweep, 1e-9) {
                            out.push(t);
                        }
                    }
                }
            }
        }
    }

    pub fn reach(&self) -> (P2, P2) {
        let mut low = [f64::INFINITY; 2];
        let mut high = [f64::NEG_INFINITY; 2];
        for p in &self.cut {
            for k in 0..2 {
                low[k] = low[k].min(p[k]);
                high[k] = high[k].max(p[k]);
            }
        }
        (low, high)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_square_with_one_round_corner_lacks_the_tip_of_that_corner() {
        let o = Outline::of(&[
            ([0.0, 0.0], 0.0),
            ([10.0, 0.0], 0.0),
            ([10.0, 10.0], 4.0),
            ([0.0, 10.0], 0.0),
        ]);
        assert!(o.inside([5.0, 5.0]));
        assert!(o.inside([0.1, 9.9]), "the sharp corner is there");
        assert!(!o.inside([9.9, 9.9]), "the tip of the round one is not");
        assert!(o.inside([8.5, 8.5]), "the piece under the arc is");
        assert_eq!(o.edges.len(), 5);
    }

    #[test]
    fn a_round_in_an_inner_corner_fills_it() {
        // An L, and its inner corner at (4, 4).
        let l = [
            ([0.0, 0.0], 0.0),
            ([10.0, 0.0], 0.0),
            ([10.0, 4.0], 0.0),
            ([4.0, 4.0], 2.0),
            ([4.0, 10.0], 0.0),
            ([0.0, 10.0], 0.0),
        ];
        let o = Outline::of(&l);
        assert!(o.inside([4.3, 4.3]), "the fill of the round");
        assert!(!o.inside([5.5, 5.5]));
        assert!(o.inside([2.0, 8.0]) && o.inside([8.0, 2.0]));
    }

    #[test]
    fn the_box_of_an_arc_ends_where_the_arc_does() {
        let quarter = Edge::Arc {
            c: [1.0, 1.0],
            r: 2.0,
            from: 0.0,
            sweep: crate::geo::FULL / 4.0,
        };
        let (low, high) = quarter.reach();
        assert!((low[0] - 1.0).abs() < 1e-9 && (low[1] - 1.0).abs() < 1e-9);
        assert!((high[0] - 3.0).abs() < 1e-9 && (high[1] - 3.0).abs() < 1e-9);
    }

    #[test]
    fn a_slot_is_a_box_whose_corners_are_half_as_round_as_it_is_wide() {
        let o = Outline::of(&[
            ([0.0, 0.0], 2.0),
            ([10.0, 0.0], 2.0),
            ([10.0, 4.0], 2.0),
            ([0.0, 4.0], 2.0),
        ]);
        assert!(!o.inside([0.2, 0.2]) && o.inside([0.1, 2.0]) && o.inside([5.0, 3.9]));
        let mut t = Vec::new();
        o.breaks([-5.0, 2.0], [1.0, 0.0], &mut t);
        t.sort_by(f64::total_cmp);
        assert!(
            (t[0] - 5.0).abs() < 1e-9 && (t[t.len() - 1] - 15.0).abs() < 1e-9,
            "{t:?}"
        );
    }
}
