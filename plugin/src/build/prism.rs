//! Plates, brackets and stepped blocks: each outline that is no plain rectangle, extruded as far as the part
//! goes and cut down by the next one, then the holes and windows.
//! Provenance: original code, the same rules as tools/roundtrip/rebuild.py of this repository.

use super::all_through::floor_against;
use super::angles::Angles;
use super::chamfers::Chamfers;
use super::corners::{Side, outline, spot};
use super::cut::cut;
use super::divided::undivided;
use super::ends::no_open_side;
use super::explain::{Floor, explained, hidden_too, on_floor, shown};
use super::floors::{depth_of, fits, taken_through};
use super::follows::follow;
use super::look_thread::threaded;
use super::lost::no_shared_middle;
use super::num::Num;
use super::outer::{Loop, outer_loops};
use super::page::{Group, P, View};
use super::places::{Round, Solver};
use super::sheet::Section;
use super::side_holes::SideHole;
use super::sides::{READ, roles, runs, toward};
use super::steps::{Cut, How, Script};
use super::unseen::{has_step, not_cut};
use super::walls::through;
use super::windows::{stands_up, windows_of};
use super::{Depth, Draft, Given, Res, open_windows, stop};
use std::collections::BTreeSet;

pub struct Prism<'a> {
    pub solver: Solver<'a>,
    pub loops: Vec<Loop>,
    /// The number of the view that is a section.
    pub hatched: Option<usize>,
    /// How thick the part is towards the eye, when it has one view only.
    pub(super) thick: Option<&'a Given>,
}

/// A hole or some equal ones, all from one side.
pub struct Hole {
    pub given: usize,
    pub cut: Cut,
    pub circles: Vec<Side>,
}

/// `groups`: all lines of the page. `hatched`: the number of the view that is a section. `thick`: what the person said about a
/// part with one view.
pub fn prism<'a>(
    (views, groups): (&'a mut [View], &[Group]),
    (sizes, side, angles): (&'a [Given], &[SideHole], &Angles),
    first: bool,
    hatched: Option<usize>,
    chamfers: &Chamfers,
    thick: Option<&'a Given>,
) -> Res<(Draft, Option<Section>)> {
    let front = roles(views, first)?;
    let (divided, views) = (undivided(views, groups), &*views);
    // A section alone says that something is cut there, and no view shows what.
    if views.len() < 2 && (thick.is_none() || hatched.is_some()) {
        return Err(stop("only one view", ""));
    }
    let mut solver = Solver::new(views, sizes)?;
    let edges = chamfers.edges.iter();
    edges.for_each(|c| c.step(&mut solver, &[0, 1]));
    let (mut rounds, mut open) = (Vec::new(), Vec::new());
    for v in 0..views.len() {
        let (sized, others) = solver.round_sizes(v)?;
        rounds.push(sized);
        open.extend(others.into_iter().map(|arc| (v, arc)));
    }
    solver.hidden_rounds()?;
    super::side_drill::mark_used(&mut solver, side);
    solver.all_used()?;
    for (v, all) in rounds.iter().enumerate() {
        for round in all.iter().filter(|r| !r.arc.whole()) {
            solver.touch(v, round);
        }
        solver.slot_tips(v);
    }
    solver.solve()?;
    let bent = solver.bent(open, &mut rounds)?;
    let loops = outer_loops(views)?;
    let follows = follow(&mut solver, &loops)?;
    no_shared_middle(&solver, side)?;
    // Two posts seen from two sides look like four: only a view of the third direction says which places
    // belong together.
    let ways = |plain: bool| {
        let some = (0..views.len()).filter(|v| plain || !loops[*v].is_box());
        let ways: BTreeSet<usize> = some.map(|v| toward(views[v].role).0).collect();
        ways.len()
    };
    if ways(false) > 1 && ways(true) < 3 {
        return Err(stop(
            "two outlines, and no third view that says what belongs together",
            "",
        ));
    }
    if thick.is_none() {
        no_open_side(&solver, &loops)?;
    }
    let part = Prism {
        solver,
        loops,
        hatched,
        thick,
    };
    let mut script = Script::new(sizes);
    let mut stepped = false;
    // The front view first: it makes the body, and the others cut it down.
    let others = (0..views.len()).filter(|v| *v != front);
    for v in std::iter::once(front).chain(others) {
        if v != front && part.loops[v].is_box() {
            continue;
        }
        let sides = outline(&part.solver, v, &part.loops[v], &rounds[v])?;
        let how = if v == front { How::New } else { How::Keep };
        let cut = Cut::Between(part.reach(v)?);
        let name = format!("outline of {}", views[v].called());
        script.extrude(views[v].role, &sides, &cut, how, &name);
        stepped |= v != front;
    }
    let boxed = part.loops[front].is_box();
    let kind = if stepped || !boxed && views.iter().all(|v| v.arcs.is_empty()) {
        "stepped block"
    } else {
        "plate"
    };
    let mut draft = Draft::new(kind);
    (draft.assumed, draft.not) = follows;
    draft.assumed.extend(bent.into_iter().chain(divided));
    part.told(&mut draft, front, stepped)?;
    let (mut floors, mut open) = (Vec::new(), Vec::new());
    let faces = part.behind(&rounds, &mut floors, &mut script, &mut draft)?;
    let mut in_section = Vec::new();
    for v in 0..views.len() {
        let out = (&mut floors, &mut script, &mut draft);
        let (plain, bitten) = part.bites(v, &rounds[v], out)?;
        let mut windows = windows_of(&plain, &part.loops[v])?;
        // The plan of a rib is a closed loop as well, and the outlines have made it already.
        let step = |l: &_| shown(&part.solver, &part.loops, v, l);
        windows.retain(|w| {
            let plain = w.arcs.is_empty() && w.lines.iter().all(step);
            !(plain && stands_up(&part.solver, &part.loops, v, w))
        });
        let mut used = [part.loops[v].arcs(), bitten].concat();
        used.extend(windows.iter().flat_map(|w| w.arcs.iter().map(|a| a.id)));
        let mut lines: Vec<_> = windows.iter().flat_map(|w| w.lines.clone()).collect();
        // The edge of the face that a boss stands on goes on over the boss.
        let edge = |l: &&(P, P)| faces.iter().any(|f| on_floor(&part.solver, f, v, l));
        lines.extend(views[v].lines.iter().filter(edge));
        if hatched == Some(v) {
            in_section = lines; // the floors of the holes are not known yet
        } else {
            explained(&part.solver, &part.loops, v, &lines)?;
        }
        let inside = rounds[v].iter().filter(|r| !used.contains(&r.arc.id));
        for hole in part.holes(v, inside, &mut floors, &mut draft)? {
            part.drill_on(views[v].role, hole, &mut script, &mut draft);
        }
        for (n, w) in windows.iter().enumerate() {
            let told = open_windows::through(&part, v, n, &windows)?;
            draft.assumed.extend(told);
            let sides = outline(&part.solver, v, &w.outline, &rounds[v])?;
            let what = if w.arcs.is_empty() { "window" } else { "slot" };
            let name = format!("{what} {} in {}", open.len() + 1, views[v].called());
            let through = Cut::Through(part.reach(v)?);
            script.extrude(views[v].role, &sides, &through, How::Cut, &name);
            draft.will.push(format!("{name}, through"));
            open.push((v, w.outline.corners().iter().map(|c| c.at).collect()));
        }
    }
    part.drill_side(side, &mut script, &mut draft)?;
    part.mouths(chamfers, &rounds, &mut script, &mut draft)?;
    let mut section = None;
    floors.extend(faces);
    if let Some(v) = hatched {
        let (lines, at) = cut(&part.solver, &part.loops, v, &floors)?;
        in_section.extend(lines);
        explained(&part.solver, &part.loops, v, &in_section)?;
        section = at;
        not_cut(&part.solver, groups, (v, at), &draft.taken())?;
    }
    let threads = threaded(views, sizes);
    hidden_too(&part.solver, &part.loops, &floors, &open, &threads, side)?;
    part.solver.all_reached()?;
    angles.agree_with(&part.solver, views, sizes, &mut draft)?;
    draft.tolerated = script.tolerated.into_iter().collect();
    part.solver.name_lengths(&mut draft, false);
    draft.steps = script.steps;
    Ok((draft, section))
}

impl Prism<'_> {
    /// From where to where the part goes along the way that a view looks, on that axis.
    pub fn reach(&self, view: usize) -> Res<[Num; 2]> {
        let views = self.solver.views;
        let axis = toward(views[view].role).0;
        if let Some(thick) = self.thick {
            return Ok([Num::zero(), thick.num()]);
        }
        for (i, w) in views.iter().enumerate() {
            for k in 0..2 {
                if runs(w.role)[k].0 != axis {
                    continue;
                }
                let ends = if k == 0 { [w.x0, w.x1] } else { [w.y0, w.y1] };
                let (_, a) = self.solver.place(i, k, ends[0])?;
                let (_, b) = self.solver.place(i, k, ends[1])?;
                return Ok(if a.value < b.value { [a, b] } else { [b, a] });
            }
        }
        Err(stop("a direction that no view shows", views[view].called()))
    }

    /// Says what the body is, and gives the sizes that go from end to end their names.
    fn told(&self, draft: &mut Draft, front: usize, stepped: bool) -> Res<()> {
        let views = self.solver.views;
        let mut spans = Vec::new();
        let names = ["total_width", "total_height", "total_depth"];
        for (axis, name) in READ.into_iter().zip(names) {
            let ends = match views.iter().position(|v| toward(v.role).0 == axis) {
                Some(v) => self.reach(v)?,
                None => {
                    let v = &views[front];
                    let k = usize::from(runs(v.role)[0].0 != axis);
                    let ends = [[v.x0, v.x1], [v.y1, v.y0]][k];
                    let [a, b] = ends.map(|e| self.solver.place(front, k, e));
                    [a?.1, b?.1]
                }
            };
            let span = ends[1].sub(&ends[0]);
            if let Some(size) = span.only() {
                draft.roles.entry(size).or_insert_with(|| name.into());
            }
            spans.push(span.text());
        }
        let how = if stepped {
            ", cut to the outlines of the other views"
        } else {
            ""
        };
        draft.will.push(format!(
            "a {} of {} (left to right, up, front to back), from the outline of the front view{how}",
            draft.kind,
            spans.join(" x "),
        ));
        Ok(())
    }

    /// The holes of a view, equal ones together.
    fn holes<'r>(
        &self,
        view: usize,
        rounds: impl Iterator<Item = &'r Round>,
        floors: &mut Vec<Floor>,
        draft: &mut Draft,
    ) -> Res<Vec<Hole>> {
        let mut out: Vec<Hole> = Vec::new();
        for round in rounds {
            if !round.arc.whole() {
                return Err(stop(
                    "a round inside of a view that is no hole and no slot",
                    self.solver.views[view].called(),
                ));
            }
            let cut = self.bore(view, round, floors, draft)?;
            let circle = Side::Circle(
                spot(&self.solver, view, round.arc.centre)?,
                round.radius.clone(),
            );
            let same = |h: &&mut Hole| h.given == round.given && h.cut == cut;
            match out.iter_mut().find(same) {
                Some(h) => h.circles.push(circle),
                None => out.push(Hole {
                    given: round.given,
                    cut,
                    circles: vec![circle],
                }),
            }
        }
        Ok(out)
    }

    pub(super) fn drill_on(
        &self,
        role: super::page::Role,
        hole: Hole,
        script: &mut Script,
        draft: &mut Draft,
    ) {
        let given = &self.solver.sizes[hole.given];
        let n = draft.next_hole();
        draft.drilled.insert(given.size);
        let mut what = match hole.circles.len() {
            1 => format!("hole {n}"),
            many => format!("hole {n} ({many} times)"),
        };
        let mut name = format!("hole {n}");
        let mut plain = format!("hole_{n}_{}", given.what());
        if let Some(tap) = &given.tap {
            what += &format!(" for the thread {}, drilled", tap.name);
            name += &format!(
                ", thread {}",
                tap.name.replace('/', "_").trim_start_matches('#')
            );
            plain = tap.role();
        } else if given.wider {
            what += ", the wide end of a counterbore";
        }
        script.extrude(role, &hole.circles, &hole.cut, How::Cut, &name);
        let deep = match &hole.cut {
            Cut::Blind { depth, .. } => Some(depth),
            _ => None,
        };
        let shown = match (&given.depth, self.hatched) {
            (Some(_), _) => "",
            (None, Some(_)) => ", as the section shows it",
            (None, None) => ", as the hidden lines show it",
        };
        let far = deep.map_or("through".into(), |d| format!("{} deep{shown}", d.text()));
        draft.will.push(format!("{what}: {}, {far}", given.name()));
        draft.roles.entry(given.size).or_insert(plain);
        if let Some(size) = deep.and_then(Num::only) {
            let name = format!("hole_{n}_depth");
            draft.roles.entry(size).or_insert(name);
        }
    }

    pub fn known_words(&self, given: &Given) -> Res<()> {
        let Some(other) = &given.other else {
            return Ok(());
        };
        let rule = "a word beside a hole that the builder does not know";
        let about = format!("\"{other}\" beside {}", given.name());
        Err(stop(rule, &about))
    }

    /// From where to where a hole goes.
    fn bore(
        &self,
        view: usize,
        round: &Round,
        floors: &mut Vec<Floor>,
        draft: &mut Draft,
    ) -> Res<Cut> {
        let given = &self.solver.sizes[round.given];
        let is_through = given.through;
        let said = given.depth.as_ref().map(Depth::num);
        let depth = said.or_else(|| {
            let section = self.hatched.filter(|s| !is_through && *s != view)?;
            depth_of(&self.solver, &self.loops, section, view, round.given)
        });
        if given.noted && depth.is_some() {
            draft.takes(false, floor_against(given, "the section"));
        }
        self.known_words(given)?;
        let is_cut = self.thick.is_some_and(|t| t.through);
        if !is_through && !is_cut && depth.is_none() {
            let told = match self.thick {
                Some(_) => taken_through(given),
                None => through(&self.solver, &self.loops, self.hatched, view, round)?,
            };
            // On the only view two circles about one middle are a step: both cannot go through, whatever a note says.
            let step = self.thick.is_some() && has_step(&self.solver.views[view], round, given);
            draft.takes(given.noted && !step, told);
        }
        self.has_inner(view, round)?;
        if is_through && given.depth.is_some() {
            return Err(stop("a hole that is THRU and has a depth", &given.name()));
        }
        let [low, high] = self.reach(view)?;
        let [top, end] = self.face(view, round)?;
        let Some(depth) = depth else {
            return Ok(Cut::Through([low, high]));
        };
        let sign = toward(self.solver.views[view].role).1;
        let far = if sign > 0.0 { &low } else { &high };
        let room = top.sub(far).times(sign);
        draft
            .assumed
            .extend(fits(given, [&depth, &room], self.thick.is_some())?);
        self.as_deep_as_drawn(view, round, [depth.value, room.value])?;
        let floor = top.sub(&depth.times(sign));
        floors.push(Floor {
            view,
            share: (floor.value - low.value) / (high.value - low.value),
        });
        Ok(Cut::Blind {
            top,
            depth,
            sign,
            end,
        })
    }
}
