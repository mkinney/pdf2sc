//! Lines that go on into each other, end to end: which of them are one straight side in pieces, and which are a curve (#78). Pieces on
//! one straight line are one side, also where another line ends on it. A row is a curve only when it really turns: always the same way,
//! and further than its places can be off.
//! Provenance: original code; plane geometry.

use super::in_pieces::NearLines;
use super::page::{Line, P, dist};

/// Degrees: two lines that go on so straight are of one row. Short pieces whose ends are off can seem to turn more, up to `MOST_TURN`.
const SMOOTH: f64 = 10.0;
const MOST_TURN: f64 = 25.0;
/// So many straight stretches that turn one way make a curve. Fewer can be a flat roof.
const PIECES: usize = 4;
/// Times: a stretch so much longer than both beside it is a side between two rounds, and no piece of them.
const LONGER: f64 = 4.0;
/// So many pieces of one side are followed.
const FOLLOWED: usize = 256;

/// How exact the places of a file are.
#[derive(Clone, Copy, Debug)]
pub(super) struct Exact {
    /// Ends that are no further apart are one.
    pub near: f64,
    /// So far beside a straight line its joints can be by chance.
    pub off: f64,
    /// The step to which all places are rounded, or 0. A slanted side in pieces is a stair of such steps then.
    pub step: f64,
}

/// One straight stretch of a row.
#[derive(Clone, Debug)]
pub(super) struct Stretch {
    pub line: Line,
    /// The numbers of its pieces.
    pub own: Vec<usize>,
    /// Whether it is a piece of a curve.
    pub is_curve: bool,
}

/// Lines from end to end that nowhere make a corner. A line alone is a row too.
#[derive(Clone, Debug)]
pub(super) struct Row {
    pub joints: Vec<P>,
    pub stretches: Vec<Stretch>,
}

impl Row {
    pub fn own(&self) -> Vec<usize> {
        self.stretches.iter().flat_map(|s| s.own.clone()).collect()
    }
}

fn way((a, b): Line) -> P {
    [b[0] - a[0], b[1] - a[1]]
}

fn cross(a: P, b: P) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

/// Degrees from one way to the other.
fn turn(a: P, b: P) -> f64 {
    let along = a[0] * b[0] + a[1] * b[1];
    cross(a, b).atan2(along).to_degrees()
}

/// The line that goes on from `end` the straightest, and its other end.
fn next(
    (from, end): Line,
    lines: &[Line],
    taken: &[bool],
    (near, exact): (&NearLines, &Exact),
) -> Option<(usize, P)> {
    let slip = |long: f64| (2.0 * exact.off.max(exact.step) / long).atan().to_degrees();
    let own = slip(dist(from, end));
    let there = near.at(end).filter(|i| !taken[*i]).filter_map(|i| {
        let (a, b) = lines[i];
        let to = match dist(a, end) < dist(b, end) {
            true if dist(a, end) <= exact.near => b,
            false if dist(b, end) <= exact.near => a,
            _ => return None,
        };
        let by = turn(way((from, end)), way((end, to))).abs();
        let most = (SMOOTH + own + slip(dist(end, to))).min(MOST_TURN);
        (by < most).then_some((by, i, to))
    });
    there
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, i, to)| (i, to))
}

/// Whether these joints are one straight line in a file that is so exact.
fn is_straight(joints: &[P], exact: &Exact) -> bool {
    let (Some(a), Some(b)) = (joints.first(), joints.last()) else {
        return false;
    };
    let chord = way((*a, *b));
    let long = dist(*a, *b).max(1e-9);
    let off = |p: &P| cross(chord, way((*a, *p))).abs() / long;
    let far = joints.iter().map(off).fold(0.0, f64::max);
    // A stair of rounded places never goes back: what does is a dent or a bump.
    let is_stair = || {
        (0..2).all(|k| {
            let up = chord[k].signum();
            joints
                .windows(2)
                .all(|p| (p[1][k] - p[0][k]) * up > -0.1 * exact.step)
        })
    };
    far <= exact.off || far <= exact.step && is_stair()
}

/// The straight stretches of the pieces between these joints, each grown from its longest piece.
fn stretches(joints: &[P], own: &[usize], exact: &Exact) -> Vec<Stretch> {
    let long: Vec<f64> = joints.windows(2).map(|p| dist(p[0], p[1])).collect();
    let mut order: Vec<usize> = (0..own.len()).collect();
    order.sort_by(|a, b| long[*b].total_cmp(&long[*a]));
    let mut taken = vec![false; own.len()];
    let mut out: Vec<(usize, Stretch)> = Vec::new();
    for first in order {
        if taken[first] {
            continue;
        }
        // From the joint `low` to the joint `high`.
        let (mut low, mut high) = (first, first + 1);
        loop {
            let old = (low, high);
            let is_free = |i: usize| taken.get(i) == Some(&false);
            if is_free(high) && is_straight(&joints[low..=high + 1], exact) {
                high += 1;
            }
            if low > 0 && is_free(low - 1) && is_straight(&joints[low - 1..=high], exact) {
                low -= 1;
            }
            if old == (low, high) || high - low >= FOLLOWED {
                break;
            }
        }
        taken[low..high].fill(true);
        let stretch = Stretch {
            line: (joints[low], joints[high]),
            own: own[low..high].to_vec(),
            is_curve: false,
        };
        out.push((low, stretch));
    }
    out.sort_by_key(|(low, _)| *low);
    out.into_iter().map(|(_, s)| s).collect()
}

/// Says of each stretch whether it is a piece of a curve.
fn find_curves(all: &mut [Stretch]) {
    let long: Vec<f64> = all.iter().map(|s| dist(s.line.0, s.line.1)).collect();
    let turns = all.windows(2);
    let turns: Vec<bool> = turns
        .map(|s| cross(way(s[0].line), way(s[1].line)) > 0.0)
        .collect();
    let mut first = 0;
    for same in turns.chunk_by(|a, b| a == b) {
        // So many turns are between one stretch more.
        let last = first + same.len();
        for i in first..=last {
            let before = (i > first).then(|| long[i - 1]);
            let after = (i < last).then(|| long[i + 1]);
            let beside = before.into_iter().chain(after).fold(0.0, f64::max);
            all[i].is_curve |= last - first + 1 >= PIECES && long[i] <= LONGER * beside;
        }
        first = last;
    }
}

/// All lines in rows. What is no longer than two places that are one is in none.
pub(super) fn rows(lines: &[Line], exact: Exact) -> Vec<Row> {
    let near = NearLines::new(lines, exact.near, 0.0);
    let mut taken: Vec<bool> = lines
        .iter()
        .map(|l| dist(l.0, l.1) <= exact.near.min(exact.off))
        .collect();
    let mut out = Vec::new();
    for first in 0..lines.len() {
        if taken[first] {
            continue;
        }
        taken[first] = true;
        let mut joints = vec![lines[first].0, lines[first].1];
        let mut own = vec![first];
        // From this piece on to the one side, then to the other.
        for _ in 0..2 {
            while let [.., from, end] = joints[..]
                && let Some((i, to)) = next((from, end), lines, &taken, (&near, &exact))
            {
                taken[i] = true;
                own.push(i);
                joints.push(to);
            }
            joints.reverse();
            own.reverse();
        }
        let mut stretches = stretches(&joints, &own, &exact);
        find_curves(&mut stretches);
        out.push(Row { joints, stretches });
    }
    out
}

/// The step to which the places of these lines are rounded, when it is not above `most`: then each line goes a whole number of such
/// steps along the paper's x and its y. Or 0.
pub(super) fn step(lines: &[Line], most: f64) -> f64 {
    let all = || lines.iter().map(|l| way(*l)).flat_map(|w| w.map(f64::abs));
    let least = all()
        .filter(|by| *by > 0.01 * most)
        .fold(f64::INFINITY, f64::min);
    let is_whole = |by: f64| (by / least - (by / least).round()).abs() * least < 0.02 * least;
    if least <= most && all().all(is_whole) {
        least
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: Exact = Exact {
        near: 0.004,
        off: 0.0125,
        step: 0.0,
    };

    fn through(places: &[P]) -> Vec<Line> {
        places.windows(2).map(|p| (p[0], p[1])).collect()
    }

    /// A side of 30 points upwards that leans by so much, with joints at these shares of it.
    fn side(lean: f64, at: &[f64]) -> Vec<P> {
        let ends = [&[0.0][..], at, &[1.0][..]].concat();
        ends.iter().map(|t| [lean * t, 30.0 * t]).collect()
    }

    fn only(lines: &[Line], exact: Exact) -> Row {
        let all = rows(lines, exact);
        assert_eq!(all.len(), 1, "{all:?}");
        all[0].clone()
    }

    #[test]
    fn pieces_on_one_straight_line_are_one_side() {
        let even = |n: usize| (1..n).map(|i| i as f64 / n as f64).collect::<Vec<f64>>();
        let uneven = |n: usize| even(n).iter().map(|t| t.powf(1.7)).collect::<Vec<f64>>();
        for n in [2, 3, 5, 20] {
            for at in [even(n), uneven(n)] {
                let row = only(&through(&side(0.1, &at)), FILE);
                assert!(row.stretches.len() == 1, "{n}: {row:?}");
                let its = &row.stretches[0];
                assert!(!its.is_curve && its.own.len() == n, "{n}: {row:?}");
            }
        }
    }

    #[test]
    fn a_side_goes_on_where_other_lines_end_on_it() {
        let mut lines = through(&side(0.1, &[0.3, 0.6]));
        lines.push(([0.03, 9.0], [-20.0, 9.0]));
        lines.push(([0.06, 18.0], [-20.0, 18.0]));
        let all = rows(&lines, FILE);
        assert_eq!(all.len(), 3, "{all:?}");
        assert!(all.iter().any(|r| r.stretches[0].own.len() == 3), "{all:?}");
    }

    #[test]
    fn a_row_that_turns_one_way_is_a_curve_and_a_long_side_beside_a_round_is_none() {
        let round = |i: u32| {
            let t = f64::from(i) * 0.1;
            [30.0 - 5.0 * t.cos(), 30.0 + 5.0 * t.sin()]
        };
        let curve: Vec<P> = (0..15).map(round).collect();
        let row = only(&through(&curve), FILE);
        assert!(row.stretches.iter().all(|s| s.is_curve), "{row:?}");
        let with_side = [vec![[24.9, 0.0]], curve].concat();
        let row = only(&through(&with_side), FILE);
        let sides = row.stretches.iter().filter(|s| !s.is_curve);
        assert_eq!(sides.count(), 1, "{row:?}");
    }

    #[test]
    fn a_flat_roof_and_a_zigzag_are_sides() {
        let roof = [
            [0.0, 0.0],
            [0.1, 10.0],
            [0.2, 20.0],
            [0.1, 30.0],
            [0.0, 40.0],
        ];
        let row = only(&through(&roof), FILE);
        assert!(row.stretches.len() == 2, "{row:?}");
        assert!(row.stretches.iter().all(|s| !s.is_curve), "{row:?}");
        let zigzag: Vec<P> = (0..8)
            .map(|i| [f64::from(i % 2) * 0.1, f64::from(i) * 5.0])
            .collect();
        let row = only(&through(&zigzag), FILE);
        assert!(row.stretches.iter().all(|s| !s.is_curve), "{row:?}");
    }

    #[test]
    fn a_stair_of_rounded_places_is_one_side_and_a_bump_is_none() {
        let stair = [
            [0.0, 0.0],
            [0.0, 6.0],
            [0.1, 12.0],
            [0.1, 18.0],
            [0.2, 24.0],
            [0.2, 30.0],
        ];
        let bump = [
            [0.0, 0.0],
            [0.0, 6.0],
            [0.1, 12.0],
            [0.0, 18.0],
            [0.0, 24.0],
        ];
        let exact = |all: &[P]| Exact {
            step: step(&through(all), 0.11),
            ..FILE
        };
        assert!((exact(&stair).step - 0.1).abs() < 1e-9);
        assert_eq!(only(&through(&stair), exact(&stair)).stretches.len(), 1);
        assert!(only(&through(&bump), exact(&bump)).stretches.len() > 1);
    }
}
