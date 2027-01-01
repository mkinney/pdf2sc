//! Ways to draw a hole that the check of slice 11 has no word for, taken as the look of the builder takes them. A sheet draws a
//! thread at its core, its drill or its outside, and the part has the drilled hole: the lines of a thread are put to where that hole
//! is, and only those. And a drill may be drawn on through its wider mouth, where the part has nothing: that piece of a dashed line is
//! left out. So is the outside of a thread that is dashed around its hole, and a curve at which a hole ends in a slanted face, a
//! groove or another hole. A round of another size than the thread can have stays, and so does each line that the part has where it is drawn.
//! Provenance: original code; plane geometry. What belongs to a thread or a mouth is said by `look_thread.rs`, `look_mouth.rs` and `look_curve.rs` in
//! `plugin/src/build` of this repository.

use pdf2sc_check::flat::Path;
use pdf2sc_check::given::{Look, Stroke};
use pdf2sc_plugin::build::look::{Built, NEAR};
use pdf2sc_plugin::build::look_thread::as_built;
use pdf2sc_plugin::build::looked::Looked;
use pdf2sc_plugin::build::page::{Arc, Line, P, dist};
use pdf2sc_plugin::build::sheet::{Lines, Sheet};

/// Places along a line at which it is asked whether the part has it.
const LOOKS: u32 = 12;

fn along((a, b): &Line, t: f64) -> P {
    [0, 1].map(|k| a[k] + (b[k] - a[k]) * t)
}

fn has(part: &Built, line: &Line) -> bool {
    let at = |n: u32| (f64::from(n) + 0.5) / f64::from(LOOKS);
    (0..LOOKS).all(|n| part.any(along(line, at(n))))
}

/// The line of a stroke, or its arc.
fn lines(stroke: &Stroke) -> Lines {
    let mut on = Lines::default();
    match stroke.path {
        Path::Line { a, b } => on.lines.push((a, b)),
        Path::Arc { c, r, from, sweep } => on.arcs.push(Arc {
            centre: c,
            radius: r,
            from,
            sweep,
            id: 0,
            other: None,
        }),
    }
    on
}

fn long(lines: &Lines) -> f64 {
    let straight = lines.lines.iter().map(|l| dist(l.0, l.1));
    let round = lines.arcs.iter().map(|c| c.radius * c.sweep.abs());
    straight.chain(round).sum()
}

/// What is left of a line without its pieces that lie on one of the others.
fn without(line: Line, others: &[Line]) -> Vec<Line> {
    let mut left = vec![line];
    for (p, q) in others {
        let cut = |one: Line| {
            let way = [one.1[0] - one.0[0], one.1[1] - one.0[1]];
            let long = way[0].hypot(way[1]);
            let from = |p: &P| [p[0] - one.0[0], p[1] - one.0[1]];
            let beside = |p: &P| (from(p)[0] * way[1] - from(p)[1] * way[0]).abs() / long;
            let share = |p: &P| (from(p)[0] * way[0] + from(p)[1] * way[1]) / (long * long);
            if long < NEAR || beside(p) > NEAR || beside(q) > NEAR {
                return vec![one];
            }
            let (low, high) = (share(p).min(share(q)), share(p).max(share(q)));
            let pieces = [(0.0, low.min(1.0)), (high.max(0.0), 1.0)];
            let long_enough = pieces.iter().filter(|(s, t)| (t - s) * long > NEAR);
            let of = |&(s, t): &(f64, f64)| (along(&one, s), along(&one, t));
            long_enough.map(of).collect()
        };
        left = left.into_iter().flat_map(cut).collect();
    }
    left
}

/// Whether a line lies on what a sheet may have beside the part (looked.rs) and is none of the part's own. A piece of such a curve can
/// lie on a line of the part: that line has a longer stroke of its own then. `here`: the strokes of the view, and which are full lines.
fn only_beside(on: &Lines, full: bool, [own, more]: [&Lines; 2], here: &[(bool, Lines)]) -> bool {
    let longer = |(its, other): &(bool, Lines)| {
        *its == full && long(other) > long(on) + NEAR && on.all_on(&[other])
    };
    on.all_on(&[more]) && (!on.all_on(&[own]) || here.iter().any(longer))
}

/// The strokes, those of a hole as the part has it. `looked`: what the look of the builder has worked out, which is not done again
/// here. `unit`: mm of one unit of the sheet.
pub fn as_the_part(
    strokes: Vec<Stroke>,
    (sheet, looked): (&Sheet, &Looked),
    looks: &[Look],
    unit: f64,
) -> Vec<Stroke> {
    let mut strokes = strokes;
    let parts = looked.parts.iter().zip(&looked.beside);
    for (i, (look, (part, beside))) in looks.iter().zip(parts).enumerate() {
        let mouths = &beside.mouths.lines;
        let here = strokes.iter().filter(|s| look_has(look, s));
        let here: Vec<_> = here.map(|s| (s.dash.is_empty(), lines(s))).collect();
        let mut out = Vec::new();
        for mut stroke in strokes {
            if !look_has(look, &stroke) {
                out.push(stroke);
                continue;
            }
            if !sheet.threads.is_empty() {
                let there = |line: &Line| has(part, line);
                let scale = look.scale / unit;
                let on = as_built(&lines(&stroke), i, &part.view, sheet, scale, there);
                if let Some(&(a, b)) = on.lines.first() {
                    stroke.path = Path::Line { a, b };
                }
                if let (Path::Arc { r, .. }, Some(its)) = (&mut stroke.path, on.arcs.first()) {
                    *r = its.radius;
                }
            }
            let (own, more) = match stroke.dash.is_empty() {
                true => (&part.seen, &beside.seen),
                false => (&part.hidden, &beside.hidden),
            };
            let on = lines(&stroke);
            if only_beside(&on, stroke.dash.is_empty(), [own, more], &here) {
                continue;
            }
            match stroke.path {
                Path::Line { a, b } if !stroke.dash.is_empty() && !mouths.is_empty() => {
                    out.extend(without((a, b), mouths).into_iter().map(|(a, b)| Stroke {
                        path: Path::Line { a, b },
                        ..stroke.clone()
                    }));
                }
                _ => out.push(stroke),
            }
        }
        strokes = out;
    }
    strokes
}

/// Whether a stroke lies in this view.
pub fn look_has(look: &Look, stroke: &Stroke) -> bool {
    let ([x, y], a) = (stroke.path.at(0.5), look.area);
    a.left - 1.0 < x && x < a.right + 1.0 && a.top - 1.0 < y && y < a.bottom + 1.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::again_tests::tried_from;
    use crate::answers_tests::common::sheet::{Drawing, across, box_of, down};
    use crate::tried::Doubt;

    #[test]
    fn only_the_piece_on_the_other_line_goes() {
        let wall = ([10.0, 0.0], [10.0, 30.0]);
        let left = without(wall, &[([10.0, 12.0], [10.0, 0.0])]);
        assert_eq!(left, [([10.0, 12.0], [10.0, 30.0])]);
        // A line beside it, or one that ends where it begins, takes nothing.
        let others = [([14.0, 0.0], [14.0, 12.0]), ([10.0, -9.0], [10.0, 0.0])];
        assert_eq!(without(wall, &others), [wall]);
        assert!(without(wall, &[([10.0, -1.0], [10.0, 31.0])]).is_empty());
    }

    #[test]
    fn a_curve_beside_the_part_goes_and_a_line_of_the_part_stays() {
        let line = |to: f64| Lines {
            lines: vec![([0.0, 0.0], [to, 0.0])],
            ..Lines::default()
        };
        let (none, short, whole) = (Lines::default(), line(20.0), line(60.0));
        assert!(only_beside(&short, true, [&none, &short], &[]));
        // On nothing that the look knows: it stays, and the check says what it is.
        assert!(!only_beside(&short, true, [&none, &none], &[]));
        // The part has it as well: it goes only where a longer line of the same kind is drawn there.
        let drawn = |full: bool| [(full, whole.clone()), (true, short.clone())];
        assert!(!only_beside(&short, true, [&whole, &short], &drawn(false)));
        assert!(only_beside(&short, true, [&whole, &short], &drawn(true)));
        assert!(!only_beside(&whole, true, [&whole, &short], &drawn(true)));
    }

    /// A block of 100 x 60 x 30 mm, 3 points for a mm, whose top falls from 60 mm on. The edge there is drawn from above.
    #[test]
    fn the_edge_of_a_slope_is_no_difference_however_slight_it_is() {
        for falls in [4.0, 6.7, 9.0, 14.0, 20.0] {
            let mut d = Drawing::new();
            let (left, right, bottom) = (100.0, 400.0, 490.0);
            let (edge, top, low) = (left + 180.0, bottom - 90.0, bottom - 90.0 + 3.0 * falls);
            let front = [
                [left, bottom],
                [right, bottom],
                [right, low],
                [edge, top],
                [left, top],
            ];
            d.solid.extend((0..5).map(|i| {
                let (a, b) = (front[i], front[(i + 1) % 5]);
                [a[0], a[1], b[0], b[1]]
            }));
            d.solid.extend(box_of(left, 100.0, right, 280.0));
            d.solid.push([edge, 100.0, edge, 280.0]);
            d.sizes.extend([
                across(100.0, left, right, 530.0),
                across(60.0, left, edge, 370.0),
                down(30.0, top, bottom, 60.0),
                down(30.0 - falls, low, bottom, 440.0),
                down(60.0, 100.0, 280.0, 60.0),
            ]);
            let made = tried_from(d.file(), None, Doubt::Stop).expect("a part");
            assert!(made.built.again.is_some() && made.guesses.differs.is_empty());
            // Another place of that edge is a difference.
            let end = d.solid.len() - 1;
            d.solid[end] = [edge + 30.0, 100.0, edge + 30.0, 280.0];
            assert!(tried_from(d.file(), None, Doubt::Stop).is_err());
        }
    }
}
