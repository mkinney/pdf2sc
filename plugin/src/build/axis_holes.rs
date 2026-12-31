//! Holes beside the axis of a turned part (#201), such as one in its flange: the view of an end shows them as circles beside the
//! middle. The part is turned without them, and then each is cut along the axis. Only a hole that the sheet calls THRU, whose place
//! has its sizes, that cuts no other edge, and whose walls are drawn when it can go through more than one flange; all else stays a
//! question. Equal holes evenly around the axis go by the size of their circle (bolt_circle.rs).
//! Provenance: original code; plane geometry. The rule is docs/decisions/201-axis-holes.md.

use super::angles::Angles;
use super::apart::apart;
use super::bolt_circle::{NOT_EVEN, rings};
use super::chamfers::Edge;
use super::corners::Side;
use super::floors::HOW_MANY;
use super::given::Sizes;
use super::lack::Lack;
use super::num::Num;
use super::page::{Arc, Group, Line, P, TOUCH, View, circle, dist, near};
use super::places::{AGREE, NO_SIZE};
use super::plan::Plan;
use super::profile::Bend;
use super::steps::{Cut, How, Script};
use super::turned::{hatching, turned, turned_view};
use super::unseen::taken;
use super::walls::NO_DEPTH_AT_ALL;
use super::{Draft, Given, Res, Stop, stop};
use crate::file::Kind;

pub const OFF_THE_MIDDLE: &str = "a diameter off the middle of a turned part";
/// Points: a hole that is so near to the height of the axis is drawn at it.
const EVEN: f64 = 0.2;
/// Points: a size is marked so near to the middle of its hole.
const MARK: f64 = 0.4;

/// Whether this circle lies beside the middle of an end view, within its outside.
fn is_beside(c: &Arc, middle: &Arc) -> bool {
    let off = dist(c.centre, middle.centre);
    off > 1.0 && c.whole() && off + c.radius < middle.radius - TOUCH
}

/// The outside of a view that has nothing but whole circles.
pub(super) fn outside(v: &View) -> Option<Arc> {
    let round = v.lines.is_empty() && v.arcs.iter().all(Arc::whole);
    widest(&v.arcs).filter(|_| round)
}

fn widest(arcs: &[Arc]) -> Option<Arc> {
    let all = arcs.iter().copied();
    all.max_by(|a, b| a.radius.total_cmp(&b.radius))
}

/// The circles of the view of an end without the holes beside the axis.
pub fn about_the_axis(arcs: &[Arc]) -> impl Iterator<Item = &Arc> {
    let outside = widest(arcs);
    let beside = move |c: &Arc| outside.is_some_and(|o| is_beside(c, &o));
    arcs.iter().filter(move |c| !beside(c))
}

/// The views without the holes beside the axis, and these holes, each with the number of its view.
pub(super) fn without(views: &[View]) -> (Vec<View>, Vec<(usize, Arc)>) {
    let mut clean = views.to_vec();
    let mut holes = Vec::new();
    for (n, v) in clean.iter_mut().enumerate() {
        let Some(outside) = outside(v) else {
            continue;
        };
        let its = v.arcs.iter().filter(|c| is_beside(c, &outside));
        holes.extend(its.map(|c| (n, *c)));
        v.arcs.retain(|c| !is_beside(c, &outside));
        v.dashed_arcs.retain(|c| !is_beside(c, &outside));
    }
    (clean, holes)
}

/// The number of the view from the side of a turned part. `beside`: only of one with holes beside its axis.
pub fn side_of(views: &[View], beside: bool) -> Res<Option<usize>> {
    if !beside {
        return Ok(turned_view(views));
    }
    let (clean, holes) = without(views);
    let side = turned_view(&clean).filter(|_| !holes.is_empty());
    side.map(Some).ok_or_else(|| stop(OFF_THE_MIDDLE, ""))
}

/// Whether a diameter is that of a circle beside the middle of a view, or of a hole across the axis: the side view is not where it is measured.
pub fn is_at_a_hole(views: &[View], s: &Given) -> bool {
    let across = views.iter().filter(|v| !v.lines.is_empty());
    let across = across.flat_map(|v| v.arcs.iter().filter(|a| a.whole()));
    let mut all = across
        .copied()
        .chain(without(views).1.into_iter().map(|(_, a)| a));
    circle(&s.points).is_some_and(|(c, r)| all.any(|a| is_at(&a, c, r)))
}

pub(super) fn is_at(hole: &Arc, centre: P, radius: f64) -> bool {
    dist(hole.centre, centre) < TOUCH && near(hole.radius, radius, TOUCH)
}

/// The part as it was built before, or when there is none the one with holes beside its axis, or with cuts across it. The question is the one of the first
/// way, unless another one knows what can be measured, or that a hole can go through one flange or through more.
pub fn either(sizes: &Sizes, made: impl Fn(Sizes) -> Res<Plan>) -> Res<Plan> {
    let first = match made(sizes.clone()) {
        Err(why) => why,
        plan => return plan,
    };
    let can = |s: &Stop| !matches!(s.lack.as_deref(), None | Some(Lack::Not(_)));
    let known = |s: &Stop| can(s) || s.rule == HOW_MANY || s.rule == NOT_EVEN;
    // What is taken without asking anybody goes before a round, which needs a yes.
    let by_itself = can(&first) && !matches!(first.lack.as_deref(), Some(Lack::Round(..)));
    let mut beside = sizes.clone();
    beside.beside_axis = true;
    let second = match made(beside) {
        Err(why) => why,
        plan => return plan,
    };
    let mut across = sizes.clone();
    across.across = true;
    match made(across) {
        Err(_) if known(&second) && !by_itself => Err(second),
        Err(third) if can(&third) && !by_itself => Err(third),
        Err(_) => Err(first),
        plan => plan,
    }
}

struct Hole {
    arc: Arc,
    /// How far it is from the axis on the paper: to the right, and up.
    at: [Num; 2],
    /// Its two walls in the view from the side, as far as they are drawn there.
    walls: [Vec<Line>; 2],
}

/// The holes of one size: one, or some around the axis (bolt_circle.rs).
struct Holes {
    view: usize,
    given: Given,
    all: Vec<Hole>,
    /// The circle through their middles.
    circle: Option<Given>,
}

impl Holes {
    /// From where to where along the axis there is material where they are.
    fn pieces(&self, along: &[([f64; 2], Vec<f64>)]) -> Vec<[f64; 2]> {
        let off = |h: &Hole| h.at[0].value.hypot(h.at[1].value);
        let off = self.all.first().map_or(0.0, off);
        let is_solid = |edges: &[f64]| edges.iter().filter(|r| **r > off).count() % 2 == 1;
        let solid = along.iter().filter(|(_, edges)| is_solid(edges));
        solid.map(|p| p.0).collect()
    }

    /// Whether both walls of one of them are drawn in each piece of the material. All have one size, so all are equally deep.
    fn are_shown(&self, pieces: &[[f64; 2]]) -> bool {
        let shown = |h: &Hole, [low, high]: &[f64; 2]| {
            h.walls.iter().all(|wall| {
                let mut its = wall.iter().map(|(a, b)| [a[0].min(b[0]), a[0].max(b[0])]);
                its.any(|w| w[0] < low + TOUCH && w[1] > high - TOUCH)
            })
        };
        self.all.iter().any(|h| pieces.iter().all(|p| shown(h, p)))
    }

    /// The question about how far they go, or what is taken when no word says it. Between two flanges their line leaves the
    /// material and enters it again. `bare`: the sheet has no hidden line.
    fn how_far(&self, along: &[([f64; 2], Vec<f64>)], bare: bool) -> Res<Option<String>> {
        let pieces = self.pieces(along);
        let shown = self.are_shown(&pieces);
        if !shown && pieces.windows(2).any(|p| !near(p[0][1], p[1][0], TOUCH)) {
            return Err(stop(HOW_MANY, &self.given.name()));
        }
        let none = |h: &Hole| h.walls.iter().all(Vec::is_empty);
        match (self.given.through, shown) {
            (true, _) => Ok(None),
            (false, true) => Ok(Some(format!(
                "the hole {} goes through: the drawing does not say it, and the view from the side shows its walls from face to face",
                self.given.name()
            ))),
            _ if bare && self.all.iter().all(none) => Ok(Some(taken(&self.given))),
            _ => Err(stop(NO_DEPTH_AT_ALL, &self.given.name())),
        }
    }
}

/// How far a hole is from the axis along the paper's k: by its size, or nothing when it is drawn at the height of the axis. The
/// sizes that say it are taken out.
fn offset(k: usize, hole: &Arc, axis: P, sizes: &mut Vec<Given>) -> Res<Num> {
    let (from, to) = (axis[k], hole.centre[k]);
    if near(from, to, EVEN) {
        return Ok(Num::zero());
    }
    let says = |s: &mut Given| match (s.kind, &s.points[..]) {
        (Kind::Length, &[p, q]) => {
            let ends = |a: P, b: P| near(a[k], from, MARK) && near(b[k], to, MARK);
            near(p[1 - k], q[1 - k], 0.3) && (ends(p, q) || ends(q, p))
        }
        _ => false,
    };
    let all: Vec<Given> = sizes.extract_if(.., says).collect();
    let Some(first) = all.first() else {
        return Err(stop(NO_SIZE, "the middle of the hole beside the axis"));
    };
    for other in &all {
        let off = first.num().sub(&other.num());
        if off.value.abs() > AGREE {
            return Err(apart(&off));
        }
    }
    // Up is where the page's y is small.
    let up = (to > from) == (k == 0);
    Ok(first.num().times(if up { 1.0 } else { -1.0 }))
}

/// Whether an edge that runs along the part, or aslant, lies as far from the axis as the hole does. An edge across it is cut.
fn meets(side: &View, middle: f64, off: f64, radius: f64) -> bool {
    let is = |(a, b): &Line| {
        let far = [a, b].map(|p| (p[1] - middle).abs());
        let within =
            far[0].max(far[1]) > off - radius - TOUCH && far[0].min(far[1]) < off + radius + TOUCH;
        !near(a[0], b[0], 0.05) && within
    };
    side.lines.iter().chain(&side.dashed).any(is)
}

/// The words beside a hole that is cut: at one alone THRU has to stand there.
fn is_plain(given: &Given, alone: bool) -> Res<()> {
    let plain = given.tap.is_none() && given.other.is_none() && !given.wider;
    let counts = !alone || given.count == 1 && given.through;
    if plain && counts && given.depth.is_none() {
        return Ok(());
    }
    Err(stop(OFF_THE_MIDDLE, &given.name()))
}

/// The same as `turned`, with the holes beside the axis, if there are any.
pub fn turned_with_holes(
    groups: &[Group],
    views: &[View],
    at: usize,
    sizes: &[Given],
    known: (&[Edge], &Angles, &[Bend]),
) -> Res<Draft> {
    let (mut clean, mut found) = without(views);
    let mut rest = sizes.to_vec();
    let middle = (views[at].y0 + views[at].y1) / 2.0;
    let axis = |view: usize, arc: &Arc| outside(&views[view]).map_or(arc.centre, |c| c.centre);
    let is_cut = hatching(groups, &views[at]) > 0;
    // A section shows the walls of a hole that it cuts in full lines.
    let level = |(a, b): &Line, y: f64| near(a[1], y, TOUCH) && near(b[1], y, TOUCH);
    let hole = |view: usize, arc: Arc, place: [Num; 2]| {
        let y = middle + arc.centre[1] - axis(view, &arc)[1];
        let seen = views[at].lines.iter().filter(|_| is_cut);
        let lines: Vec<&Line> = views[at].dashed.iter().chain(seen).collect();
        let walls = [y - arc.radius, y + arc.radius].map(|y| {
            let its = lines.iter().filter(|l| level(l, y));
            its.map(|l| **l).collect()
        });
        Hole {
            arc,
            at: place,
            walls,
        }
    };
    let (mut holes, mut assumed) = (Vec::<Holes>::new(), Vec::new());
    for ring in rings(views, &mut found, &mut rest)? {
        is_plain(&ring.given, false)?;
        assumed.extend(ring.told);
        let all = ring.holes.into_iter();
        holes.push(Holes {
            view: ring.view,
            given: ring.given,
            all: all
                .map(|(arc, place)| hole(ring.view, arc, place))
                .collect(),
            circle: Some(ring.circle),
        });
    }
    for (view, arc) in found {
        let is = |s: &mut Given| {
            let there = circle(&s.points).filter(|_| s.kind == Kind::Diameter);
            there.is_some_and(|(c, r)| is_at(&arc, c, r))
        };
        let its: Vec<Given> = rest.extract_if(.., is).collect();
        let [given] = &its[..] else {
            return Err(stop("a round without a size", ""));
        };
        is_plain(given, true)?;
        let middle = axis(view, &arc);
        let mut along = |k: usize| offset(k, &arc, middle, &mut rest);
        let place = [along(0)?, along(1)?];
        holes.push(Holes {
            view,
            given: given.clone(),
            all: vec![hole(view, arc, place)],
            circle: None,
        });
    }
    let each = || holes.iter().flat_map(|g| g.all.iter().map(move |h| (g, h)));
    let is_wall = |l: &Line| each().any(|(_, h)| h.walls.iter().flatten().any(|w| w == l));
    let side = &mut clean[at];
    side.dashed.retain(|l| !is_wall(l));
    side.lines.retain(|l| !is_cut || !is_wall(l));
    for (n, (g, h)) in each().enumerate() {
        let off = dist(h.arc.centre, axis(g.view, &h.arc));
        let two = |(_, o): (&Holes, &Hole)| {
            dist(o.arc.centre, h.arc.centre) < o.arc.radius + h.arc.radius
        };
        if meets(&clean[at], middle, off, h.arc.radius) || each().take(n).any(two) {
            return Err(stop(OFF_THE_MIDDLE, &g.given.name()));
        }
    }
    let mut script = Script::new(sizes);
    let mut told = Vec::new();
    for (n, g) in holes.iter().enumerate() {
        let name = format!("hole {} beside the axis", n + 1);
        let round = |h: &Hole| Side::Circle(h.at.clone(), g.given.num().times(0.5));
        let rounds: Vec<Side> = g.all.iter().map(round).collect();
        let all = Cut::Through([Num::zero(), Num::zero()]);
        script.extrude(views[g.view].role, &rounds, &all, How::Cut, &name);
        told.push(match &g.circle {
            Some(circle) => format!(
                "a hole {} through, {} times evenly on a circle of {} about the axis",
                g.given.name(),
                rounds.len(),
                circle.name()
            ),
            None => {
                let far = g.all.iter().flat_map(|h| &h.at);
                let far = far.filter(|a| a.value != 0.0);
                let far: Vec<String> = far.map(|a| a.times(a.value.signum()).text()).collect();
                let far = far.join(" and ");
                format!("a hole {} through, {far} beside the axis", g.given.name())
            }
        });
    }
    let mut draft = turned(groups, &clean, at, &rest, known)?;
    let bare = !is_cut && views.iter().all(|v| v.dashed.is_empty());
    // What each size of a hole measures (#154).
    for (n, g) in (1..).zip(&holes) {
        if let Some(told) = g.how_far(&draft.along, bare)? {
            draft.takes(false, told);
        }
        let role = format!("hole_{n}_diameter");
        draft.roles.insert(g.given.size, role);
        if let Some(circle) = &g.circle {
            let role = format!("hole_{n}_bolt_circle");
            draft.roles.insert(circle.size, role);
            continue;
        }
        let far = g.all.iter().flat_map(|h| &h.at);
        let far = far.filter(|a| a.value != 0.0);
        for size in far.filter_map(|a| a.times(a.value.signum()).only()) {
            draft.roles.insert(size, format!("hole_{n}_from_axis"));
        }
    }
    draft.assumed.extend(assumed);
    draft.will.extend(told);
    draft.steps.extend(script.steps);
    draft.tolerated.extend(script.tolerated);
    Ok(draft)
}
