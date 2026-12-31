//! A part that is one outline drawn out straight, on a sheet that does not name its projection (#188). Both projections make the same
//! part, but not the same views: an edge that is seen from the one side can be hidden from the other. So a plan of it is taken only
//! when its views have the full and the dashed lines that the sheet has.
//! Provenance: original code; plane geometry and the meaning of full and dashed lines, as every book of drawing has it.

use super::look::{NEAR, steps as places_along};
use super::look_hidden::{bare, has_hidden};
use super::page::{Arc, Line, P, TOUCH, dist, near};
use super::plan::Plan;
use super::sheet::{Lines, Shown};
use super::sides::{page_at, place_on, runs, toward};
use super::steps::{Step, plane};
use super::which_side::{DEEP, SAME, nearest};
use std::collections::BTreeSet;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

/// Radians: how far the ways of two lines may differ where one runs into the other without a bend.
const SMOOTH: f64 = 0.02;

/// The plane of the sketches, when the part is one outline, drawn out straight, and all that is cut goes right through it. It is its
/// own mirror image then, so the views make the same part in both projections: only which way it lies can be another.
fn plane_of(steps: &[Step]) -> Option<&str> {
    let (mut planes, mut bodies) = (BTreeSet::new(), 0);
    for (command, args) in steps {
        match command.as_str() {
            "sketch.create" => {
                planes.insert(args["plane"].as_str()?);
            }
            "solid.extrude" if args["operation"] == "new" => bodies += 1,
            "solid.extrude" if args["operation"] == "cut" && args["through_all"] == true => {}
            other if other.starts_with("sketch.") => {}
            _ => return None,
        }
    }
    let one = bodies == 1 && planes.len() == 1;
    planes.into_iter().next().filter(|_| one)
}

/// The ends of all lines and rounds: where, which way it goes from there, and whether it is round.
fn ends_of(lines: &Lines) -> Vec<(P, f64, bool)> {
    let way = |a: P, b: P| (b[1] - a[1]).atan2(b[0] - a[0]);
    let straight = lines.lines.iter();
    let straight = straight.flat_map(|&(a, b)| [(a, way(a, b), false), (b, way(b, a), false)]);
    let mut out: Vec<_> = straight.collect();
    for c in lines.arcs.iter().filter(|c| !c.whole()) {
        let [a, b] = c.ends();
        out.push((a, c.from + FRAC_PI_2, true));
        out.push((b, c.from + c.sweep - FRAC_PI_2, true));
    }
    out
}

/// The outermost places of a round along the paper's `k`: its side is seen as an edge there.
fn sides_of(c: &Arc, k: usize) -> Vec<P> {
    let slack = SAME / c.radius;
    let on = |angle: &f64| (angle - c.from + slack).rem_euclid(TAU) <= c.sweep + 2.0 * slack;
    let first = if k == 0 { 0.0 } else { FRAC_PI_2 };
    let both = [first, first + PI].into_iter().filter(on);
    both.map(|angle| c.toward(angle)).collect()
}

/// Where the part has edges along it, for a view that has the paper's `k` of this one across its lines. With each whether a sheet has
/// to show it: where a round runs into another line without a bend it can be left out.
fn corners(face: &Lines, k: usize) -> Vec<(P, bool)> {
    let ends = ends_of(face);
    let mut out = Vec::new();
    for (i, (p, way, round)) in ends.iter().enumerate() {
        let others = ends.iter().enumerate().filter(|(n, _)| *n != i);
        let mut goes_on = others.map(|(_, e)| e).filter(|(q, other, _)| {
            dist(*q, *p) < TOUCH && near((other - way).rem_euclid(TAU), PI, SMOOTH)
        });
        match goes_on.next() {
            // One line in two pieces.
            Some((_, _, false)) if !round => {}
            other => out.push((*p, other.is_none())),
        }
    }
    let sides = face.arcs.iter().flat_map(|c| sides_of(c, k));
    out.extend(sides.map(|p| (p, true)));
    out
}

/// What a view has at one place across its lines.
struct Edge {
    /// On the page.
    at: f64,
    /// An edge with nothing before it, and whether the sheet has to show it.
    seen: Option<bool>,
    /// The same of an edge behind something.
    hidden: Option<bool>,
    /// Nothing of it is seen from the other side either.
    inside: bool,
}

/// The edges of the part inside of the view `shown`, which has them across the paper's `k`. `face`: the view along the part.
fn expected(shown: &Shown, k: usize, face: &Shown) -> Option<Vec<Edge>> {
    let (v, w) = (shown.view(), face.view());
    let (deep, sign) = toward(v.role);
    let axis = runs(v.role)[k].0;
    let j = (0..2).find(|j| runs(w.role)[*j].0 == axis && runs(w.role)[1 - j].0 == deep)?;
    // Where a place of the face lies along that axis, and how near to the eye.
    let turned = |p: P| {
        [
            place_on(&w, j, p[j]).1,
            sign * place_on(&w, 1 - j, p[1 - j]).1,
        ]
    };
    let rounds = face.seen.arcs.iter().flat_map(Arc::pieces);
    let lines = face.seen.lines.iter().copied().chain(rounds);
    let lines: Vec<Line> = lines.map(|(a, b)| (turned(a), turned(b))).collect();
    let all = corners(&face.seen, j).into_iter();
    let all: Vec<(P, bool)> = all.map(|(p, sure)| (turned(p), sure)).collect();
    let (low, high) = (DEEP, v.size()[k] - DEEP);
    let mut places: Vec<f64> = all.iter().map(|(p, _)| p[0]).collect();
    places.retain(|at| low < *at && *at < high);
    places.sort_by(f64::total_cmp);
    places.dedup_by(|b, a| near(*a, *b, SAME));
    let edge = |place: f64| {
        let here: Vec<(f64, bool)> = all
            .iter()
            .filter(|(p, _)| near(p[0], place, SAME))
            .map(|(p, sure)| (p[1], *sure))
            .collect();
        // Whether nothing stands before it, as seen from this side (1) or from the other one (-1).
        let is_seen = |deep: f64, way: f64| {
            let turn = |p: P| [p[0], way * p[1]];
            let before = |l: &Line| nearest(&(turn(l.0), turn(l.1)), place);
            let mut before = lines.iter().filter_map(before);
            before.all(|front| front < way * deep + DEEP)
        };
        let any = |seen: bool| {
            let mine = here.iter().filter(|c| is_seen(c.0, 1.0) == seen);
            mine.map(|c| c.1).reduce(|a, b| a || b)
        };
        Edge {
            at: page_at(&v, k, place),
            seen: any(true),
            hidden: any(false),
            inside: !here.iter().any(|c| is_seen(c.0, 1.0) || is_seen(c.0, -1.0)),
        }
    };
    Some(places.into_iter().map(edge).collect())
}

/// Whether the view has the lines of these edges, and no others inside of it. `bare`: the sheet has no hidden line at all. Then an
/// edge without a line may be a hidden one, but only where it would be hidden in the other projection too.
fn fits(shown: &Shown, k: usize, edges: &[Edge], bare: bool) -> bool {
    let [x0, y0, x1, y1] = shown.bounds;
    let sides = [[x0, x1], [y0, y1]];
    let [from, to] = sides[1 - k];
    let has = |lines: &Lines, at: f64| {
        places_along(to - from).into_iter().all(|t| {
            let along = from + (to - from) * t;
            lines.has(if k == 0 { [at, along] } else { [along, at] })
        })
    };
    let is_drawn = |e: &Edge| {
        let full = has(&shown.seen, e.at);
        let left_out = bare && e.inside;
        (full || e.seen != Some(true))
            && (full || left_out || e.hidden != Some(true) || has(&shown.hidden, e.at))
    };
    let lies = |(a, b): &Line, m: usize, at: f64| near(a[m], at, NEAR) && near(b[m], at, NEAR);
    let on_a_side = |l: &Line| (0..2).any(|m| sides[m].iter().any(|at| lies(l, m, *at)));
    let explained = |lines: &Lines, is: fn(&Edge) -> bool| {
        let by_edge = |l: &Line| edges.iter().any(|e| is(e) && lies(l, k, e.at));
        lines.arcs.is_empty() && lines.lines.iter().all(|l| on_a_side(l) || by_edge(l))
    };
    edges.iter().all(is_drawn)
        && explained(&shown.seen, |e| e.seen.is_some())
        && explained(&shown.hidden, |e| e.hidden.is_some())
}

/// Whether this is the plan of a straight part, which this file judges.
pub fn is_straight(plan: &Plan) -> bool {
    plane_of(&plan.steps).is_some()
}

/// Whether this is the plan of a straight part, and each view is drawn as the part is seen in the projection of the plan.
pub fn is_as_drawn(plan: &Plan) -> bool {
    let sheet = &plan.sheet;
    let name = plane_of(&plan.steps);
    let Some(axis) = (0..3).find(|axis| name == Some(plane(*axis).0)) else {
        return false;
    };
    let along = |v: &Shown| toward(v.view().role).0 == axis;
    let Some(face) = sheet.views.iter().find(|v| along(v)) else {
        return false;
    };
    let bare = bare(sheet);
    sheet.views.iter().enumerate().all(|(i, v)| {
        if along(v) {
            return !has_hidden(sheet, i);
        }
        if sheet.section.is_some_and(|s| s.view == i) {
            // Cut along its axis, a turned part looks the same from both sides. Of another one a section shows either half.
            return sheet.side == Some(i);
        }
        let k = usize::from(runs(v.view().role)[0].0 == axis);
        expected(v, k, face).is_some_and(|edges| fits(v, k, &edges, bare))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    fn sketch(plane: &str) -> Step {
        ("sketch.create".into(), json!({"plane": plane}))
    }

    fn solid(command: &str, args: Value) -> Step {
        (command.into(), args)
    }

    /// An outline that is drawn out along Z.
    fn body() -> Vec<Step> {
        let circle = ("sketch.circle.center".into(), json!({}));
        let new = json!({"operation": "new", "distance": "10 mm"});
        vec![sketch("XY"), circle, solid("solid.extrude", new)]
    }

    #[test]
    fn only_what_goes_right_through_one_way_is_straight() {
        let with = |more: [Step; 2]| plane_of(&[body(), more.to_vec()].concat()).is_some();
        let through = json!({"operation": "cut", "through_all": true});
        assert_eq!(plane_of(&body()), Some("XY"));
        assert!(with([
            sketch("XY"),
            solid("solid.extrude", through.clone())
        ]));
        // Across, with a floor, a boss, a second outline that the first is cut down to, a groove around it.
        assert!(!with([sketch("XZ"), solid("solid.extrude", through)]));
        for other in [
            json!({"operation": "cut", "distance": "4 mm"}),
            json!({"operation": "join", "distance": "4 mm"}),
            json!({"operation": "intersect", "distance": "4 mm"}),
        ] {
            assert!(!with([sketch("XY"), solid("solid.extrude", other)]));
        }
        assert!(!with([sketch("XY"), solid("solid.revolve", json!({}))]));
        assert!(plane_of(&[]).is_none());
    }

    /// A view of 90 x 60 points with one edge, hidden from this side only, 30 points from its left.
    #[test]
    fn a_view_has_the_line_of_each_edge_and_no_other() {
        let is = |seen: &[i64], hidden: &[i64], bare: bool| {
            let at = |all: &[i64]| -> Vec<[i64; 4]> {
                let all = all.iter().map(|x| x * 100);
                all.map(|x| [x, 0, x, 6000]).collect()
            };
            let view = json!({"side": 0, "bounds": [0.0, 0.0, 90.0, 60.0], "seen": [at(seen), []],
                "hidden": [at(hidden), []], "middles": [[], []]});
            let shown: Shown = serde_json::from_value(view).unwrap();
            let edge = Edge {
                at: 30.0,
                seen: None,
                hidden: Some(true),
                inside: false,
            };
            fits(&shown, 0, &[edge], bare)
        };
        assert!(is(&[0, 90], &[30], false));
        assert!(!is(&[0, 90], &[], true));
        assert!(!is(&[0, 90], &[30, 50], false));
        assert!(!is(&[0, 50, 90], &[30], false));
        assert!(!is(&[0, 30, 90], &[], false));
    }
}
