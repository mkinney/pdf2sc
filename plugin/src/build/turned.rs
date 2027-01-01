//! Turned parts: the half of the side view above its middle, turned once around, without the hollows of a hatched section.
//! Provenance: original code, the same rules as tools/roundtrip/rebuild.py of this repository.

use super::all_through::floor_against;
use super::angles::{Angles, apart_round};
use super::chamfers::Edge;
use super::corners::{Side, Spot};
use super::diameters::Diameters;
use super::drill_points::{floors, pointed};
use super::follows::on_a_turned_part;
use super::letters::LETTERS;
use super::lost::{no_flat_cone, no_short_edge, stops};
use super::num::Num;
use super::page::{Group, Line, Role, TOUCH, View, dist, near};
use super::places::Solver;
use super::steps::{How, Script};
use super::unseen::{drawn_there, unseen_bore};
use super::which_end::seen_from;
use super::{Draft, Given, Res, stop};

/// An end view without the marks of a section line, which stand outside of its circle but may touch it, and how many these are.
pub fn without_marks(v: View) -> (View, usize) {
    let widest = v.arcs.iter().max_by(|a, b| a.radius.total_cmp(&b.radius));
    let Some(c) = widest.filter(|c| c.whole()).copied() else {
        return (v, 0);
    };
    let beyond = |p: [f64; 2]| {
        (p[1] - c.centre[1]).abs() > c.radius - 0.5 && (p[0] - c.centre[0]).abs() < c.radius
    };
    let outside = |(a, b): &Line| {
        beyond(*a) && beyond(*b) && beyond([(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0])
    };
    if v.lines.is_empty() || !v.lines.iter().all(outside) {
        return (v, 0);
    }
    let mut clean = View::new(Vec::new(), &v.arcs);
    (clean.dashed, clean.middles, clean.axes) = (v.dashed, v.middles, v.axes);
    clean.dashed_arcs = v.dashed_arcs;
    (clean, v.lines.len())
}

/// The number of the view of a turned part from its side: no arcs in it, and nothing but circles about one
/// middle in the others.
pub fn turned_view(views: &[View]) -> Option<usize> {
    let mut flat = (0..views.len()).filter(|i| views[*i].arcs.is_empty());
    let side = flat.next().filter(|_| views.len() <= 3)?;
    if flat.next().is_some() {
        return None;
    }
    let middle = |v: &View| (v.y0 + v.y1) / 2.0;
    let round = |v: &View| {
        v.lines.is_empty()
            && v.arcs
                .iter()
                .all(|c| c.whole() && dist(c.centre, v.arcs[0].centre) < 0.6)
            && near(middle(v), middle(&views[side]), 1.0)
    };
    let mut ends = (0..views.len()).filter(|i| *i != side);
    ends.all(|i| round(&views[i])).then_some(side)
}

/// The side view of a turned part is the front view, and the others show its ends. `first`: in first-angle projection.
pub fn turned_roles(views: &mut [View], side: usize, first: bool) {
    let middle = views[side].x0;
    for (k, v) in views.iter_mut().enumerate() {
        v.role = match (k == side, (v.x1 < middle) != first) {
            (true, _) => Role::Front,
            (_, true) => Role::Left,
            (_, false) => Role::Right,
        };
    }
}

/// Whether a line goes aslant as hatching does. The places of a file can be rounded, to about 0.12 of a point.
pub fn aslant((a, b): &Line) -> bool {
    near((a[0] - b[0]).abs(), (a[1] - b[1]).abs(), 0.25)
}

/// How many slanted lines of a section does this view have? Those of letters are none (letters.rs).
pub fn hatching(groups: &[Group], side: &View) -> usize {
    let slanted = |(a, b): &Line| {
        aslant(&(*a, *b))
            && dist(*a, *b) > 0.7
            && side.holds(a)
            && side.holds(b)
            && !side.lines.contains(&(*a, *b))
    };
    let whole = groups.iter().filter(|g| !g.dash && g.width != LETTERS);
    let lines = whole.flat_map(|g| &g.lines);
    lines.filter(|l| slanted(l)).count()
}

/// The diameters of a profile in words, from left to right.
fn diameters(profile: &[Spot]) -> String {
    let mut wide: Vec<String> = Vec::new();
    for [_, r] in profile.iter().filter(|p| p[1].value > 0.0) {
        let text = r.times(2.0).text();
        if wide.last() != Some(&text) {
            wide.push(text);
        }
    }
    match wide.as_slice() {
        [one] => format!("with the diameter {one}"),
        _ => format!("with the diameters {} from left to right", wide.join(", ")),
    }
}

/// Straight sides from place to place, without those that have no length, and one side for two that go on
/// in the same direction.
fn polygon(places: Vec<[Num; 2]>) -> Vec<Side> {
    let same = |a: &[Num; 2], b: &[Num; 2]| {
        (a[0].value - b[0].value).abs() < 1e-6 && (a[1].value - b[1].value).abs() < 1e-6
    };
    let mut all: Vec<[Num; 2]> = Vec::new();
    for p in places {
        if all.last().is_some_and(|q| same(q, &p)) {
            continue;
        }
        let on = |k: usize, n: &[[Num; 2]]| n[0][k] == n[1][k] && n[1][k] == p[k];
        if all.len() > 1 && (0..2).any(|k| on(k, &all[all.len() - 2..])) {
            all.pop();
        }
        all.push(p);
    }
    if all.len() > 1 && same(&all[0], &all[all.len() - 1]) {
        all.pop();
    }
    let next = |i: usize| all[(i + 1) % all.len()].clone();
    (0..all.len())
        .map(|i| Side::Line(all[i].clone(), next(i)))
        .collect()
}

/// Whether a bore with this diameter ends so far from an end of the part where it is open. The part goes by the lengths of
/// the drawing, and a depth only says one of them once more. `ends`: where the part begins and ends.
fn is_so_deep(bore: &[Vec<[Num; 2]>], ends: [f64; 2], wide: f64, depth: f64) -> bool {
    let is = |p: &&[Num; 2]| (p[1].value * 2.0 - wide).abs() < 1e-6;
    let near_depth = |end: f64, floor: Option<&[Num; 2]>| {
        floor.is_some_and(|p| ((p[0].value - end).abs() - depth).abs() < 1e-6)
    };
    // The first piece with this diameter, as it is seen from that end.
    bore.iter().any(|places| {
        let opens =
            |p: Option<&[Num; 2]>, end: f64| p.is_some_and(|p| (p[0].value - end).abs() < 1e-6);
        let from_left = places.iter().skip_while(|p| !is(p)).take_while(is).last();
        let from_right = places
            .iter()
            .rev()
            .skip_while(|p| !is(p))
            .take_while(is)
            .last();
        opens(places.first(), ends[0]) && near_depth(ends[0], from_left)
            || opens(places.last(), ends[1]) && near_depth(ends[1], from_right)
    })
}

/// `at`: which of the views is the one from the side. Alone, without a view of an end, its dashed lines could be anything.
/// `chamfers`: the edges that a note is for.
pub fn turned(
    groups: &[Group],
    all_views: &[View],
    at: usize,
    sizes: &[Given],
    (chamfers, angles): (&[Edge], &Angles),
) -> Res<Draft> {
    let (side, alone) = (&all_views[at], all_views.len() == 1);
    let middle = (side.y0 + side.y1) / 2.0;
    no_short_edge(side)?;
    let views = std::slice::from_ref(side);
    let mut solver = Solver::new(views, sizes)?;
    chamfers.iter().for_each(|c| c.step(&mut solver, &[0]));
    floors(&mut solver, sizes);
    solver.solve()?;
    let not = on_a_turned_part(&solver)?;
    let known = Diameters::new(groups, all_views, at, sizes)?;
    // The true radius of a side at a true place: only its two ends have a size, a cone runs straight between.
    let along = |a: [f64; 2], b: [f64; 2], place: &Num| -> Res<Num> {
        let level = near(a[1], b[1], TOUCH);
        let radius = |p: [f64; 2], q: [f64; 2]| {
            let at = [p[0], q[0]];
            let exact = near(a[1], b[1], 0.05);
            known.radius(middle - p[1], &at[..if level { 2 } else { 1 }], exact)
        };
        let is = |c: &&Edge| {
            let same = |p: [f64; 2], q: [f64; 2]| dist(p, a) < 0.1 && dist(q, b) < 0.1;
            same(c.line.0, c.line.1) || same(c.line.1, c.line.0)
        };
        let (r, s) = match (radius(a, b), radius(b, a), chamfers.iter().find(is)) {
            // Up is where the page's y is small.
            (Ok(r), Err(_), Some(c)) => {
                let s = r.add(&c.leg.times(if b[1] < a[1] { 1.0 } else { -1.0 }));
                (r, s)
            }
            (Err(_), Ok(s), Some(c)) => {
                let r = s.add(&c.leg.times(if a[1] < b[1] { 1.0 } else { -1.0 }));
                (r, s)
            }
            (r, s, _) => (r?, s?),
        };
        let (_, x) = solver.place(0, 0, a[0])?;
        let (_, y) = solver.place(0, 0, b[0])?;
        if r == s {
            no_flat_cone(side, a, b)?;
        }
        if r == s || *place == x {
            return Ok(r);
        }
        if *place == y {
            return Ok(s);
        }
        let share = place.sub(&x).div(&y.sub(&x));
        Ok(r.add(&s.sub(&r).mul(&share)))
    };
    let hatch = hatching(groups, side) > 0;
    // Without a section the dashed lines are the walls of a bore, when a view of an end shows that all is round.
    let dashed: &[Line] = if hatch || alone { &[] } else { &side.dashed };
    let lines = || side.lines.iter().chain(dashed);
    let upper: Vec<Line> = lines()
        .filter(|(a, b)| a[1].min(b[1]) < middle - 0.5 && a[1].max(b[1]) < middle + 0.5)
        .map(|&(a, b)| {
            if (a[0], a[1]) <= (b[0], b[1]) {
                (a, b)
            } else {
                (b, a)
            }
        })
        .collect();
    let stops = stops(side, dashed)?;
    let mut outer: Vec<[Num; 2]> = Vec::new();
    let mut bore: Vec<Vec<[Num; 2]>> = Vec::new();
    let mut rings: Vec<Vec<[Num; 2]>> = Vec::new();
    let mut ends_open = [false, false];
    let mut edges = Vec::new();
    for (n, pair) in stops.windows(2).enumerate() {
        let (low, high) = (pair[0], pair[1]);
        let at = (low + high) / 2.0;
        let mut rims: Vec<(f64, Line)> = upper
            .iter()
            .filter(|(a, b)| a[0] < at && at < b[0])
            .map(|&(a, b)| {
                let y = a[1] + (b[1] - a[1]) * (at - a[0]) / (b[0] - a[0]);
                (middle - y, (a, b))
            })
            .collect();
        rims.sort_by(|a, b| a.0.total_cmp(&b.0));
        if rims.is_empty() {
            return Err(stop("a turned part with a gap in its outline", ""));
        }
        let all: Vec<f64> = rims.iter().map(|r| r.0).collect();
        rims.retain(|r| !known.is_outside(r.0, &all));
        let hidden = |r: &(f64, Line)| {
            let same = |d: &Line| *d == r.1 || (d.1, d.0) == r.1;
            dashed.iter().any(same)
        };
        let inner = rims.len() - 1;
        if !hatch && !rims[..inner].iter().all(hidden) {
            return Err(stop("a hollow without a hatched section", ""));
        }
        let (_, from) = solver.place(0, 0, low)?;
        let (_, to) = solver.place(0, 0, high)?;
        let mut radii = Vec::new();
        for (_, (a, b)) in &rims {
            radii.push([along(*a, *b, &from)?, along(*a, *b, &to)?]);
        }
        let far = radii.iter().map(|[a, b]| (a.value + b.value) / 2.0);
        edges.push(([low, high], far.collect()));
        let Some([first, last]) = radii.pop() else {
            continue;
        };
        outer.extend([[from.clone(), first], [to.clone(), last]]);
        // From the outside to the axis, material and hollow take turns.
        let mut open = false;
        while let Some([a, b]) = radii.pop() {
            let ends = [[from.clone(), a], [to.clone(), b]];
            if let Some([c, d]) = radii.pop() {
                let [first, last] = ends;
                rings.push(vec![[from.clone(), c], first, last, [to.clone(), d]]);
                continue;
            }
            open = true;
            let goes_on = bore
                .last()
                .and_then(|b| b.last())
                .is_some_and(|p| p[0] == from);
            if goes_on && let Some(last) = bore.last_mut() {
                last.extend(ends);
            } else {
                bore.push(ends.into());
            }
        }
        if n == 0 {
            ends_open[0] = open;
        }
        ends_open[1] = open;
    }
    let radii = outer.iter().map(|p| p[1].value);
    let narrowest = radii.fold(f64::INFINITY, f64::min);
    let unseen = unseen_bore(all_views, at, &known, narrowest, hatch)?;
    let (unseen, taken) = unseen.unzip();
    known.all_shown(unseen)?;
    if let (Some(s), Some(first), Some(last)) = (unseen, outer.first(), outer.last()) {
        let wall = |p: &[Num; 2]| [p[0].clone(), s.num().times(0.5)];
        bore.push(vec![wall(first), wall(last)]);
        ends_open = [true, true];
    }
    solver.all_reached()?;
    let through = bore.len() == 1 && ends_open == [true, true];
    if let Some(s) = sizes.iter().find(|s| s.through && !through) {
        let rule = "THRU at a turned part without a bore from end to end";
        return Err(stop(rule, &s.name()));
    }
    let ends = [outer.first(), outer.last()].map(|p| p.map_or(0.0, |p| p[0].value));
    for s in sizes {
        if let Some(d) = s
            .depth
            .as_ref()
            .filter(|d| !is_so_deep(&bore, ends, s.value, d.value))
        {
            let about = format!("{{{}}} at {}", d.size, s.name());
            return Err(stop("a depth that no hole of the part has", &about));
        }
    }
    let radius = |a, b, at: &Num| along(a, b, at).ok();
    let truth = |_, l| apart_round(&solver, middle, &radius, l);
    let compared = angles.agree(views, sizes, &truth)?;
    let mut draft = Draft::new("turned part");
    (draft.not, draft.along) = (not, edges);
    draft.not.extend(compared);
    if let (Some(s), Some(told)) = (unseen, taken.flatten()) {
        draft.takes(s.noted, told);
    }
    // A bore without a depth beside its size, whose floor is drawn.
    let wall = |s: &Given| {
        let half = s.num().times(0.5);
        bore.iter().flatten().any(|p| p[1] == half)
    };
    for s in sizes.iter().filter(|s| s.noted && !through && wall(s)) {
        draft.takes(false, floor_against(s, "the view from the side"));
    }
    draft.drawn = known.drawn();
    let at_end = unseen.and_then(|s| Some((s.size, drawn_there(all_views, at, s)?, true)));
    draft.drawn.extend(at_end);
    draft.ends = seen_from(&outer, &bore, ends_open);
    pointed(&mut bore, ends, sizes, &mut draft);
    let mut script = Script::new(sizes);
    let closed = |mut places: Vec<[Num; 2]>| {
        if let (Some(first), Some(last)) = (places.first().cloned(), places.last().cloned()) {
            places.insert(0, [first[0].clone(), Num::zero()]);
            places.push([last[0].clone(), Num::zero()]);
        }
        polygon(places)
    };
    let span = outer
        .last()
        .zip(outer.first())
        .map(|(b, a)| b[0].sub(&a[0]))
        .unwrap_or_else(Num::zero);
    if let Some(size) = span.only() {
        draft.roles.insert(size, "total_length".into());
    }
    draft.will.push(format!(
        "a turned part {} long, from the outline of the side view turned around its middle, {}",
        span.text(),
        diameters(&outer)
    ));
    script.revolve(&closed(outer), How::New, "outline");
    let bores = bore.len();
    for (n, places) in bore.into_iter().enumerate() {
        let name = if bores == 1 {
            "bore".into()
        } else {
            format!("bore {}", n + 1)
        };
        let how = if through { " from end to end" } else { "" };
        let tap = sizes.iter().find(|s| {
            let is = |p: &[Num; 2]| p[1] == s.num().times(0.5);
            s.tap.is_some() && places.iter().any(is)
        });
        let tap = tap.and_then(|s| Some((s, s.tap.as_ref()?)));
        let thread = tap.map_or(String::new(), |(s, t)| {
            draft.roles.insert(s.size, t.role());
            format!(", {} drilled for the thread {}", s.name(), t.name)
        });
        draft
            .will
            .push(format!("a {name}{how}, {}{thread}", diameters(&places)));
        script.revolve(&closed(places), How::Cut, &name);
    }
    for (n, places) in rings.into_iter().enumerate() {
        let name = format!("inner groove {}", n + 1);
        draft
            .will
            .push(format!("an {name}, {}", diameters(&places)));
        script.revolve(&polygon(places), How::Cut, &name);
    }
    draft.tolerated = script.tolerated.into_iter().collect();
    draft.steps = script.steps;
    solver.name_lengths(&mut draft, true);
    Ok(draft)
}
