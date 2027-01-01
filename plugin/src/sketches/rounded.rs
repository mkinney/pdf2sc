//! Arcs of a sketch whose places all stay (#359, #360). An arc whose end moved to the corner of a line is no longer on its circle, and
//! SolidCraft marks such a sketch as broken, be it by a rounded number.
//! Provenance: original code; school geometry.

use super::held::places;
use super::solve::{Curve, Shape};
use crate::build::page::dist;

/// The middle of each arc goes to the next place that is as far from both ends. When another curve uses it too, the arc gets a middle
/// of its own.
pub fn round_off(shape: &mut Shape) {
    let used: Vec<usize> = shape.curves.iter().flat_map(places).collect();
    for i in 0..shape.curves.len() {
        let Curve::Arc(m, a, b) = shape.curves[i] else {
            continue;
        };
        let [c, p, q] = [m, a, b].map(|p| shape.spots[p]);
        let long = dist(p, q);
        if long <= 0.0 {
            continue;
        }
        let way = [(q[0] - p[0]) / long, (q[1] - p[1]) / long];
        let off = (0..2).map(|k| (c[k] - (p[k] + q[k]) / 2.0) * way[k]);
        let off: f64 = off.sum();
        let at = [c[0] - off * way[0], c[1] - off * way[1]];
        if used.iter().filter(|p| **p == m).count() == 1 {
            shape.spots[m] = at;
        } else if off.abs() > SOUND {
            shape.spots.push(at);
            shape.curves[i] = Curve::Arc(shape.spots.len() - 1, a, b);
        }
    }
}

/// mm: a middle that is off by less is exact.
const SOUND: f64 = 1e-9;

#[cfg(test)]
mod tests {
    use super::*;

    fn radii(shape: &Shape) -> [f64; 2] {
        let Curve::Arc(c, a, b) = shape.curves[0] else {
            unreachable!("the first curve is an arc")
        };
        [a, b].map(|e| dist(shape.spots[c], shape.spots[e]))
    }

    #[test]
    fn a_fixed_arc_has_its_middle_as_far_from_both_ends() {
        let off = [0.02, 0.01];
        let mut shape = Shape {
            spots: vec![off, [10.0, 0.0], [0.0, 10.0]],
            curves: vec![Curve::Arc(0, 1, 2)],
            radii: vec![0.0],
        };
        let mut shared = shape.clone();
        round_off(&mut shape);
        let [p, q] = radii(&shape);
        assert!((p - q).abs() < 1e-9);
        assert!(dist(shape.spots[0], off) < 0.02);
        // The middle of a hole too: the hole stays, and the arc round it gets a middle of its own (#360).
        shared.curves.push(Curve::Circle(0));
        shared.radii.push(3.0);
        round_off(&mut shared);
        let [p, q] = radii(&shared);
        assert!((p - q).abs() < 1e-9);
        assert_eq!(shared.spots[0], off);
        assert_eq!(shared.curves[1], Curve::Circle(0));
    }
}
