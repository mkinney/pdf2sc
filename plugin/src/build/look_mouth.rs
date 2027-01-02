//! The walls of a hole that a sheet draws on through its wider mouth (#301). Who draws at home thinks of the drill first: its two
//! hidden lines run from face to face, and the counterbore or the countersink is drawn over them. By the book the walls end at
//! the floor of the mouth, and so they do on the built part. Such a line is on the axis side of the walls of the mouth and
//! inside of it, where nothing else can be: it is how the hole is drawn, and says nothing against the part.
//! Provenance: original code; plane geometry.

use super::look::NEAR;
use super::page::{Line, P, dist};
use super::sheet::Lines;

fn dot(a: P, b: P) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

fn from(a: P, b: P) -> P {
    [b[0] - a[0], b[1] - a[1]]
}

/// Both ways along a line.
fn ways(line: &Line) -> [(P, P); 2] {
    [(line.0, line.1), (line.1, line.0)]
}

/// How far the mouth goes on from the place `at`, where a wall of the hole ends, against the way `along` of that wall.
/// A counterbore has a floor through that place, across the wall, and its own walls begin at the ends of the floor and run as the
/// wall of the hole does. A cone begins at that place and opens away from the other wall of the hole, whose cone opens the other
/// way: so a side of the cone, or the rim between the walls, is never taken for a wall.
fn mouth(at: P, along: P, wall: &Line, hidden: &[Line]) -> f64 {
    let across = |p: P| (dot(from(at, p), along)).abs() < NEAR;
    let on = |f: &Line, p: P| dist(f.0, p) + dist(p, f.1) < dist(f.0, f.1) + NEAR;
    // The floor of a counterbore or the rim of a cone. Most walls end at a face, and there is neither.
    let floor = |f: &&Line| across(f.0) && across(f.1) && on(f, at);
    super::work::mouth_lines(hidden.len());
    let floors: Vec<&Line> = hidden.iter().filter(floor).collect();
    if floors.is_empty() {
        return 0.0;
    }
    // The wall of the hole ends inside of the floor, and the wall of the mouth at its end: the mouth is the wider one.
    let inside = |f: &Line| dist(f.0, at) > NEAR && dist(f.1, at) > NEAR;
    let on_floor = |p: P| floors.iter().any(|f| inside(f) && on(f, p));
    // How far back a line runs that begins here, and whether it runs as the wall does, only the other way.
    let back = |begin: P, end: P| {
        let far = -dot(from(begin, end), along);
        (far, (far / dist(begin, end).max(1e-9) - 1.0).abs() < 1e-3)
    };
    // The side of a cone that begins at `p` and opens away from `q`.
    let opens = |p: P, q: P, (begin, end): (P, P)| {
        let (far, as_the_wall) = back(begin, end);
        dist(begin, p) < NEAR
            && far > NEAR
            && !as_the_wall
            && dot(from(begin, end), from(p, q)) < 0.0
    };
    let all = || {
        super::work::mouth_lines(hidden.len());
        hidden.iter().filter(|l| *l != wall).flat_map(ways)
    };
    // Where the other wall of the hole ends at the same rim, with a cone of its own.
    let partner = {
        let other = all().filter(|(begin, end)| {
            let (far, as_the_wall) = back(*end, *begin);
            as_the_wall && far > NEAR && across(*begin) && dist(*begin, at) > NEAR
        });
        let with_rim = other.filter(|(begin, _)| floors.iter().any(|f| on(f, *begin)));
        let mut places = with_rim.map(|(begin, _)| begin);
        places.find(|q| all().any(|side| opens(*q, at, side)))
    };
    let mut far: f64 = 0.0;
    for (begin, end) in all() {
        let (reach, as_the_wall) = back(begin, end);
        let cone = || partner.is_some_and(|q| opens(at, q, (begin, end)));
        let bore = as_the_wall && dist(begin, at) > NEAR && on_floor(begin);
        if bore || cone() {
            far = far.max(reach);
        }
    }
    far
}

/// The lines that a sheet may have beside the hidden ones of the part: each wall of a hole, drawn on through its mouth as far as
/// the mouth goes.
pub fn through_the_mouth(hidden: &Lines) -> Lines {
    super::work::mouths();
    let mut lines = Vec::new();
    for wall in &hidden.lines {
        for (at, other) in [(wall.0, wall.1), (wall.1, wall.0)] {
            let long = dist(at, other);
            if long < NEAR {
                continue;
            }
            let along = from(at, other).map(|v| v / long);
            let far = mouth(at, along, wall, &hidden.lines);
            if far > NEAR {
                lines.push((at, [at[0] - along[0] * far, at[1] - along[1] * far]));
            }
        }
    }
    Lines {
        lines,
        arcs: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::super::work::done;
    use super::*;

    fn lines(all: &[[f64; 4]]) -> Lines {
        Lines {
            lines: all.iter().map(|l| ([l[0], l[1]], [l[2], l[3]])).collect(),
            arcs: Vec::new(),
        }
    }

    /// A plate from y = 0 to 30, seen from the side. The mouth is 12 deep and 20 wide, the hole 10 wide, about x = 50.
    const BORE: [[f64; 4]; 6] = [
        [40.0, 12.0, 60.0, 12.0],
        [45.0, 12.0, 55.0, 12.0],
        [40.0, 0.0, 40.0, 12.0],
        [60.0, 0.0, 60.0, 12.0],
        [45.0, 12.0, 45.0, 30.0],
        [55.0, 12.0, 55.0, 30.0],
    ];

    #[test]
    fn the_walls_of_a_hole_may_be_drawn_through_its_counterbore() {
        let more = through_the_mouth(&lines(&BORE));
        let through = lines(&[[45.0, 0.0, 45.0, 30.0], [55.0, 30.0, 55.0, 0.0]]);
        assert!(through.all_on(&[&lines(&BORE), &more]), "{:?}", more.lines);
        // Not beyond the face of the plate, and nowhere else in the mouth.
        let beyond = lines(&[[45.0, -3.0, 45.0, 30.0]]);
        assert!(!beyond.all_on(&[&lines(&BORE), &more]));
        let beside = lines(&[[50.0, 0.0, 50.0, 12.0]]);
        assert!(!beside.all_on(&[&lines(&BORE), &more]));
        // The walls of the mouth do not go on through the plate: that would be a wider hole.
        let wide = lines(&[[40.0, 0.0, 40.0, 30.0]]);
        assert!(!wide.all_on(&[&lines(&BORE), &more]));
        assert_eq!(more.lines.len(), 2, "{:?}", more.lines);
    }

    #[test]
    fn and_through_a_countersink() {
        let sink = [
            [40.0, 0.0, 45.0, 5.0],
            [60.0, 0.0, 55.0, 5.0],
            [45.0, 5.0, 55.0, 5.0],
            [45.0, 5.0, 45.0, 30.0],
            [55.0, 5.0, 55.0, 30.0],
        ];
        let more = through_the_mouth(&lines(&sink));
        let through = lines(&[[45.0, 0.0, 45.0, 30.0], [55.0, 0.0, 55.0, 30.0]]);
        assert!(through.all_on(&[&lines(&sink), &more]), "{:?}", more.lines);
        // The sides of the cone do not go on into the hole.
        assert_eq!(more.lines.len(), 2, "{:?}", more.lines);
    }

    #[test]
    fn a_hole_without_a_mouth_and_a_blind_one_get_nothing() {
        let plain = [[45.0, 0.0, 45.0, 30.0], [55.0, 0.0, 55.0, 30.0]];
        assert!(through_the_mouth(&lines(&plain)).lines.is_empty());
        // Blind, with its floor: the walls do not go on behind the floor.
        let blind = [
            [45.0, 0.0, 45.0, 12.0],
            [55.0, 0.0, 55.0, 12.0],
            [45.0, 12.0, 55.0, 12.0],
        ];
        assert!(through_the_mouth(&lines(&blind)).lines.is_empty());
        // Two holes side by side that are as deep: the walls of one are no mouth of the other.
        let two = [
            [45.0, 0.0, 45.0, 12.0],
            [55.0, 0.0, 55.0, 12.0],
            [45.0, 12.0, 55.0, 12.0],
            [65.0, 0.0, 65.0, 12.0],
            [75.0, 0.0, 75.0, 12.0],
            [65.0, 12.0, 75.0, 12.0],
        ];
        assert!(through_the_mouth(&lines(&two)).lines.is_empty());
    }

    /// Holes side by side, each with these lines.
    fn row(holes: usize, one: &[[f64; 4]]) -> Lines {
        let on = |i: usize| one.iter().map(move |l| (30.0 * i as f64, l));
        let moved = |(by, l): (f64, &[f64; 4])| [l[0] + by, l[1], l[2] + by, l[3]];
        lines(&(0..holes).flat_map(on).map(moved).collect::<Vec<_>>())
    }

    /// For each end of a wall all lines are looked through a few times, and not once more for each line (#442).
    #[test]
    fn many_holes_take_the_second_power_of_their_lines() {
        let plain = [[45.0, 0.0, 45.0, 30.0], [55.0, 0.0, 55.0, 30.0]];
        for (hidden, through) in [(row(40, &plain), 0), (row(15, &BORE), 30)] {
            let n = hidden.lines.len() as u64;
            let before = done().mouth_lines;
            assert_eq!(through_the_mouth(&hidden).lines.len(), through);
            let looked = done().mouth_lines - before;
            assert!(0 < looked && looked <= 12 * n * n, "{looked} for {n}");
        }
    }
}
