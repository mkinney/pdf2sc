//! A sheet without any hidden line. Its maker left them out, so that none stands in a view says nothing. The built part may
//! then have hidden lines, but each has to lie where another view shows an edge or the side of a round: so every place that
//! the builder made has been seen somewhere. A CAD program can also leave them out of one view alone (#188): the same counts for a
//! view without any, and the person is told which one it is. Such a view is also explained by the hidden lines of another one, and by a
//! note that says how deep a hole is (#374). The dashed circle of a thread is its sign and no hidden line. Decision:
//! docs/decisions/201-assumed.md.
//! Provenance: original code; plane geometry.

use super::explain::way;
use super::look::{Built, NEAR, built};
use super::look_thread::is_sign;
use super::page::{Arc, Line, View, dist, near};
use super::sheet::Sheet;
use super::sides::{place_on, runs, toward};
use serde_json::Value;

pub const ASSUMED: &str =
    "the drawing shows no hidden lines, so what none of its views shows was taken as not there";

/// Whether this view of the sheet has hidden lines. The sign of a thread is none.
pub fn has_hidden(sheet: &Sheet, view: usize) -> bool {
    let of_it = |c: &Arc| {
        let its = sheet.threads.iter().filter(|t| t.view == view);
        its.into_iter().any(|t| is_sign(c, t))
    };
    let hidden = sheet.views.get(view).map(|v| &v.hidden);
    hidden.is_some_and(|l| !l.lines.is_empty() || !l.arcs.iter().all(of_it))
}

/// Whether no view of the sheet has a hidden line.
pub fn bare(sheet: &Sheet) -> bool {
    !(0..sheet.views.len()).any(|i| has_hidden(sheet, i))
}

/// The views that alone are drawn without their hidden lines, where the part has some: the row of the report for each. Not a
/// section, which has none as a rule. `shots`: the answers to the questions of look.rs, and the part has passed the look.
pub fn left_off(sheet: &Sheet, shots: &[Value]) -> Vec<String> {
    let Ok((_, built)) = built(sheet, shots) else {
        return Vec::new();
    };
    if bare(sheet) {
        return Vec::new();
    }
    let told = |part: &Built| {
        let view = part.view.called();
        format!("{view} is drawn without its hidden lines")
    };
    without_theirs(sheet, &built).map(told).collect()
}

/// The views without any hidden line, where the part has some. Not a section.
fn without_theirs<'a>(sheet: &'a Sheet, built: &'a [Built]) -> impl Iterator<Item = &'a Built> {
    let is_cut = |i: usize| sheet.section.is_some_and(|s| s.view == i);
    let alone = built.iter().enumerate().filter(move |(i, part)| {
        !is_cut(*i) && !has_hidden(sheet, *i) && !part.hidden.all_on(&[&part.seen])
    });
    alone.map(|(_, part)| part)
}

/// Whether the part has hidden lines that the sheet leaves out, in one view or in all. Then the lines of the sheet fit it, but they do
/// not prove it (#375).
pub fn some_left_out(sheet: &Sheet, shots: &[Value]) -> bool {
    built(sheet, shots).is_ok_and(|(_, built)| without_theirs(sheet, &built).next().is_some())
}

/// Whether both sides of a round of a view are lines of another one, `lines`, that run side by side towards the eye of the first one.
/// `k`: the paper's way across it in the first view.
fn has_sides(from: &View, c: &Arc, k: usize, other: &View, lines: &[Line]) -> bool {
    let axis = runs(from.role)[k].0;
    let ways = runs(other.role);
    let across = (0..2).find(|m| ways[*m].0 == axis && ways[1 - m].0 == toward(from.role).0);
    let Some(m) = across else { return false };
    let at = |way: f64| {
        let side = place_on(from, k, c.centre[k] + way * c.radius).1;
        let here =
            move |l: &&Line| way_of(l) == Some(m) && near(place_on(other, m, l.0[m]).1, side, NEAR);
        lines.iter().filter(here)
    };
    let ends = |l: &Line| [l.0[1 - m].min(l.1[1 - m]), l.0[1 - m].max(l.1[1 - m])];
    at(1.0).any(|a| at(-1.0).any(|b| (0..2).all(|e| near(ends(a)[e], ends(b)[e], NEAR))))
}

fn way_of(l: &Line) -> Option<usize> {
    way(l.0, l.1)
}

/// Whether each hidden line of this view of the built part lies where another view has a line, seen or hidden, or at a floor whose depth
/// a note says. The hidden lines of another view count when the sheet has them there: then they are compared with it. On a sheet that
/// has none at all a floor that the person is asked about is as good (sheet.rs).
pub fn shown_elsewhere(view: usize, built: &[Built], sheet: &Sheet) -> bool {
    let part = &built[view];
    let floors: &[_] = if bare(sheet) { &sheet.asked } else { &[] };
    let is_cut = |i: usize| sheet.section.is_some_and(|s| s.view == i);
    let others = || {
        let others = built.iter().enumerate().filter(|(i, _)| *i != view);
        others.flat_map(|(i, o)| {
            let hidden = (has_hidden(sheet, i) && !is_cut(i)).then_some((o, &o.hidden));
            [Some((o, &o.seen)), hidden].into_iter().flatten()
        })
    };
    // Whether another view has a line or the side of a round at this place along the paper's k.
    let seen = |k: usize, on_page: f64| {
        let (axis, at) = place_on(&part.view, k, on_page);
        let mut said = floors.iter().chain(&sheet.noted);
        said.any(|f| f.0 == axis && near(f.1, at, NEAR))
            || others().any(|(other, lines)| {
                let ways = runs(other.view.role);
                (0..2).filter(|m| ways[*m].0 == axis).any(|m| {
                    let here = |on_page: f64| near(place_on(&other.view, m, on_page).1, at, NEAR);
                    // A slanted edge ends at an edge that this view shows as a point, as at the corner of a tab.
                    let level = |l: &Line| match way_of(l) {
                        Some(k) => k == m && here(l.0[m]),
                        None => here(l.0[m]) || here(l.1[m]),
                    };
                    let mut rounds = lines.arcs.iter().flat_map(|c| c.extremes());
                    lines.lines.iter().any(level) || rounds.any(|p| here(p[m]))
                })
            })
    };
    let shown = |line: &Line| match way_of(line) {
        Some(k) => seen(k, line.0[k]),
        // Aslant, as at the chamfer around a hole: both of its ends are at places that are seen.
        None => [line.0, line.1]
            .iter()
            .all(|p| (0..2).all(|k| seen(k, p[k]))),
    };
    // A round is shown by a view from the same or the other side, or by its two sides in the views across: in one of them when it lies
    // about the axis of a turned part, else both ways, since one of them alone does not say where it is the other way.
    let middle = |v: &View| [(v.x0 + v.x1) / 2.0, (v.y0 + v.y1) / 2.0];
    let round = |c: &Arc| {
        let v = &part.view;
        let same = |other: &View, o: &Arc| {
            let place = |k: usize| {
                let (axis, at) = place_on(v, k, c.centre[k]);
                let m = (0..2).find(|m| runs(other.role)[*m].0 == axis);
                m.is_some_and(|m| near(place_on(other, m, o.centre[m]).1, at, NEAR))
            };
            o.whole() && near(o.radius, c.radius, NEAR) && place(0) && place(1)
        };
        let sides = |k: usize| others().any(|(o, l)| has_sides(v, c, k, &o.view, &l.lines));
        let on_axis = sheet.side.is_some() && dist(c.centre, middle(v)) < NEAR;
        c.whole()
            && (others().any(|(o, l)| l.arcs.iter().any(|a| same(&o.view, a)))
                || if on_axis {
                    (0..2).any(sides)
                } else {
                    (0..2).all(sides)
                })
    };
    part.hidden.arcs.iter().all(round) && part.hidden.lines.iter().all(shown)
}

#[cfg(test)]
mod tests {
    use super::super::page::Role;
    use super::*;
    use serde_json::{Value, json};

    fn shot(lines: &[([f64; 4], &str)], wide: f64) -> Value {
        let line = |([x, y, u, v], seen): &([f64; 4], &str)| {
            let path = json!([{"type": "line", "a": [x, y], "b": [u, v]}]);
            json!({"source": {"tangent": false}, "pieces": [{"visibility": seen, "path": path}]})
        };
        let lines: Vec<Value> = lines.iter().map(line).collect();
        json!({"boundary_mm": {"min": [0, 0], "max": [wide, 30]}, "lines": lines})
    }

    fn sheet_of(built: &[Built], side: Option<usize>) -> Sheet {
        let views = built.iter().map(|b| b.view.clone()).collect();
        Sheet::new(&[], views, &[], side, None)
    }

    /// The end of a turned part, 30 mm wide, with a hidden round about its axis, or `off` that. From the side two lines lie 5 mm above
    /// and below the axis, one of them so long.
    fn hidden_round(off: f64, long: f64, turned: bool) -> bool {
        let view = |x: f64, wide: f64, role: Role| View {
            role,
            ..View::new(vec![([x, 100.0], [x + wide, 130.0])], &[])
        };
        let lines = [
            ([0.0, 10.0, 20.0, 10.0], "visible"),
            ([0.0, 20.0, long, 20.0], "visible"),
        ];
        let circle = json!([{"type": "arc", "center": [15.0 + off, 15.0], "radius": 5.0, "start": 0.0, "sweep": std::f64::consts::TAU}]);
        let end = json!({"boundary_mm": {"min": [0, 0], "max": [30, 30]},
            "lines": [{"source": {"tangent": false}, "pieces": [{"visibility": "hidden", "path": circle}]}]});
        let built = [
            Built::new(&shot(&lines, 40.0), view(100.0, 40.0, Role::Front), 1.0),
            Built::new(&end, view(200.0, 30.0, Role::Right), 1.0),
        ];
        let built = built.map(Option::unwrap);
        shown_elsewhere(1, &built, &sheet_of(&built, turned.then_some(0)))
    }

    #[test]
    fn a_hidden_round_needs_both_of_its_sides() {
        assert!(hidden_round(0.0, 20.0, true));
        assert!(!hidden_round(0.0, 15.0, true));
        // One view across does not say where it lies the other way, unless it is about the axis.
        assert!(!hidden_round(0.0, 20.0, false));
        assert!(!hidden_round(4.0, 20.0, true));
    }

    /// A plate of 40 x 30 x 5 mm with its corner cut off from half of its height on, a point for a mm. From the side a hidden line
    /// is so high.
    fn hidden_at(high: f64) -> bool {
        let front = [
            [0.0, 0.0, 40.0, 0.0],
            [40.0, 0.0, 40.0, 15.0],
            [40.0, 15.0, 32.0, 30.0],
            [32.0, 30.0, 0.0, 30.0],
            [0.0, 30.0, 0.0, 0.0],
        ];
        let side = ([0.0, high, 5.0, high], "hidden");
        let view = |x: f64, wide: f64, role: Role| View {
            role,
            ..View::new(vec![([x, 100.0], [x + wide, 130.0])], &[])
        };
        let front = shot(&front.map(|l| (l, "visible")), 40.0);
        let built = [
            Built::new(&front, view(100.0, 40.0, Role::Front), 1.0),
            Built::new(&shot(&[side], 5.0), view(200.0, 5.0, Role::Right), 1.0),
        ];
        let built = built.map(Option::unwrap);
        shown_elsewhere(1, &built, &sheet_of(&built, None))
    }

    #[test]
    fn the_end_of_a_slanted_edge_shows_a_place() {
        assert!(hidden_at(15.0));
        assert!(!hidden_at(20.0));
    }
}
