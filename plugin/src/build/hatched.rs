//! Whether anything on the sheet is hatched as a section (#375): in a view of the part, in a shape that was left out because of its scale or
//! its place, or in one that is no shape for the builder at all. So it looks at the lines of the whole sheet, and not at its views.
//! Hatching is a row of full lines side by side, all aslant and in one direction. Any angle counts, and any pattern with one or two steps.
//! Provenance: original code; plane geometry, and hatching as every book of drawing has it.

use super::by_kind::groups;
use super::given::Turn;
use super::page::{Line, P, dist, near};
use crate::file::File;

/// So many slanted lines, in a view of a plate or a block or in a row, are the hatching of a section.
pub const HATCH: usize = 4;
/// Points: a shorter line says nothing about its direction.
const SHORT: f64 = 2.0;
/// Points: how far from their direction the ends of a line may be, since a file can round its places.
const OFF: f64 = 0.25;
/// Points: lines that are closer are one, and those that are farther apart are no row.
const STEPS: [f64; 2] = [0.5, 72.0];
/// Each part of the way of a line that is less steep than this against the paper's x or y is not aslant.
const ASLANT: f64 = 0.17;
/// Points: no stroke of a letter is as long. Rows of longer lines count also when they were drawn by eye.
const LONG: f64 = 15.0;
/// So many lines are a row in which two steps take turns: in a shorter one it is by chance.
const IN_TURN: usize = 6;
/// By eye, no step is so many times as wide as another one.
const TIMES: f64 = 3.0;
/// More pairs than this are not looked at. A sheet with so many slanted lines close together counts as hatched, which only asks.
const MOST: usize = 4_000_000;

/// A line as it stands in a row: how far across, and from where to where along.
struct Stroke {
    across: f64,
    along: [f64; 2],
}

fn way((a, b): &Line) -> P {
    let long = dist(*a, *b);
    let way = [(b[0] - a[0]) / long, (b[1] - a[1]) / long];
    if way[1] < 0.0 { way.map(|v| -v) } else { way }
}

/// The lines in this direction, from one side of the sheet to the other.
fn strokes(all: &[Line], [u, v]: P) -> Vec<Stroke> {
    let across = |p: &P| p[1] * u - p[0] * v;
    let along = |p: &P| p[0] * u + p[1] * v;
    let mine = all.iter().filter(|(a, b)| near(across(a), across(b), OFF));
    let mut out: Vec<Stroke> = mine
        .map(|(a, b)| Stroke {
            across: (across(a) + across(b)) / 2.0,
            along: [along(a).min(along(b)), along(a).max(along(b))],
        })
        .collect();
    out.sort_by(|a, b| a.across.total_cmp(&b.across));
    out
}

/// Whether these steps from line to line are those of hatching: all alike, or two that take turns in a longer row. `are_long`: the first
/// HATCH lines are too long for letters.
fn is_even(steps: &[f64], are_long: bool) -> bool {
    let same = |a: f64, b: f64| near(a, b, 0.3 + 0.1 * a.min(b));
    let first = &steps[..HATCH - 1];
    let least = first.iter().copied().fold(f64::INFINITY, f64::min);
    let most = first.iter().copied().fold(0.0, f64::max);
    let takes_turns = || steps.iter().zip(&steps[2..]).all(|(a, b)| same(*a, *b));
    same(least, most)
        || are_long && most < TIMES * least
        || steps.len() == IN_TURN - 1 && takes_turns()
}

/// Whether HATCH of them stand side by side. `left`: how many more pairs may be looked at.
fn has_row(all: &[Stroke], left: &mut usize) -> bool {
    // The nearest one on the far side of each. In a thin wall the next line begins a little behind the end of the one before.
    let next: Vec<Option<usize>> = (0..all.len())
        .map(|i| {
            let from = &all[i];
            for (n, to) in all.iter().enumerate().skip(i + 1) {
                let step = to.across - from.across;
                *left = left.saturating_sub(1);
                if step > STEPS[1] || *left == 0 {
                    return None;
                }
                let gap = (to.along[0] - from.along[1]).max(from.along[0] - to.along[1]);
                if step > STEPS[0] && gap < 2.0 * step {
                    return Some(n);
                }
            }
            None
        })
        .collect();
    (0..all.len()).any(|i| {
        let row: Vec<usize> = std::iter::successors(Some(i), |k| next[*k])
            .take(IN_TURN)
            .collect();
        let steps: Vec<f64> = row
            .windows(2)
            .map(|w| all[w[1]].across - all[w[0]].across)
            .collect();
        let is_long = |k: &usize| all[*k].along[1] - all[*k].along[0] > LONG;
        row.len() >= HATCH && is_even(&steps, row[..HATCH].iter().all(is_long))
    })
}

fn in_a_row(lines: &[Line]) -> bool {
    let is_aslant = |l: &&Line| {
        let [u, v] = way(l);
        dist(l.0, l.1) > SHORT && u.abs() > ASLANT && v > ASLANT
    };
    let all: Vec<Line> = lines.iter().filter(is_aslant).copied().collect();
    // The longest line of each degree says the direction exactly.
    let mut longest: [Option<(f64, P)>; 181] = [None; 181];
    for l in &all {
        let (long, way) = (dist(l.0, l.1), way(l));
        let degree = way[1].atan2(way[0]).to_degrees().round() as usize;
        if let Some(best) = longest.get_mut(degree)
            && best.is_none_or(|b| b.0 < long)
        {
            *best = Some((long, way));
        }
    }
    let mut left = MOST;
    let mut ways = longest.iter().flatten();
    ways.any(|(_, way)| has_row(&strokes(&all, *way), &mut left)) || left == 0
}

/// Whether a shape on the sheet is hatched as a section, wherever it stands and in whatever scale. An area that is marked for a finish by
/// slanted lines counts too: nobody can tell the two apart.
pub fn has_hatching(file: &File) -> bool {
    let Ok(turn) = Turn::new(file.drawing.turn) else {
        return false;
    };
    // Distances are those on the paper (settled.rs).
    let by = file.drawing.larger.unwrap_or(1.0);
    let on_paper = |(a, b): &Line| (a.map(|v| v / by), b.map(|v| v / by));
    let whole = groups(&file.drawing, &turn);
    let whole = whole.iter().filter(|g| !g.dash).flat_map(|g| &g.lines);
    in_a_row(&whole.map(on_paper).collect::<Vec<Line>>())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Lines at this angle through a box of this size, so far apart one after the other.
    fn hatch(degrees: f64, [wide, high]: P, steps: &[f64]) -> Vec<Line> {
        let (sin, cos) = degrees.to_radians().sin_cos();
        let (mut out, mut at) = (Vec::new(), -200.0);
        for step in steps.iter().cycle() {
            at += step;
            if at > 200.0 {
                break;
            }
            // Where the line with this distance from the lower left corner enters the box and leaves it.
            let foot = [-sin * at, cos * at];
            let cut = |k: usize, d: f64, most: f64| {
                let (a, b) = (-foot[k] / d, (most - foot[k]) / d);
                (a.min(b), a.max(b))
            };
            let (x, y) = (cut(0, cos, wide), cut(1, sin, high));
            let (from, to) = (x.0.max(y.0), x.1.min(y.1));
            if from < to {
                let p = |t: f64| [foot[0] + t * cos, foot[1] + t * sin];
                out.push((p(from), p(to)));
            }
        }
        out
    }

    #[test]
    fn hatching_counts_at_any_angle_and_in_any_size() {
        for degrees in [30.0, 45.0, 60.0, 120.0, 135.0, 150.0] {
            for size in [[20.0, 24.0], [60.0, 80.0], [240.0, 300.0]] {
                assert!(
                    in_a_row(&hatch(degrees, size, &[5.0])),
                    "{degrees} {size:?}"
                );
            }
            // A thin wall, in which no line reaches as far as the next one begins.
            assert!(in_a_row(&hatch(degrees, [4.0, 90.0], &[7.0])), "{degrees}");
        }
        assert!(
            in_a_row(&hatch(45.0, [60.0, 80.0], &[3.0, 9.0])),
            "in pairs"
        );
        assert!(
            in_a_row(&hatch(45.0, [60.0, 80.0], &[5.0, 7.0, 8.0, 6.0])),
            "by eye"
        );
    }

    #[test]
    fn a_few_slanted_lines_and_level_ones_are_no_hatching() {
        let row = hatch(45.0, [60.0, 80.0], &[6.0]);
        assert!(!in_a_row(&row[4..7]), "three lines");
        assert!(in_a_row(&row[4..8]), "four lines");
        let level: Vec<Line> = (0..9)
            .map(|i| ([0.0, 6.0 * f64::from(i)], [50.0, 6.0 * f64::from(i)]))
            .collect();
        assert!(!in_a_row(&level));
        // Corners cut off, each in another direction or far from the others.
        let corners = [
            ([0.0, 10.0], [10.0, 0.0]),
            ([90.0, 0.0], [100.0, 10.0]),
            ([100.0, 90.0], [90.0, 100.0]),
            ([10.0, 100.0], [0.0, 90.0]),
        ];
        assert!(!in_a_row(&corners));
        // The strokes of letters stand as the word has them.
        let strokes: Vec<Line> = [0.0, 7.0, 31.0, 36.0, 58.0]
            .map(|x| ([x, 0.0], [x + 3.0, 8.0]))
            .to_vec();
        assert!(!in_a_row(&strokes));
    }

    #[test]
    fn lines_without_end_are_not_looked_through() {
        let dense: Vec<Line> = (0..5000)
            .map(|i| ([f64::from(i) * 1e-5, 0.0], [f64::from(i) * 1e-5 + 9.0, 9.0]))
            .collect();
        assert!(in_a_row(&dense), "it only asks");
    }
}
