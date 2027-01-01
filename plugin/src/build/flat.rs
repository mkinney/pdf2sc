//! A flat part from one outline of straight edges, its holes, and its thickness, which no view shows: the person has said it
//! on the web page (#31). All places follow from the sizes; the page's points only say which edge a size belongs to.
//! Provenance: original code; the file is that of web/page/flat-file.js of this repository, after docs/format.md.

use super::flat_holes::{Bore, bores, have_room, is_round};
use super::flat_plan::in_the_middle;
use super::floors::taken_through;
use super::given::Sizes;
use super::hole_edges::{Paper, on_a_plate};
use super::lengths::name_flat;
use super::net::{Known, Net, ONE, Tie};
use super::num::Num;
use super::page::{Arc, Group, Line, P, Role, View, bounds, dist, near};
use super::places::AGREE;
use super::sheet::{Marked, Sheet};
use super::sides::toward;
use super::steps::{Cut, How, Script};
use super::{Draft, Given, Res, corners::Side, stop};
use crate::answers::ONE_VIEW;
use crate::file::{Dimension, File, Kind};
use crate::general;
use crate::holds::role;
use serde_json::Value;
use std::sync::LazyLock;

/// What the web page calls the size that no view shows.
pub const THICKNESS: &str = "thickness";
/// Its names, which web/page/thickness.js reads too. A person who adds it by hand gets "plate thickness" as the example there.
/// Another name, such as "web thickness", can mean only a piece of the part.
static NAMES: LazyLock<Vec<String>> = LazyLock::new(|| {
    let names = include_str!("../../../format/thickness-names.json");
    serde_json::from_str(names).unwrap_or_default()
});
/// Such lines are no flat part, however thick somebody says that it is (answers.rs).
pub const NOT_ONE_OUTLINE: &str = "an outline that is not one closed line of straight edges";
/// More corners than the web page reads.
const MOST: usize = 60;
/// How long the longer side of the part is in the record that the built one is compared with, in points of a page.
const SHOWN: f64 = 500.0;

pub struct Flat {
    pub draft: Draft,
    pub sheet: Sheet,
    /// The sizes for reference that a place goes by.
    pub assumed: Vec<String>,
    /// What the person should compare, because the picture shows something else.
    pub over: Vec<String>,
}

pub fn is_thickness(d: &Dimension) -> bool {
    let name = d.name.as_deref().unwrap_or("").trim().to_lowercase();
    d.kind == Kind::Length && d.points.is_empty() && NAMES.contains(&name)
}

/// Whether this size says how thick the part is. One that is only for reference does not count
/// (docs/decisions/188-asked-in-solidcraft.md).
pub fn says_thickness(d: &Dimension) -> bool {
    is_thickness(d) && !matches!(role(d), Some(general::Role::Reference))
}

/// Whether the file is one of a flat part: it says how thick it is, and has the lines of one kind only.
pub fn is_flat(file: &File, groups: &[Group]) -> bool {
    let thick = file.dimensions.iter().filter(|d| says_thickness(d));
    // One that is cut right through can have windows and round corners, which only prism.rs knows.
    let other = || file.plate.is_some() && groups.first().and_then(corners_of).is_none();
    thick.count() == 1 && groups.len() == 1 && !other()
}

/// One outline of straight edges could be a turned part too, but an angle at it says that it is none: nobody says how thick it is.
pub fn no_thickness(file: &File, groups: &[Group], all: &Sizes) -> Res<()> {
    let one = groups.len() == 1 && corners_of(&groups[0]).is_some();
    if one && !all.angles.all.is_empty() && !file.dimensions.iter().any(says_thickness) {
        return Err(stop(ONE_VIEW, ""));
    }
    Ok(())
}

/// The corners, when the lines are one closed way of straight edges.
fn corners_of(group: &Group) -> Option<Vec<P>> {
    let n = group.lines.len();
    let follows = |i: usize| dist(group.lines[i].1, group.lines[(i + 1) % n].0) < ONE;
    let long = |l: &Line| dist(l.0, l.1) > ONE;
    let one = (3..=MOST).contains(&n) && (0..n).all(follows) && group.lines.iter().all(long);
    one.then(|| group.lines.iter().map(|l| l.0).collect())
}

/// Half of the last decimal that the drawing uses, in mm or degrees.
pub fn slack(file: &File, angle: bool) -> f64 {
    let decimals = |d: &Dimension| {
        let text = d.text.as_deref().unwrap_or("");
        let after = text.split_once('.').map_or("", |(_, after)| after);
        after.chars().take_while(char::is_ascii_digit).count()
    };
    let mine = |d: &&Dimension| (d.kind == Kind::Angle) == angle && d.kind != Kind::Note;
    let placed = file.dimensions.iter().filter(|d| !d.points.is_empty());
    let most = placed.filter(mine).map(decimals).max().unwrap_or(0);
    let factor = file.drawing.unit.map_or(1.0, |u| u.factor());
    let (least, factor) = if angle { (0, 1.0) } else { (1, factor) };
    0.5 * factor * 10_f64.powi(-(most.max(least) as i32))
}

/// Whether two edges that are no neighbors touch: such an outline is no part.
fn crossed(all: &[P]) -> bool {
    let n = all.len();
    let side = |p: P, q: P, r: P| {
        let cross = (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0]);
        if cross.abs() < 1e-9 {
            0
        } else {
            cross.signum() as i32
        }
    };
    let touch = |i: usize, k: usize| {
        let [a, b, c, d] = [i, (i + 1) % n, k, (k + 1) % n].map(|x| all[x]);
        side(a, b, c) != side(a, b, d) && side(c, d, a) != side(c, d, b)
    };
    (0..n).any(|i| (i + 2..n).any(|k| (i, k) != (0, n - 1) && touch(i, k)))
}

/// How far the corners of the picture are from the true ones, in mm; none when that is little.
fn unlike(net: &Net, truth: &[P], per_mm: f64) -> Option<f64> {
    let off = |k: usize| -> Vec<f64> {
        let sign = if k == 0 { 1.0 } else { -1.0 };
        let both = truth.iter().zip(&net.corners);
        both.map(|(t, p)| t[k] * sign * per_mm - p[k]).collect()
    };
    let mut worst = 0.0_f64;
    for all in [off(0), off(1)] {
        let low = all.iter().copied().fold(f64::INFINITY, f64::min);
        let high = all.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        worst = worst.max((high - low) / 2.0);
    }
    let [x0, y0, x1, y1] = bounds(&net.corners);
    (worst > (0.008 * (x1 - x0).max(y1 - y0)).max(3.0)).then(|| worst / per_mm)
}

/// `per_mm`: points of the page for a mm, by the scale of the file.
pub fn flat(file: &File, groups: &[Group], all: &Sizes, per_mm: Option<f64>) -> Res<Flat> {
    let Some(corners) = groups.first().and_then(corners_of) else {
        return Err(stop(NOT_ONE_OUTLINE, ""));
    };
    let arcs: &[Arc] = groups.first().map_or(&[], |g| &g.arcs);
    if !arcs.iter().all(Arc::whole) {
        return Err(stop("a round corner on a flat part", ""));
    }
    let bores = bores(arcs, &all.used, file.drawing.is_picture())?;
    let middles: Vec<P> = arcs.iter().map(|a| a.centre).collect();
    let mut net = Net::new(corners, &middles);
    let mut ties: Vec<(Tie, Known)> = Vec::new();
    let mut named: Vec<usize> = Vec::new();
    let mut thick = None;
    // With its edges: what stands at one of them can be about it, and not about a hole.
    let view = View::new(groups[0].lines.clone(), arcs);
    let (paper, mut at_edges) = (Paper::of(&file.drawing).joining(ONE), Vec::new());
    let mut radii = vec![None; arcs.len()];
    for b in &bores {
        b.circles.iter().for_each(|c| radii[*c] = Some(b.num()));
    }
    // Those for reference last: a place goes by one of them only when nothing else gives it, and the thickness never does.
    let for_reference = all.aside.iter().filter(|s| s.1).map(|s| &s.0);
    let for_reference = for_reference.filter(|s| !s.points.is_empty());
    for s in all.used.iter().chain(for_reference) {
        if is_round(s) {
            continue;
        }
        if s.count > 1 {
            return Err(stop(
                "a size that stands for more than one place",
                &s.name(),
            ));
        }
        if s.points.is_empty() {
            thick = Some(s);
            continue;
        }
        let (points, num, said) = on_a_plate(&view, &radii, s, paper)?;
        at_edges.extend(said);
        let tie = net.tie(&points);
        let mut tie = tie.ok_or_else(|| stop("a size that ends at no edge", &s.name()))?;
        // The file does not say from which arm to which an angle goes: its number does.
        if let Tie::Angle(i, k, sweep) = tie {
            let back = 360.0 - sweep;
            if (back - s.value).abs() < (sweep - s.value).abs() {
                tie = Tie::Angle(k, i, back);
            }
        }
        let slack = slack(file, s.kind == Kind::Angle);
        ties.push((tie, Known { num, slack }));
        named.push(s.size);
    }
    let thick = thick.ok_or_else(|| stop("a flat part without a thickness", ""))?;
    net.follow(&ties);
    let n = net.sides;
    let places = net.places().map_err(|(place, k)| {
        let way = ["from left to right", "up and down"][k];
        if place < n {
            let about = format!("corner {} of {n}, {way}", place + 1);
            return stop("a corner without a size", &about);
        }
        let about = format!("hole {} of {}, {way}", place - n + 1, arcs.len());
        stop("a hole without a place", &about)
    })?;
    let truth: Vec<P> = places.iter().map(|p| [p[0].value, p[1].value]).collect();
    // Every size has to be true in the part, also those that the corners do not go by.
    let mut given = all.used.iter().chain(all.aside.iter().map(|s| &s.0));
    for (both, size) in ties.iter().zip(&named) {
        let (tie, known) = both;
        let off = (net.measured(tie, &truth) - known.num.value).abs();
        if off > known.slack + net.slack(tie) + AGREE {
            let sign = if matches!(tie, Tie::Angle(..)) {
                "degrees"
            } else {
                "mm"
            };
            let by = crate::measure::tidy(off, 3);
            let about = format!("{{{size}}} is {by} {sign} off from what the others say");
            return Err(stop("sizes that do not add up", &about));
        }
        if let Some(s) = given.find(|s| s.size == *size) {
            in_the_middle(s, &net, &truth, both)?;
        }
    }
    if crossed(&truth[..n]) {
        return Err(stop("sizes with which the edges would cross", ""));
    }
    let wide = |b: &Bore| {
        b.circles
            .iter()
            .map(|c| (truth[n + c], b.radius()))
            .collect()
    };
    let holes: Vec<(P, f64)> = bores
        .iter()
        .flat_map(|b: &Bore| -> Vec<_> { wide(b) })
        .collect();
    if !have_room(&truth[..n], &holes) {
        return Err(stop(
            "sizes with which a hole would run into an edge or into another hole",
            "",
        ));
    }
    let over = per_mm.and_then(|by| unlike(&net, &truth, by));
    let over = over.map(|by| {
        let by = crate::measure::tidy(by, 1);
        format!("the picture of the outline, which is up to {by} mm off from what the sizes say (is one of them wrong, or is it not drawn to scale?)")
    });

    let mut script = Script::new(&all.used);
    let side = |i: usize| Side::Line(places[i].clone(), places[(i + 1) % n].clone());
    let sides: Vec<Side> = (0..n).map(side).collect();
    let whole = [Num::zero(), thick.num()];
    let up = Cut::Between(whole.clone());
    script.extrude(Role::Front, &sides, &up, How::New, "flat outline");
    let mut draft = Draft::new("flat plate");
    let far = |k: usize| {
        let most = places[..n]
            .iter()
            .max_by(|a, b| a[k].value.total_cmp(&b[k].value));
        most.map_or(String::new(), |p| p[k].text())
    };
    draft.will.push(format!(
        "a flat plate of {} x {} x {{{}}} (left to right, up, thick), from the outline with {n} corners",
        far(0),
        far(1),
        thick.size
    ));
    draft.roles.insert(thick.size, THICKNESS.into());
    for b in &bores {
        draft.drilled.insert(b.given.size);
        let number = draft.next_hole();
        let radius = b.num();
        let circle = |c: &usize| Side::Circle(places[n + c].clone(), radius.clone());
        let circles: Vec<Side> = b.circles.iter().map(circle).collect();
        let through = Cut::Through(whole.clone());
        let name = format!("hole {number}");
        script.extrude(Role::Front, &circles, &through, How::Cut, &name);
        let many = match circles.len() {
            1 => String::new(),
            many => format!(" ({many} times)"),
        };
        let size = b.given.name();
        draft.will.push(format!("{name}{many}: {size}, through"));
        let plain = format!("hole_{number}_{}", b.given.what());
        draft.roles.entry(b.given.size).or_insert(plain);
    }
    let lengths = named.iter().copied().zip(ties.iter().map(|t| &t.0));
    let holes = bores
        .iter()
        .flat_map(|b| b.circles.iter().map(|c| (n + c, b.given.size)));
    name_flat((&net, &truth), lengths, &holes.collect(), &mut draft);
    draft.steps = script.steps;
    draft.tolerated = script.tolerated.into_iter().collect();
    let used = draft.sizes_in_steps();
    let taken = all.aside.iter().filter(|s| used.contains(&s.0.size));
    let assumed = taken.map(|s| {
        let name = s.0.name();
        format!(
            "{name} is for reference only, and it is taken because no other size gives this place"
        )
    });
    let assumed = assumed.chain(at_edges).collect();
    // The person has said that all of one flat plate is cut right through. In a picture that alone is not enough.
    let open = file.plate.is_none() || file.drawing.is_picture();
    for b in bores.iter().filter(|b| open && !b.given.through) {
        draft.takes(b.given.noted, taken_through(&b.given));
    }
    Ok(Flat {
        draft,
        sheet: shown(&net, &truth, (&ties, &named), thick, &bores),
        over: over.into_iter().collect(),
        assumed,
    })
}

/// What the built part is compared with: the outline and the holes as the sizes make them, and each size along the paper at
/// its two ends.
fn shown(
    net: &Net,
    truth: &[P],
    (ties, named): (&[(Tie, Known)], &[usize]),
    thick: &Given,
    bores: &[Bore],
) -> Sheet {
    let [x0, y0, x1, y1] = bounds(truth);
    let by = SHOWN / (x1 - x0).max(y1 - y0);
    let at: Vec<P> = truth.iter().map(|p| [p[0] * by, -p[1] * by]).collect();
    let n = net.sides;
    let mut sizes = vec![Marked::Thick(thick.size, thick.value)];
    let mut arcs = Vec::new();
    for b in bores {
        for c in &b.circles {
            arcs.push(Arc {
                centre: at[n + c],
                radius: b.radius() * by,
                from: 0.0,
                sweep: std::f64::consts::TAU,
                id: arcs.len(),
                other: None,
            });
        }
        let (middle, wide) = (at[n + b.circles[0]], b.radius());
        sizes.push(Marked::Round(b.given.size, wide, middle, wide * by));
    }
    let view = View::new((0..n).map(|i| (at[i], at[(i + 1) % n])).collect(), &arcs);
    for ((tie, _), size) in ties.iter().zip(named) {
        if let Tie::Level(k, from, to) = *tie {
            let ends = [from, to].map(|l| net.corner_on(k, l)).map(|c| at[c][k]);
            sizes.push(Marked::Length(*size, net.measured(tie, truth), k, ends));
        }
    }
    let mut sheet = Sheet::new(&[], vec![view], &[], None, None);
    sheet.sizes = sizes;
    sheet
}

/// The size of the thickness, when the built part does not have it. `whole`: what SolidCraft measures of it.
pub fn thick(sheet: &Sheet, whole: &Value) -> Result<(), String> {
    let (deep, _) = toward(Role::Front);
    let end = |k: &str| whole.get("bbox")?.get(k)?.get(deep)?.as_f64();
    for size in &sheet.sizes {
        if let Marked::Thick(size, value) = size {
            let is = end("max").zip(end("min")).map(|(a, b)| a - b);
            if !is.is_some_and(|is| near(is, *value, AGREE)) {
                return Err(format!("the part is not as thick as {{{size}}} says"));
            }
        }
    }
    Ok(())
}
