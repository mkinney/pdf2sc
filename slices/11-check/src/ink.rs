//! Which strokes of a view are its outline. One rule, by the pen and not by what a stroke may mean: an edge that is seen is
//! thick; an edge that is hidden is a row of dashes that are all alike; all else (lines of sizes, hatching, centre lines with
//! their long and short dashes) is thin and no part of the outline. Where each dash is a stroke of its own, a row of at
//! least three alike in one run is found again.
//! Provenance: original code. That a sheet has a thick and a thin line, and what each is for, is ISO 128 as
//! docs/standards of this repository retells it; plugin/src/build/sheet.rs sorts lines by width and dashes in the same spirit.

use crate::flat::Path;
use crate::geo::{P2, far};
use crate::given::{Look, Place, Size, Stroke};
use crate::undecided::Undecided;

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Ink {
    pub thick: Vec<Path>,
    /// Hidden edges, as far as dashes say so.
    pub dashed: Vec<Path>,
    /// All that is not thick, dashed ones too.
    pub thin: Vec<Path>,
    /// The longest gap between two dashes that are strokes of their own; 0 where a dashed line is one stroke.
    pub gap: f64,
    /// As wide as the edges, and not proven to be one (undecided.rs). None of them is in the other lists.
    pub undecided: Undecided,
}

impl Ink {
    /// Takes what is not proven out of the edges.
    pub fn set_aside(&mut self, its: Undecided) {
        let is = |p: &Path| its.paths.contains(p);
        let (open, thick) = self.thick.iter().copied().partition(is);
        self.thick = thick;
        self.undecided = Undecided { paths: open, ..its };
    }
}

/// No tick of an arrow is longer, in points.
const TICK: f64 = 12.0;
/// Nor one that stands aslant across its thin line where a size has its arrow. Not elsewhere: hatching ends at edges like that.
const LONG_TICK: f64 = 20.0;
/// How near to another line the end of an edge is that joins it, in points.
const JOINED: f64 = 0.05;

fn inside(look: &Look, p: P2, grow: f64) -> bool {
    let a = look.area;
    p[0] >= a.left - grow
        && p[0] <= a.right + grow
        && p[1] >= a.top - grow
        && p[1] <= a.bottom + grow
}

pub fn in_view(look: &Look, path: &Path, grow: f64) -> bool {
    inside(look, path.at(0.5), grow)
        && (path.is_round()
            || (inside(look, path.at(0.0), grow) && inside(look, path.at(1.0), grow)))
}

/// The width of the thick line of a sheet: the widest that carries a tenth of the full lines in the views. And whether the
/// sheet has a thinner one at all; without one, a line of a size cannot be told from an edge.
pub fn thick_width(strokes: &[Stroke], views: &[Look]) -> (f64, bool) {
    let mut widths: Vec<(f64, f64)> = Vec::new();
    let mut all = 0.0;
    for s in strokes
        .iter()
        .filter(|s| s.dash.is_empty() && views.iter().any(|v| in_view(v, &s.path, 1.0)))
    {
        all += s.path.long();
        match widths.iter_mut().find(|w| (w.0 - s.width).abs() < 0.005) {
            Some(found) => found.1 += s.path.long(),
            None => widths.push((s.width, s.path.long())),
        }
    }
    let thick = widths
        .iter()
        .filter(|w| w.1 >= 0.1 * all)
        .map(|w| w.0)
        .fold(0.0, f64::max);
    let thinner = strokes.iter().any(|s| s.width < 0.8 * thick);
    (thick, thinner)
}

/// Are the lines of the sizes drawn with the pen of the edges? The full strokes that lie on the dimension lines say it: then a
/// line in a view can be one of a size, whatever is thinner elsewhere on the sheet, such as its frame. Where no size has a dimension line
/// that is drawn, as at a washer whose sizes are diameters, these say it: a dimension line that lies outside of its ends, as between
/// arrows that point inwards, and the leaders, which end on a round and come from its side.
pub fn one_pen(strokes: &[Stroke], sizes: &[Size], thick: f64, near: f64) -> bool {
    let mut its: Vec<&Stroke> = Vec::new();
    let straight = || {
        let full = strokes.iter().filter(|s| s.dash.is_empty());
        full.filter_map(|s| match s.path {
            Path::Line { a, b } => Some((s, a, b)),
            Path::Arc { .. } => None,
        })
    };
    for size in sizes {
        let Place::Between { line: [a, b], .. } = size.place else {
            continue;
        };
        let line = Path::Line { a, b };
        let on_it = |s: &Stroke| {
            [0.0, 0.5, 1.0]
                .iter()
                .all(|&t| line.off(s.path.at(t)) <= near)
        };
        its.extend(straight().map(|s| s.0).filter(|s| on_it(s)));
    }
    if its.is_empty() {
        let along = |a: P2, b: P2, c: P2, d: P2| {
            let (u, v) = (way(a, b), way(c, d));
            (u[0] * v[0] + u[1] * v[1]).abs()
        };
        // A diameter can be given by two ends across a round that is drawn there.
        let drawn = |c: P2, r: f64| {
            strokes.iter().any(|s| match s.path {
                Path::Arc { c: its, r: own, .. } => far(its, c) <= near && (own - r).abs() <= near,
                Path::Line { .. } => false,
            })
        };
        let leads = |size: &Size, a: P2, b: P2| {
            let on_round = |middle: P2, radius: f64| {
                [a, b].iter().any(|p| {
                    (far(*p, middle) - radius).abs() <= near && along(middle, *p, a, b) > 0.5
                })
            };
            match size.place {
                Place::Round { middle, radius } => on_round(middle, radius),
                Place::Between { line: [c, d], .. } => {
                    let (middle, radius) = (Path::Line { a: c, b: d }.at(0.5), far(c, d) / 2.0);
                    let at_end = [(c, a), (c, b), (d, a), (d, b)];
                    at_end.iter().any(|(e, p)| far(*e, *p) <= near) && along(c, d, a, b) > 0.9999
                        || drawn(middle, radius) && on_round(middle, radius)
                }
                Place::Thick | Place::NoWord => false,
            }
        };
        let led = straight().filter(|(_, a, b)| sizes.iter().any(|size| leads(size, *a, *b)));
        its.extend(led.map(|s| s.0));
    }
    let long = |s: &&Stroke| s.path.long();
    let wide = its.iter().filter(|s| s.width >= 0.8 * thick);
    wide.map(long).sum::<f64>() > 0.5 * its.iter().map(long).sum::<f64>()
}

/// A dash: one stroke, or the strokes that follow each other without a gap (a dash on a round is drawn as short lines).
struct Dash {
    paths: Vec<Path>,
    begin: P2,
    end: P2,
    long: f64,
}

fn way(a: P2, b: P2) -> P2 {
    let l = far(a, b).max(1e-12);
    [(b[0] - a[0]) / l, (b[1] - a[1]) / l]
}

fn bend(u: P2, v: P2) -> f64 {
    (u[0] * v[0] + u[1] * v[1]).clamp(-1.0, 1.0).acos()
}

/// The dashes that stand in a row of at least three alike, and the longest gap in such a row.
fn rows(thin: &[Path]) -> (Vec<Path>, f64) {
    let mut dashes: Vec<Dash> = Vec::new();
    for path in thin {
        let Path::Line { a, b } = *path else { continue };
        match dashes.last_mut() {
            // It goes on where the last one ended, nearly straight: the same dash.
            Some(last)
                if far(last.end, a) < 0.02 && bend(way(last.begin, last.end), way(a, b)) < 0.5 =>
            {
                last.paths.push(*path);
                last.long += far(a, b);
                last.end = b;
            }
            _ => dashes.push(Dash {
                paths: vec![*path],
                begin: a,
                end: b,
                long: far(a, b),
            }),
        }
    }
    let n = dashes.len();
    // The dash that follows each one in its row: a little way ahead, in the same direction, and not longer.
    let next: Vec<Option<usize>> = (0..n)
        .map(|i| {
            let d = &dashes[i];
            let ahead = d
                .paths
                .last()
                .map_or([1.0, 0.0], |p| way(p.at(0.0), p.at(1.0)));
            (0..n)
                .filter(|&j| j != i)
                .filter(|&j| {
                    let e = &dashes[j];
                    let gap = far(d.end, e.begin);
                    let first = e
                        .paths
                        .first()
                        .map_or([1.0, 0.0], |p| way(p.at(0.0), p.at(1.0)));
                    gap > 0.02
                        && gap <= 0.9 * d.long
                        && e.long <= 1.34 * d.long
                        && bend(ahead, way(d.end, e.begin)) < 0.5
                        && bend(ahead, first) < 0.5
                })
                .min_by(|&a, &b| {
                    far(d.end, dashes[a].begin).total_cmp(&far(d.end, dashes[b].begin))
                })
        })
        .collect();
    let mut first = vec![true; n];
    next.iter().flatten().for_each(|&j| first[j] = false);
    let (mut out, mut widest) = (Vec::new(), 0.0f64);
    for start in (0..n).filter(|&i| first[i]) {
        let mut row = vec![start];
        while let Some(j) = next[row[row.len() - 1]].filter(|j| !row.contains(j)) {
            row.push(j);
        }
        // A centre line, long and short by turns, is no such row.
        // At least three are as long as the first; only the last one may be shorter, where the line ends.
        let full = row
            .iter()
            .filter(|&&i| dashes[i].long >= 0.75 * dashes[start].long)
            .count();
        let alike = full >= 3
            && full + 1 >= row.len()
            && row[..row.len() - 1]
                .iter()
                .all(|&i| dashes[i].long >= 0.75 * dashes[start].long);
        // And the gaps are alike too: two lines that happen to follow each other are no row.
        let gaps: Vec<f64> = row
            .windows(2)
            .map(|pair| far(dashes[pair[0]].end, dashes[pair[1]].begin))
            .collect();
        let (least, most) = (
            gaps.iter().copied().fold(f64::INFINITY, f64::min),
            gaps.iter().copied().fold(0.0, f64::max),
        );
        if row.len() >= 3 && alike && most <= 1.5 * least {
            widest = widest.max(most);
            out.extend(row.iter().flat_map(|&i| dashes[i].paths.iter().copied()));
        }
    }
    (out, widest)
}

/// Can this size have an arrow here: at an end of its dimension line, or on its round?
fn arrow_at(size: &Size, p: P2) -> bool {
    match size.place {
        Place::Between { line, .. } => line.iter().any(|e| far(*e, p) < 0.3),
        Place::Round { middle, radius } => (far(middle, p) - radius).abs() < 0.3,
        Place::Thick | Place::NoWord => false,
    }
}

/// The ink of one view. `thick`: the width of the thick line of the sheet.
pub fn ink(strokes: &[Stroke], sizes: &[Size], look: &Look, thick: f64) -> Ink {
    let mut out = Ink::default();
    let mut loose = Vec::new();
    // A short thick stroke across the end of a thin line is the tick of an arrow, as some sheets draw them, and no edge.
    let ends: Vec<(P2, Option<P2>)> = strokes
        .iter()
        .filter(|s| s.width < 0.8 * thick)
        .flat_map(|s| {
            let (a, b) = (s.path.at(0.0), s.path.at(1.0));
            let along = (!s.path.is_round()).then(|| way(a, b));
            [(a, along), (b, along)]
        })
        .collect();
    let tick = |path: &Path| {
        let (long, own) = (path.long(), way(path.at(0.0), path.at(1.0)));
        let aslant = |u: P2| (0.5..0.87).contains(&(u[0] * own[0] + u[1] * own[1]).abs());
        !path.is_round()
            && long < LONG_TICK
            && ends.iter().any(|(e, along)| {
                far(*e, path.at(0.5)) < 0.3
                    && (long < TICK
                        || along.is_some_and(aslant) && sizes.iter().any(|s| arrow_at(s, *e)))
            })
    };
    // A tick stands free. What joins thick lines at both of its ends is an edge, also where a leader points at its middle.
    let joined = |path: &Path| {
        let on = |p: P2| {
            let full = |s: &&Stroke| s.dash.is_empty() && s.width >= 0.8 * thick;
            let mut all = strokes.iter().filter(full);
            all.any(|s| s.path != *path && s.path.off(p) < JOINED)
        };
        on(path.at(0.0)) && on(path.at(1.0))
    };
    for s in strokes.iter().filter(|s| in_view(look, &s.path, 2.0)) {
        let is_thick = s.dash.is_empty() && s.width >= 0.8 * thick;
        if is_thick && (!tick(&s.path) || joined(&s.path)) {
            out.thick.push(s.path);
            continue;
        }
        out.thin.push(s.path);
        match s.dash.len() {
            0 => loose.push(s.path),
            1 | 2 => out.dashed.push(s.path),
            _ => {}
        }
    }
    let (rows, gap) = rows(&loose);
    out.dashed.extend(rows);
    out.gap = gap;
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::draw::Frame;
    use crate::given::Cut;
    use pdf2sc_sheet::Area;

    fn stroke(a: P2, b: P2, width: f64, dash: &[f64]) -> Stroke {
        Stroke {
            path: Path::Line { a, b },
            width,
            dash: dash.to_vec(),
        }
    }

    #[test]
    fn thick_is_outline_dashes_alike_are_hidden_and_a_centre_line_is_neither() {
        let look = Look {
            area: Area::of([0.0, 0.0, 100.0, 100.0]),
            frame: Frame::FRONT,
            scale: 1.0,
            cut: Cut::Plain,
        };
        let mut strokes = vec![
            stroke([0.0, 0.0], [100.0, 0.0], 1.2, &[]),
            stroke([0.0, 50.0], [100.0, 50.0], 0.5, &[4.0, 2.0]),
        ];
        strokes.push(stroke(
            [0.0, 60.0],
            [100.0, 60.0],
            0.5,
            &[10.0, 2.0, 2.0, 2.0],
        ));
        strokes.push(stroke([300.0, 0.0], [400.0, 0.0], 1.2, &[]));
        // Each dash a stroke: a hidden line at y = 70, and a centre line at y = 80.
        for i in 0..6 {
            strokes.push(stroke(
                [i as f64 * 6.0, 70.0],
                [i as f64 * 6.0 + 4.0, 70.0],
                0.5,
                &[],
            ));
            strokes.push(stroke(
                [i as f64 * 16.0, 80.0],
                [i as f64 * 16.0 + 10.0, 80.0],
                0.5,
                &[],
            ));
            strokes.push(stroke(
                [i as f64 * 16.0 + 12.0, 80.0],
                [i as f64 * 16.0 + 14.0, 80.0],
                0.5,
                &[],
            ));
        }
        let (thick, thinner) = thick_width(&strokes, &[look]);
        assert!((thick - 1.2).abs() < 1e-9 && thinner);
        let ink = ink(&strokes, &[], &look, thick);
        assert_eq!(
            ink.thick.len(),
            1,
            "the thick line outside of the view is not its ink"
        );
        assert_eq!(ink.dashed.len(), 7, "{:?}", ink.dashed);
        assert!((ink.gap - 2.0).abs() < 1e-9);
        assert_eq!(ink.thin.len(), 2 + 18);
    }

    #[test]
    fn a_short_edge_that_a_leader_points_at_is_no_tick() {
        let look = Look {
            area: Area::of([0.0, 0.0, 100.0, 50.0]),
            frame: Frame::FRONT,
            scale: 1.0,
            cut: Cut::Plain,
        };
        // A chamfer of 3 at a corner, a leader to its middle; and a tick that stands free at the end of another thin line.
        let strokes = [
            stroke([0.0, 0.0], [97.0, 0.0], 1.0, &[]),
            stroke([97.0, 0.0], [100.0, 3.0], 1.0, &[]),
            stroke([100.0, 3.0], [100.0, 50.0], 1.0, &[]),
            stroke([98.5, 1.5], [110.0, -10.0], 0.25, &[]),
            stroke([20.0, 25.0], [60.0, 25.0], 0.25, &[]),
            stroke([18.0, 27.0], [22.0, 23.0], 1.0, &[]),
        ];
        let ink = ink(&strokes, &[], &look, 1.0);
        assert_eq!(ink.thick, [0, 1, 2].map(|i: usize| strokes[i].path));
    }
}
