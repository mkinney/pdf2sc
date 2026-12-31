//! The lines of a countersink in a view from the side (sinks.rs): two slanted lines from the walls of the hole out to the face, and the
//! line where the cone meets the hole. They are found, and taken out as if the hole went on to the face.
//! Provenance: original code; plane geometry.

use super::page::{Line, P, View, near};

/// Points: two places that are one.
pub const SLIP: f64 = 0.3;
/// Points, or as a share: how far a cone may be drawn from its size.
pub const OFF: f64 = 0.6;
const SHARE: f64 = 0.02;

pub fn off(long: f64) -> f64 {
    OFF.max(SHARE * long)
}

/// A cone in a view from the side. Its places are along the paper's 1 - k, when k is across the hole.
#[derive(Clone, Copy, Debug)]
pub struct Cone {
    /// How wide its mouth is drawn, from the middle.
    pub wide: f64,
    pub floor: f64,
    pub face: f64,
    /// It is at the end of the view with the larger number.
    pub high: bool,
}

impl Cone {
    /// The full angle as it is drawn, in degrees, at a hole with this radius.
    pub fn turn(&self, hole: f64) -> f64 {
        let half = (self.wide - hole) / (self.floor - self.face).abs();
        2.0 * half.atan().to_degrees()
    }
}

/// The paper's axis across which two views stand in line.
pub fn in_line(v: &View, w: &View) -> Option<usize> {
    let apart = |a: [f64; 2], b: [f64; 2]| a[1] < b[0] || b[1] < a[0];
    let same = |a: [f64; 2], b: [f64; 2]| near(a[0], b[0], 1.0) && near(a[1], b[1], 1.0);
    let spans = |v: &View| [[v.x0, v.x1], [v.y0, v.y1]];
    let (a, b) = (spans(v), spans(w));
    (0..2).find(|k| same(a[*k], b[*k]) && apart(a[1 - k], b[1 - k]))
}

/// The cones about the place `at` in a view from the side: slanted lines from the walls of the hole outwards, one on each side.
pub fn cones(w: &View, k: usize, at: f64, [r, wide]: [f64; 2]) -> Vec<Cone> {
    let one = |(a, b): &Line, sign: f64| {
        let far = [a, b].map(|p| (p[k] - at) * sign);
        let (p, q, inner, outer) = if far[0] < far[1] {
            (a, b, far[0], far[1])
        } else {
            (b, a, far[1], far[0])
        };
        let (floor, face) = (p[1 - k], q[1 - k]);
        let is = near(inner, r, OFF) && near(outer, wide, off(wide));
        (is && (floor - face).abs() > SLIP).then_some((outer, floor, face))
    };
    let lines = || w.lines.iter().chain(&w.dashed);
    let ends = if k == 0 { [w.y0, w.y1] } else { [w.x0, w.x1] };
    let mut out: Vec<Cone> = Vec::new();
    for (far, floor, face) in lines().filter_map(|l| one(l, 1.0)) {
        let pair = |o: &(f64, f64, f64)| near(o.1, floor, SLIP) && near(o.2, face, SLIP);
        let Some(other) = lines().filter_map(|l| one(l, -1.0)).find(pair) else {
            continue;
        };
        let cone = Cone {
            wide: (far + other.0) / 2.0,
            floor,
            face,
            high: face > floor,
        };
        let known = |c: &Cone| near(c.face, face, SLIP) && near(c.floor, floor, SLIP);
        // It opens outwards, at an end of the view.
        let at_end = near(face, ends[usize::from(cone.high)], SLIP);
        if at_end && !out.iter().any(known) {
            out.push(cone);
        }
    }
    out
}

/// The lines of a cone about the place `at`, at the higher or the lower end of a view that does not show it.
pub fn lines(
    w: &View,
    k: usize,
    (at, high): (f64, bool),
    [r, wide, deep]: [f64; 3],
) -> [Line; 3] {
    let ends = if k == 0 { [w.y0, w.y1] } else { [w.x0, w.x1] };
    let face = ends[usize::from(high)];
    let floor = if high { face - deep } else { face + deep };
    let place = |across: f64, along: f64| {
        let mut p = [along; 2];
        p[k] = at + across;
        p
    };
    [
        (place(-r, floor), place(-wide, face)),
        (place(r, floor), place(wide, face)),
        (place(-r, floor), place(r, floor)),
    ]
}

/// Takes the lines of a cone out, and draws the walls of the hole on to the face.
pub fn plain(w: &mut View, k: usize, at: f64, r: f64, cone: &Cone) {
    let far = |p: &P| (p[k] - at).abs();
    let level = |p: &P, n: f64| near(p[1 - k], n, SLIP);
    let is_wall = |p: &P| level(p, cone.floor) && near(far(p), r, OFF);
    let own = |(a, b): &Line| {
        let is_mouth = |p: &P| level(p, cone.face) && near(far(p), cone.wide, OFF);
        let same_side = (a[k] - at) * (b[k] - at) > 0.0;
        let floor = [a, b]
            .iter()
            .all(|p| level(p, cone.floor) && far(p) < r + OFF);
        floor || same_side && (is_wall(a) && is_mouth(b) || is_wall(b) && is_mouth(a))
    };
    for lines in [&mut w.lines, &mut w.dashed] {
        lines.retain(|l| !own(l));
        for (a, b) in lines.iter_mut().filter(|(a, b)| near(a[k], b[k], 0.05)) {
            for p in [a, b] {
                if is_wall(p) {
                    p[1 - k] = cone.face;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A plate from x = 0 to 30, seen from the side, with a hole of radius 5 about y = 50 and a cone 4 deep at its right end.
    fn side() -> View {
        let mut v = View::new(
            vec![
                ([0.0, 0.0], [30.0, 0.0]),
                ([30.0, 0.0], [30.0, 90.0]),
                ([30.0, 90.0], [0.0, 90.0]),
                ([0.0, 90.0], [0.0, 0.0]),
            ],
            &[],
        );
        v.dashed = vec![
            ([0.0, 45.0], [26.0, 45.0]),
            ([26.0, 55.0], [0.0, 55.0]),
            ([26.0, 45.0], [30.0, 41.0]),
            ([30.0, 59.0], [26.0, 55.0]),
            ([26.0, 45.0], [26.0, 55.0]),
        ];
        v
    }

    #[test]
    fn a_cone_is_found_and_taken_out() {
        let mut v = side();
        let all = cones(&v, 1, 50.0, [5.0, 9.0]);
        assert_eq!(all.len(), 1);
        assert!(all[0].high && (all[0].turn(5.0) - 90.0).abs() < 1e-9);
        plain(&mut v, 1, 50.0, 5.0, &all[0]);
        assert_eq!(
            v.dashed,
            [([0.0, 45.0], [30.0, 45.0]), ([30.0, 55.0], [0.0, 55.0])]
        );
        assert_eq!(v.lines, side().lines);
        // The same cone is drawn where a sheet leaves it out.
        v.dashed = lines(&v, 1, (50.0, true), [5.0, 9.0, 4.0]).into();
        assert_eq!(v.dashed[0], ([26.0, 45.0], [30.0, 41.0]));
        assert_eq!(cones(&v, 1, 50.0, [5.0, 9.0]).len(), 1);
    }

    #[test]
    fn one_slant_alone_or_away_from_the_end_is_none() {
        let mut v = side();
        v.dashed.remove(3);
        assert!(cones(&v, 1, 50.0, [5.0, 9.0]).is_empty());
        let mut v = side();
        v.x1 = 40.0;
        assert!(cones(&v, 1, 50.0, [5.0, 9.0]).is_empty());
        assert!(cones(&side(), 1, 50.0, [5.0, 12.0]).is_empty());
    }
}
