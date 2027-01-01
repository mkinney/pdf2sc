//! Is the end of a line free? A pen that draws dashes lifts anywhere, and an edge ends where something else is: the side of a slot, a
//! corner, a rim. So the ink of the picture around the end is asked, in all directions (#565).
//! Provenance: original code; the meaning of edges and dashed lines, as every book of drawing has it.

use super::fit::minus;
use super::lines::Sight;
use crate::shapes::{Point, distance};

/// How far around the end: heights of a capital, and at least so many pixels.
const AROUND: [f64; 2] = [0.4, 4.0];
/// What is darker than this part of the line itself is ink, and than this part of the paper.
const AS_DARK: f64 = 0.35;
const FAINT: f64 = 0.12;
/// Pixels beside the line that are still its own.
const SLACK: f64 = 1.0;
/// So many pixels of ink are more than a speck.
const SPECK: usize = 2;

/// One of them, so many quarters from the least to the most.
fn quarter(mut all: Vec<f64>, share: usize) -> f64 {
    all.sort_by(f64::total_cmp);
    all.get(all.len() * share / 4).copied().unwrap_or(0.0)
}

/// Is there nothing around the end `b` of this line but the line itself, and what lies on it beyond the end, as the dots and the next
/// dash? Where the line cannot be seen the answer is no.
pub fn is_free(sight: &Sight, [a, b]: [Point; 2]) -> bool {
    let long = distance(a, b);
    if long < 1.0 {
        return false;
    }
    let way = minus(b, a).map(|v| v / long);
    let normal = [-way[1], way[0]];
    let dark = |along: f64, off: f64| {
        let [x, y] = [0, 1].map(|k| b[k] + along * way[k] + off * normal[k]);
        (sight.paper - sight.pic.between(x, y)) / sight.paper
    };
    let around = (AROUND[0] * sight.cap).max(AROUND[1]);
    // The line itself, away from both of its ends.
    let places = || (1..=9).map(|i| -long * (0.1 + 0.08 * f64::from(i)));
    let own = |along: f64| {
        let all = (-4..=4).map(|k| dark(along, f64::from(k) / 2.0));
        all.fold(0.0, f64::max)
    };
    let own = quarter(places().map(own).collect(), 2);
    if own < 2.0 * FAINT {
        return false;
    }
    let least = (AS_DARK * own).max(FAINT);
    let half = |side: f64| {
        let wide = |along: f64| {
            let mut steps = (2..=(2.0 * around) as usize).map(|i| i as f64 / 2.0);
            let end = steps.find(|s| dark(along, side * s) < least);
            end.unwrap_or(around)
        };
        quarter(places().map(wide).collect(), 1) + SLACK
    };
    let sides = [half(-1.0), half(1.0)];
    // It has to end: what runs on from there, as a rim that touches it, leaves no paper across the line.
    let is_paper = |along: f64| {
        let across = -(sides[0] as i32)..=sides[1] as i32;
        across
            .into_iter()
            .all(|k| dark(along, f64::from(k)) <= least)
    };
    if !(0..=around as i32).any(|k| is_paper(f64::from(k))) {
        return false;
    }
    let far = around.ceil() as i32;
    let mut seen = 0;
    for j in (-far..=far).map(f64::from) {
        if j > -sides[0] && j < sides[1] {
            continue;
        }
        let row = (-far..=far).map(f64::from);
        let ink = row.filter(|i| i.hypot(j) <= around && dark(*i, j) > least);
        seen += ink.count();
    }
    seen < SPECK
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scan::fit::Circle;
    use crate::scan::looks::Shape::{self, Line, Round};
    use crate::scan::looks::{painted, sight};
    use std::f64::consts::TAU;

    /// The line that is asked for. Its end is at 150, 100, and the letters are 24 pixels high.
    const OWN: [Point; 2] = [[100.0, 100.0], [150.0, 100.0]];

    /// Is its end free when this is there too, each with how wide it is?
    fn with(more: Vec<(Shape, f64)>) -> bool {
        let mut all = vec![(Line(OWN[0], OWN[1]), 2.0)];
        all.extend(more);
        let pic = painted(&all);
        let ink = pic.ink(255, 3);
        is_free(&sight(&pic, &ink), OWN)
    }

    fn beside(a: Point, b: Point) -> bool {
        with(vec![(Line(a, b), 2.0)])
    }

    #[test]
    fn nothing_and_what_lies_on_the_line_leave_an_end_free() {
        assert!(with(vec![]));
        // The next dash, a dot and then a dash, and a line that is farther away than the disc is wide.
        assert!(beside([158.0, 100.0], [200.0, 100.0]));
        let dotted = [[156.0, 157.0], [163.0, 200.0]];
        assert!(with(
            dotted
                .map(|x| (Line([x[0], 100.0], [x[1], 100.0]), 2.0))
                .into()
        ));
        assert!(beside([100.0, 115.0], [200.0, 115.0]));
    }

    #[test]
    fn an_end_at_another_line_is_not_free_in_any_direction() {
        for degrees in (-160..=160).step_by(20) {
            let (sin, cos) = f64::from(degrees).to_radians().sin_cos();
            let to = [150.0 + 40.0 * cos, 100.0 + 40.0 * sin];
            assert!(!beside(OWN[1], to), "{degrees}");
        }
        // A side as short as a shallow groove is deep, and one that does not touch.
        assert!(!beside(OWN[1], [150.0, 105.0]));
        assert!(!beside([154.0, 103.0], [154.0, 130.0]));
    }

    #[test]
    fn an_end_at_a_rim_is_not_free_wherever_its_middle_is() {
        for centre in [
            [190.0, 100.0],
            [110.0, 100.0],
            [170.0, 130.0],
            [150.0, 60.0],
        ] {
            let radius = distance(centre, OWN[1]);
            let rim = Round(Circle { centre, radius }, 0.0, TAU);
            assert!(!with(vec![(rim, 2.0)]), "{centre:?}");
        }
    }

    #[test]
    fn where_the_line_is_not_seen_its_end_is_not_free() {
        let pic = painted(&[(Line([100.0, 200.0], [150.0, 200.0]), 2.0)]);
        let ink = pic.ink(255, 3);
        assert!(!is_free(&sight(&pic, &ink), OWN));
        assert!(!is_free(&sight(&pic, &ink), [OWN[0]; 2]));
    }
}
