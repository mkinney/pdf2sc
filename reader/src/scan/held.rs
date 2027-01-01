//! Is a gap in a row of lines one of the part, or one between two dashes? An edge ends where something else begins: at the side of a
//! slot, at a corner, at the rim of a circle. A pen that draws dashes lifts anywhere (#565).
//! Provenance: original code; the meaning of edges and dashed lines, as every book of drawing has it.

use super::fit::{Circle, cross, dot, minus};
use super::lines::{Bow, Sight, Stroke};
use crate::shapes::{Point, distance};

/// So near to the end of a line another one begins there: heights of a capital, and at least so many pixels.
const AT: [f64; 2] = [0.15, 2.0];
/// The sine of the least angle between two lines that are not one row.
const ASIDE: f64 = 0.17;

/// Heights of a capital beside the end of a line, from and to: ink all the way there is another line, also one that was not followed.
const INK: [f64; 2] = [0.06, 0.35];
/// It is at least this part as dark as the line itself: a face in a pale grey is no line.
const AS_DARK: f64 = 0.45;

/// What an end of a line lies at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hold {
    Nothing,
    /// A line begins there that ends in nothing: a dash of another line, such as the other one of two center lines.
    Loose,
    /// Another line runs through there, or the rim of a circle. A dash can end there by chance.
    Through,
    /// Another line or an arc begins there.
    Begins,
}

/// Was a pen lifted between these two ends? Not where a line begins at one of them: at the other one it can be lost. What only runs
/// through there has to do so at both ends, as the rim of a circle does.
pub fn is_open(ends: [Hold; 2]) -> bool {
    !ends.contains(&Hold::Begins) && ends != [Hold::Through; 2]
}

/// How near is near.
pub fn near(cap: f64) -> f64 {
    (AT[0] * cap).max(AT[1])
}

/// What of this line lies at the place `p` of a row that runs along `way`. A line along the row says nothing about it.
pub fn by_line([a, b]: [Point; 2], p: Point, way: Point, near: f64) -> Hold {
    let to = minus(b, a);
    let long = distance(a, b).max(1e-9);
    if cross(way, to).abs() < ASIDE * long {
        return Hold::Nothing;
    }
    if distance(a, p).min(distance(b, p)) < near {
        return Hold::Begins;
    }
    let (on, off) = (dot(minus(p, a), to) / long, cross(to, minus(p, a)) / long);
    if off.abs() < near && on > 0.0 && on < long {
        Hold::Through
    } else {
        Hold::Nothing
    }
}

fn by_bow(b: &Bow, p: Point, near: f64) -> Hold {
    if !b.is_whole() && [0.0, 1.0].iter().any(|s| distance(b.at(*s), p) < near) {
        return Hold::Begins;
    }
    if is_on_rim(b, p, near) {
        Hold::Through
    } else {
        Hold::Nothing
    }
}

fn is_on_rim(b: &Bow, p: Point, near: f64) -> bool {
    let Circle { centre, radius } = b.circle;
    let [x, y] = minus(p, centre);
    let turn = (y.atan2(x) - b.from).rem_euclid(std::f64::consts::TAU);
    (distance(p, centre) - radius).abs() < near && turn <= b.sweep
}

/// What the picture shows beside the end `p` of a line that comes from `-way`.
fn by_ink(sight: &Sight, p: Point, way: Point) -> Hold {
    let dark = |along: f64, off: f64| {
        let [x, y] = [
            p[0] + along * way[0] - off * way[1],
            p[1] + along * way[1] + off * way[0],
        ];
        (sight.paper - sight.pic.between(x, y)) / sight.paper
    };
    let least = AS_DARK * dark(-INK[1] * sight.cap, 0.0).max(0.25);
    let [from, to] = INK.map(|v| v * sight.cap);
    let steps = (to - from).ceil() as usize;
    let is_line = |side: f64| {
        (-4..=4).any(|k| {
            let all = (0..=steps).map(|i| from + (to - from) * i as f64 / steps.max(1) as f64);
            all.into_iter()
                .all(|off| dark(f64::from(k) / 2.0, side * off) > least)
        })
    };
    match [is_line(-1.0), is_line(1.0)] {
        [true, true] => Hold::Through,
        [false, false] => Hold::Nothing,
        _ => Hold::Begins,
    }
}

/// The most that any of them says.
pub fn most(all: impl Iterator<Item = Hold>) -> Hold {
    let mut out = Hold::Nothing;
    for hold in all {
        match hold {
            Hold::Begins => return hold,
            Hold::Through => out = hold,
            Hold::Nothing | Hold::Loose => {}
        }
    }
    out
}

/// What the ends of a line on the axis of a circle lie at: these other lines, and the rims about the same middle.
pub fn on_axis(p: Point, way: Point, others: &[[Point; 2]], rims: &[&Bow], near: f64) -> Hold {
    let lines = others.iter().map(|l| by_line(*l, p, way, near));
    most(lines.chain(rims.iter().map(|b| by_bow(b, p, near))))
}

/// What both ends of each stroke lie at.
pub struct Held(Vec<[(Point, Hold); 2]>);

impl Held {
    /// `sight`: the picture, for lines that were not followed.
    pub fn of(strokes: &[Stroke], bows: &[Bow], cap: f64, sight: Option<&Sight>) -> Self {
        let near = near(cap);
        let first = |s: &Stroke| {
            let way = s.way();
            [(s.a, way.map(|v| -v)), (s.b, way)].map(|(p, way)| {
                let lines = strokes.iter().map(|o| by_line([o.a, o.b], p, way, near));
                let hold = most(lines.chain(bows.iter().map(|b| by_bow(b, p, near))));
                let seen = sight.filter(|_| hold == Hold::Nothing);
                (p, seen.map_or(hold, |sight| by_ink(sight, p, way)))
            })
        };
        let all: Vec<[(Point, Hold); 2]> = strokes.iter().map(first).collect();
        // Do all lines that begin here end in nothing?
        let is_loose = |s: &Stroke, p: Point| {
            let way = s.way();
            let mut its = strokes.iter().zip(&all).filter_map(|(o, ends)| {
                let begins = by_line([o.a, o.b], p, way, near) == Hold::Begins;
                let far = usize::from(distance(o.a, p) < distance(o.b, p));
                begins.then_some(ends[far].1 == Hold::Nothing)
            });
            let by_arc = || bows.iter().any(|b| by_bow(b, p, near) == Hold::Begins);
            its.next().is_some_and(|first| first && its.all(|l| l)) && !by_arc()
        };
        let second = |(s, ends): (&Stroke, &[(Point, Hold); 2])| {
            ends.map(|(p, hold)| {
                let loose = hold == Hold::Begins && is_loose(s, p);
                (p, if loose { Hold::Loose } else { hold })
            })
        };
        Self(strokes.iter().zip(&all).map(second).collect())
    }

    /// Can the gap between these two strokes be one between dashes? Each with its end at the gap.
    pub fn is_open(&self, a: (usize, Point), b: (usize, Point)) -> bool {
        is_open([a, b].map(|(k, p)| {
            let [first, second] = self.0[k];
            let is_first = distance(first.0, p) <= distance(second.0, p);
            if is_first { first.1 } else { second.1 }
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEVEL: Point = [1.0, 0.0];

    #[test]
    fn a_line_that_begins_at_a_gap_and_ends_in_nothing_is_a_dash() {
        let line = |a: Point, b: Point| Stroke {
            a,
            b,
            weight: None,
            sums: crate::scan::fit::Sums::default(),
        };
        let row = [
            line([0.0, 50.0], [40.0, 50.0]),
            line([60.0, 50.0], [100.0, 50.0]),
        ];
        let gap = |more: &[Stroke]| {
            let all = [&row[..], more].concat();
            Held::of(&all, &[], 20.0, None).is_open((0, [40.0, 50.0]), (1, [60.0, 50.0]))
        };
        let down = |x: f64| line([x, 50.0], [x, 80.0]);
        assert!(gap(&[]));
        assert!(gap(&[down(40.0)]));
        // The floor of a slot, with one of its sides and with both.
        let floor = line([40.0, 80.0], [60.0, 80.0]);
        assert!(!gap(&[down(40.0), floor.clone()]));
        assert!(!gap(&[down(40.0), floor, down(60.0)]));
    }

    #[test]
    fn a_line_that_begins_at_a_gap_says_more_than_one_that_runs_through() {
        let hold = |l: [Point; 2]| by_line(l, [50.0, 50.0], LEVEL, 3.0);
        assert_eq!(hold([[51.0, 50.0], [51.0, 90.0]]), Hold::Begins);
        assert_eq!(hold([[51.0, 10.0], [51.0, 90.0]]), Hold::Through);
        assert_eq!(hold([[60.0, 50.0], [60.0, 90.0]]), Hold::Nothing);
        // The next dash of the same row.
        assert_eq!(hold([[51.0, 50.0], [90.0, 50.0]]), Hold::Nothing);
    }

    #[test]
    fn a_gap_is_open_when_no_line_begins_at_it_and_one_end_is_free() {
        use Hold::{Begins, Nothing, Through};
        assert!(!is_open([Begins, Through]));
        assert!(!is_open([Through, Through]));
        assert!(!is_open([Begins, Nothing]));
        assert!(is_open([Nothing, Through]));
        assert!(is_open([Nothing, Nothing]));
    }

    #[test]
    fn only_the_piece_of_a_circle_that_is_drawn_holds_a_line() {
        let bow = |sweep: f64| Bow {
            circle: Circle {
                centre: [0.0, 0.0],
                radius: 40.0,
            },
            from: 0.0,
            sweep,
            weight: None,
        };
        let at = |b: &Bow, p: Point| by_bow(b, p, 3.0);
        let whole = bow(std::f64::consts::TAU);
        assert_eq!(at(&whole, [-40.0, 0.0]), Hold::Through);
        assert_eq!(at(&whole, [-30.0, 0.0]), Hold::Nothing);
        let quarter = bow(std::f64::consts::FRAC_PI_2);
        assert_eq!(at(&quarter, [40.0, 0.0]), Hold::Begins);
        assert_eq!(at(&quarter, [-40.0, 0.0]), Hold::Nothing);
    }
}
