//! Where a dashed line ends whose pattern runs out in a gap (#581): at the edge behind this gap. A file with a dash pattern has it so long.
//! Only when nothing else stands at this end: it can be the floor of a hole. Provenance: original code; plane geometry.

use super::kinds::is_even;
use super::{BESIDE, Joined, THINNER, TOUCH, is_along};
use crate::Page;
use crate::one_pen::{AT, Line, cross, minus, off, way_of};
use crate::pen::Pen;
use crate::shapes::{Arc, Point, distance};

/// Points: an end that is nearer stands on the line. The builder asks for a wall from face to face, and half a point less is none.
const ON: f64 = 0.05;

/// How far a dashed line goes on behind its end `end`, and the line behind this gap at which it ends then. `to`: the lines at which a
/// hidden line can end. None when it stands on one of them already, or when there is none.
fn goes_on(end: Point, way: Point, gap: f64, to: &[Line]) -> Option<(f64, Line)> {
    let far = |line: &Line| {
        let across = cross(way, way_of(*line));
        let far = cross(minus(line[0], end), way_of(*line)) / across;
        let on = [0, 1].map(|k| end[k] + far * way[k]);
        let is_met = across.abs() > 0.1 && far > ON && (far < gap || is_even(far, gap));
        if is_met && off(on, *line) < AT {
            return Some((far, *line));
        }
        (off(end, *line) < AT).then_some((0.0, *line))
    };
    let all = to.iter().filter_map(far);
    let nearest = all.min_by(|a, b| a.0.total_cmp(&b.0));
    nearest.filter(|(far, _)| *far > ON)
}

/// The last piece of the pattern can be a stroke that is too short to say which way it goes: it lies along the row, in its pen.
fn is_crumb((line, pen): &(Line, Option<Pen>), row: &Joined) -> bool {
    let is_its = |p: &Pen| p.dash == "none" && (p.width - row.width).abs() < 1e-6;
    let is_short = distance(line[0], line[1]) <= TOUCH;
    is_short && pen.as_ref().is_some_and(is_its) && is_along(*line, row.line, BESIDE)
}

/// Whether nothing stands within one gap of this end but the row itself and the line that it goes on to: no line and no arc, in any pen
/// and of any length.
fn is_free(page: &Page, row: &Joined, end: Point, to: Line) -> bool {
    let is_near = |far: f64| far < row.gap || is_even(far, row.gap);
    let is_other = |(i, one): (usize, &(Line, Option<Pen>))| {
        let is_own = row.strokes.contains(&i) || is_crumb(one, row);
        is_near(off(end, one.0)) && !is_along(one.0, to, BESIDE) && !is_own
    };
    let is_round = |(arc, _): &(Arc, Pen)| {
        // Also an arc that ends before it comes so near: that is rather too careful.
        is_near((distance(end, arc.centre) - arc.radius).abs())
    };
    !page.lines.iter().enumerate().any(is_other) && !page.arcs.iter().any(is_round)
}

/// A line that goes on by so much at both ends.
fn longer([a, b]: Line, by: [f64; 2]) -> Line {
    let way = way_of([a, b]);
    let at = |p: Point, by: f64| [0, 1].map(|k| p[k] + by * way[k]);
    [at(a, -by[0]), at(b, by[1])]
}

/// Dashed lines whose pattern runs out in a gap are made as long as they are: to the outline, or to another dashed line. False when
/// something else stands at such an end: then nobody knows where the line ends.
pub fn run_to_edges(page: &Page, rows: &mut [Joined]) -> bool {
    let hidden = rows.iter().filter(|r| r.dash == "dash");
    let hidden: Vec<Line> = hidden.map(|r| longer(r.line, [r.gap; 2])).collect();
    for row in rows.iter_mut().filter(|r| r.dash == "dash") {
        let is_heavy = |pen: &Option<Pen>| {
            pen.as_ref()
                .is_some_and(|p| p.dash == "none" && row.width < THINNER * p.width)
        };
        let outline = page.lines.iter().filter(|(_, pen)| is_heavy(pen));
        let to: Vec<Line> = outline
            .map(|(line, _)| *line)
            .chain(hidden.iter().copied())
            .filter(|line| !is_along(*line, row.line, BESIDE))
            .collect();
        let way = way_of(row.line);
        let mut by = [0.0; 2];
        for (k, way) in [way.map(|v| -v), way].into_iter().enumerate() {
            if let Some((far, to)) = goes_on(row.line[k], way, row.gap, &to) {
                if !is_free(page, row, row.line[k], to) {
                    return false;
                }
                by[k] = far;
            }
        }
        row.line = longer(row.line, by);
        let is_in = |line: &Line| line.iter().all(|p| off(*p, row.line) < BESIDE);
        let all = page.lines.iter().enumerate();
        let crumbs = all.filter(|(_, one)| is_crumb(one, row) && is_in(&one.0));
        let crumbs: Vec<usize> = crumbs.map(|(i, _)| i).collect();
        row.strokes.extend(crumbs);
    }
    true
}
