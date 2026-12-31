//! What the lines inside of a view are that the builder passes over (over.rs): the leader of a note, a middle line and the hatching of a
//! section are no edges. Any other one can be an edge of a pocket or a step, and then the part is not whole (#301).
//! Provenance: original code; the uses of thin lines are those of common drawing practice. Plane geometry.

use super::hatched::HATCH;
use super::page::{Arc, Line, P, TOUCH, View, dist, near};

/// Points: how far from its tip the line of an arrow can begin, since the head is a shape of its own.
const HEAD: f64 = 10.0;
/// Points: two places that are one, in the lines of an arrow.
const AT: f64 = 1.0;
/// How many lines a leader has: the one at its arrow, and what goes on from there to the text.
const PIECES: usize = 3;
/// So many holes on one round line are a pattern, and the line is no edge.
const HOLES: usize = 3;
/// So many pairs of lines are looked at, and as many once more to follow the leaders. A view with more is no simple part, and its lines
/// are asked about.
const MOST: usize = 2_000_000;

/// What is known about the sheet and one of its views.
pub struct Known<'a> {
    /// The tip of each arrow, and a place one point before it, out of the arrow.
    pub arrows: &'a [[P; 2]],
    pub view: &'a View,
    /// It is a turned part from its side: its axis runs along the page's x, and no edge does there.
    pub turned: bool,
    /// All whole lines and rounds in other widths than the edges, also those outside of the view.
    pub lines: &'a [Line],
    pub arcs: &'a [Arc],
}

/// The end of a line that is not this one.
fn other_end((a, b): Line, end: P) -> P {
    if dist(a, end) < dist(b, end) { b } else { a }
}

/// Whether this line runs into the back of an arrow, or through it to its tip. One that begins at the tip and goes on before it is
/// an edge to which the arrow points.
fn runs_into([tip, before]: [P; 2], (a, b): Line) -> bool {
    let way = [before[0] - tip[0], before[1] - tip[1]];
    let place = |p: P| {
        let [x, y] = [p[0] - tip[0], p[1] - tip[1]];
        (x * way[0] + y * way[1], (x * way[1] - y * way[0]).abs())
    };
    let [(s, off), (t, away)] = [place(a), place(b)];
    let first = s.max(t);
    // The head itself is known for about its length only: a long line may turn away from it a little.
    let long = dist(a, b).max(1.0);
    (-HEAD..AT).contains(&first) && s.min(t) < first - AT && off.max(away) < AT + 0.03 * long
}

/// The lines from the arrows to their texts. None when it takes too many steps.
fn leaders(of: &Known) -> Option<Vec<Line>> {
    let mut all = Vec::new();
    // How often all lines can be gone through. Each line that is found costs one time at least, so the list stays short too.
    let mut left = (MOST / of.lines.len().max(1)).checked_sub(of.arrows.len())?;
    for arrow in of.arrows {
        let runs = |l: &&Line| runs_into(*arrow, **l);
        for first in of.lines.iter().filter(runs) {
            let (mut line, mut end) = (*first, other_end(*first, arrow[0]));
            all.push(line);
            for _ in 1..PIECES {
                left = left.checked_sub(1)?;
                let on = |l: &&Line| **l != line && dist(l.0, end).min(dist(l.1, end)) < TOUCH;
                let mut next = of.lines.iter().filter(on);
                // Where several lines meet, nothing says which one is its own.
                let (Some(one), None) = (next.next(), next.next()) else {
                    break;
                };
                (line, end) = (*one, other_end(*one, end));
                all.push(line);
            }
        }
    }
    Some(all)
}

/// Whether this line goes over the middle of a round, which no edge does: it would end at the hole. Or along the axis of a turned part.
fn is_middle(of: &Known, (a, b): Line) -> bool {
    let v = of.view;
    let axis = (v.y0 + v.y1) / 2.0;
    let long = dist(a, b).max(1e-9);
    let over = |c: &&Arc| {
        let [u, w] = [(b[0] - a[0]) / long, (b[1] - a[1]) / long];
        let [x, y] = [c.centre[0] - a[0], c.centre[1] - a[1]];
        let along = x * u + y * w;
        c.whole() && (x * w - y * u).abs() < TOUCH && (TOUCH..long - TOUCH).contains(&along)
    };
    of.turned && near(a[1], axis, TOUCH) && near(b[1], axis, TOUCH)
        || v.arcs.iter().chain(of.arcs).any(|c| over(&c))
}

/// Whether this line is one of several that go aslant side by side, each as far from the next one.
fn is_hatching(of: &Known, line: Line) -> bool {
    let (a, b) = line;
    let long = dist(a, b).max(1e-9);
    let [u, w] = [(b[0] - a[0]) / long, (b[1] - a[1]) / long];
    if near(a[0], b[0], 0.3) || near(a[1], b[1], 0.3) {
        return false;
    }
    let off = |p: P| (p[0] - a[0]) * w - (p[1] - a[1]) * u;
    let beside = of.lines.iter().filter(|l| {
        let is_level = near(off(l.0), off(l.1), 0.02 * dist(l.0, l.1) + 0.1);
        is_level && dist(l.0, l.1) > 0.7 && of.view.holds(&l.0) && of.view.holds(&l.1)
    });
    let mut places: Vec<f64> = beside.map(|l| off(l.0)).collect();
    places.sort_by(f64::total_cmp);
    places.dedup_by(|a, b| near(*a, *b, 0.3));
    let mine = |p: &[f64]| p.iter().any(|p| p.abs() < 0.3);
    let even = |p: &[f64]| {
        let step = p[1] - p[0];
        p.windows(2)
            .all(|two| near(two[1] - two[0], step, 0.1 * step + 0.2))
    };
    places.windows(HATCH).any(|p| mine(p) && even(p))
}

/// Whether this round goes through the middles of several holes.
fn is_pattern(of: &Known, c: &Arc) -> bool {
    let on = |o: &&Arc| o.whole() && near(dist(o.centre, c.centre), c.radius, TOUCH);
    let holes = of.view.arcs.iter().chain(of.arcs);
    holes.filter(on).count() >= HOLES
}

/// Whether one of these can be an edge: nothing says that it is another kind of line.
pub fn can_be_edge(of: &Known, lines: &[Line], arcs: &[Arc]) -> bool {
    let all = lines.len() + arcs.len() + of.arrows.len();
    if all.saturating_mul(of.lines.len() + of.arcs.len()) > MOST {
        return true;
    }
    let Some(leaders) = leaders(of) else {
        return true;
    };
    let is_known = |l: &Line| leaders.contains(l) || is_middle(of, *l) || is_hatching(of, *l);
    !lines.iter().all(is_known) || !arcs.iter().all(|c| is_pattern(of, c))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn round(centre: P, radius: f64) -> Arc {
        Arc {
            centre,
            radius,
            from: 0.0,
            sweep: std::f64::consts::TAU,
            id: 0,
            other: None,
        }
    }

    /// A view of 200 x 100 with these holes, and whether one of these lines in it can be an edge.
    fn asks(lines: &[Line], arrows: &[[P; 2]], holes: &[Arc], turned: bool) -> bool {
        let p = [[0.0, 0.0], [200.0, 0.0], [200.0, 100.0], [0.0, 100.0]];
        let sides = (0..4).map(|i| (p[i], p[(i + 1) % 4])).collect();
        let view = View::new(sides, holes);
        let of = Known {
            arrows,
            view: &view,
            turned,
            lines,
            arcs: &[],
        };
        lines.iter().any(|l| can_be_edge(&of, &[*l], &[]))
    }

    const LEVEL: Line = ([20.0, 30.0], [120.0, 30.0]);

    #[test]
    fn a_leader_is_no_edge() {
        let line = ([60.0, 40.0], [100.0, 80.0]);
        let shoulder = ([100.0, 80.0], [130.0, 80.0]);
        let way = std::f64::consts::FRAC_1_SQRT_2;
        // The tip is a little before the line, as with a filled head.
        let tip = [57.0, 37.0];
        let arrow = [tip, [tip[0] - way, tip[1] - way]];
        assert!(asks(&[line], &[], &[], false), "without an arrow");
        assert!(!asks(&[line, shoulder], &[arrow], &[], false));
        // An edge to which an arrow points, across and end to end.
        let to_edge = [[60.0, 30.0], [60.0, 31.0]];
        assert!(asks(&[LEVEL], &[to_edge], &[], false));
        let to_end = [[20.0, 30.0], [21.0, 30.0]];
        assert!(asks(&[LEVEL], &[to_end], &[], false));
        // Where the leader meets two lines, both are asked about.
        let more = ([100.0, 80.0], [100.0, 20.0]);
        assert!(asks(&[line, shoulder, more], &[arrow], &[], false));
    }

    #[test]
    fn a_middle_line_is_no_edge() {
        let hole = round([70.0, 30.0], 10.0);
        assert!(!asks(&[LEVEL], &[], &[hole], false));
        assert!(asks(&[LEVEL], &[], &[round([70.0, 33.0], 10.0)], false));
        let to_hole = ([20.0, 30.0], [60.0, 30.0]);
        assert!(asks(&[to_hole], &[], &[hole], false), "an edge ends there");
        let axis = ([0.0, 50.0], [200.0, 50.0]);
        assert!(!asks(&[axis], &[], &[], true));
        assert!(asks(&[axis], &[], &[], false), "a ridge");
        assert!(asks(&[([100.0, 0.0], [100.0, 100.0])], &[], &[], true));
    }

    #[test]
    fn hatching_is_no_edge_and_a_few_slanted_lines_are() {
        let slanted = |at: &[f64]| -> Vec<Line> {
            let one = |x: &f64| ([*x, 80.0], [*x + 30.0, 40.0]);
            at.iter().map(one).collect()
        };
        assert!(!asks(
            &slanted(&[10.0, 20.0, 30.0, 40.0, 50.0]),
            &[],
            &[],
            false
        ));
        assert!(
            asks(&slanted(&[10.0, 20.0, 30.0]), &[], &[], false),
            "three"
        );
        let uneven = slanted(&[10.0, 20.0, 45.0, 60.0]);
        assert!(asks(&uneven, &[], &[], false));
        let level: Vec<Line> = (1..8)
            .map(|i| ([10.0, 10.0 * f64::from(i)], [90.0, 10.0 * f64::from(i)]))
            .collect();
        assert!(asks(&level, &[], &[], false), "steps");
    }

    #[test]
    fn a_round_through_the_holes_is_no_edge() {
        let at = |x: f64, y: f64| round([100.0 + x, 50.0 + y], 4.0);
        let holes = [at(30.0, 0.0), at(-30.0, 0.0), at(0.0, 30.0)];
        let asks = |holes: &[Arc]| {
            let view = View::new(vec![([0.0, 0.0], [200.0, 100.0])], holes);
            let of = Known {
                arrows: &[],
                view: &view,
                turned: false,
                lines: &[],
                arcs: &[],
            };
            can_be_edge(&of, &[], &[round([100.0, 50.0], 30.0)])
        };
        assert!(!asks(&holes));
        assert!(asks(&holes[..2]));
    }
    /// A sheet can be meant to do harm.
    #[test]
    fn a_crowd_of_lines_is_asked_about_soon() {
        let line = |i: u32| ([10.0, 10.0], [90.0, f64::from(i) / 1000.0]);
        let many: Vec<Line> = (0..60_000).map(line).collect();
        let view = View::new(vec![([0.0, 0.0], [200.0, 100.0])], &[]);
        let of = Known {
            arrows: &[],
            view: &view,
            turned: false,
            lines: &many,
            arcs: &[],
        };
        let begin = std::time::Instant::now();
        assert!(can_be_edge(&of, &many, &[]));
        assert!(begin.elapsed().as_secs() < 5);
    }

    /// Each line of a fan runs into each arrow, and would be followed from there.
    #[test]
    fn a_crowd_of_arrows_is_asked_about_soon() {
        let fan = |i: u32| ([60.0, 40.0], [100.0, 40.0 + f64::from(i) / 10_000.0]);
        let many: Vec<Line> = (0..8000).map(fan).collect();
        let arrows = [[[59.0, 40.0], [58.0, 40.0]]; 200];
        let view = View::new(vec![([0.0, 0.0], [200.0, 100.0])], &[]);
        let asks = |lines: &[Line]| {
            let of = Known {
                arrows: &arrows,
                view: &view,
                turned: false,
                lines,
                arcs: &[],
            };
            can_be_edge(&of, &lines[..1], &[])
        };
        assert!(asks(&many));
        assert!(!asks(&many[..1]), "one leader is known as before");
    }
}
