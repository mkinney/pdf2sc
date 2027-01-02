//! The plan of a part: what will be built and what not, in plain words, and the steps. Made when the file is
//! opened, so that the person reads it before anything is built.
//! Provenance: original code.

use super::across::across;
use super::alike::level;
use super::apart_curves::without_curves;
use super::aside::said_aside;
use super::axis_holes::{GAP, either, side_of, turned_with_holes};
use super::beside::beside_the_views;
use super::beyond::no_line_beyond;
use super::chamfers::chamfers;
use super::cross_holes::{CrossHoles, NO_HOLE, with_cross_holes};
use super::diameters::threads_inside;
use super::drawn_holes::late_holes;
use super::flat::{is_flat, no_thickness};
use super::flat_plan::flat_plan;
use super::follows::{COUNT, EITHER, MIDDLE, WHICH};
use super::given::{Sizes, Turn, sizes_of};
use super::hatched::HATCH;
use super::hole_edges::Paper;
use super::lack::with_lack;
use super::levels::levels;
use super::look_hidden::{ASSUMED, bare};
use super::look_thread::without_signs;
use super::lost::no_shared_width;
use super::mouths::restored;
use super::not_to_scale::by_sizes_alone;
use super::noted_turns::strange;
use super::over::{hidden_in_face, passed_over, unread_marks};
use super::page::{P, Role, bounds, views_of};
use super::places::NO_SIZE;
use super::prism::prism;
use super::reference::{by_reference, only_for_reference};
use super::rims::before_the_bites;
use super::rounded::by_its_print;
use super::rounding::with_rounding;
use super::scale::{drawn_otherwise, on_part, scale};
use super::sheet::{Marked, Section, Sheet};
use super::side_drill::all_threads;
use super::side_holes;
use super::sides::toward;
use super::tap_drill::tapped_holes;
use super::turned::{hatching, turned_roles, without_marks};
use super::turned_reading::{NOT_SO, another_way, reading};
use super::unseen::no_word_against;
use super::unused::{Left, each_depth_used, left_out};
use super::views::Chosen;
use super::{Given, Res, Stop, fine_sides, known, stop, work};
use crate::file::{File, Kind, Unit};

pub use super::plan_told::{Plan, Which};

/// With more steps than this the part is built with fewer of the dimensions that only carry a tolerance: one click has
/// room for only so many calls, and the part comes first.
const MANY: usize = 200;

/// `first`: in first-angle projection.
pub(super) fn drawn(file: &File, chosen: &Chosen, first: bool, which: Which) -> Res<Plan> {
    let plan = with(file, chosen, first, which)?;
    if plan.steps.len() <= MANY || plan.tolerated.is_empty() {
        return Ok(plan);
    }
    let mut shorter = match which {
        Which::All => drawn(file, chosen, first, Which::Own),
        _ => with(file, chosen, first, Which::None),
    }?;
    shorter.leaves_off(&plan);
    Ok(shorter)
}

fn with(file: &File, chosen: &Chosen, first: bool, which: Which) -> Res<Plan> {
    let d = &file.drawing;
    let turn = Turn::new(d.turn)?;
    let other = chosen.reading.is_some() || chosen.across;
    let is_flat = !other && is_flat(file, &chosen.groups);
    let mut all = sizes_of(file, &turn, &chosen.skip, is_flat)?;
    for s in all
        .used
        .iter_mut()
        .chain(all.aside.iter_mut().map(|a| &mut a.0))
    {
        if which == Which::None || (which == Which::Own && s.general) {
            s.own = None;
        }
    }
    if is_flat {
        let by = scale(d);
        let strange = strange(&chosen.groups, &all.threads, by.or_else(|| all.scale()));
        return flat_plan(file, chosen, &all, (by.map(|by| 1.0 / by), strange));
    }
    no_thickness(file, &chosen.groups, &all)
        .or_else(|why| if other { Ok(()) } else { Err(why) })?;
    let made = |all| with_rounding(file, all, |all| made(file, chosen, first, &turn, all));
    if chosen.across {
        return made(all);
    }
    match either(&all, made) {
        // Without any size for reference it would be the same again, and a list of missing sizes asks many times.
        Err(why) if all.aside.is_empty() => Err(why),
        Err(why) if [NO_SIZE, COUNT, EITHER, MIDDLE, WHICH].contains(&why.rule.as_str()) => {
            // What stops the part with them says more, unless it is about the lengths again.
            let again = ["place", "add up", "length"];
            by_reference(&all, made).map_err(|other| {
                // A size for reference goes before one that is measured.
                let same = again.iter().any(|words| other.rule.contains(words));
                if same && other.rule != NO_SIZE {
                    why
                } else {
                    other
                }
            })
        }
        out => out,
    }
}

fn made(file: &File, chosen: &Chosen, first: bool, turn: &Turn, mut all: Sizes) -> Res<Plan> {
    let d = &file.drawing;
    let again = late_holes(chosen, &all.used);
    let mut groups = again.as_deref().unwrap_or(&chosen.groups);
    let by = if chosen.by_person {
        all.scale()
    } else {
        scale(d)
    };
    let corner: P = turn.at([d.page.width, d.page.height]);
    let mut page = bounds(&[[0.0, 0.0], corner]);
    let aside = all.aside.iter().map(|s| &s.0).chain(&all.angles.all);
    let aside: Vec<Given> = aside.cloned().collect();
    let (views, mut left) = views_of(groups, [&all.used, &aside], page)?;
    left.without_known(file, turn, (&views, [&all.used, &aside]));
    let (mut views, marks): (Vec<_>, Vec<_>) = views.into_iter().map(without_marks).unzip();
    left.small += marks.iter().sum::<usize>();
    let read = chosen.reading;
    let read = read.map(|n| reading(n, (groups, &left.loose), &views, page, &mut all));
    let read = read.transpose()?;
    let (mut assumed, mut stands) = (Vec::new(), false);
    if let Some(r) = &read {
        (groups, page, stands) = (&r.groups, r.page, r.stands);
        (views, left.loose, assumed) = (r.views.clone(), r.loose.clone(), r.told.clone());
    }
    // The part is turned without the bites at its rim, and the lines of the sheet stay as they are for all that compares them.
    let bitten = before_the_bites(&views).filter(|_| all.beside_axis);
    let as_drawn = bitten.map(|(whole, closed)| (std::mem::replace(&mut views, whole), closed));
    let mut cross = None;
    if chosen.across {
        let found = CrossHoles::taken(&mut views, &all.used);
        cross = Some(found.ok_or_else(|| stop(NO_HOLE, ""))?);
    }
    // What the person calls a flat plate is no turned part, though one without holes looks like it.
    let side = side_of(&views, all.beside_axis)?.filter(|_| file.plate.is_none());
    // Only a part from one view needs the thickness said: elsewhere a view shows it, and it belongs to a place there.
    if let Some(s) = all
        .thick
        .as_ref()
        .filter(|_| views.len() != 1 || side.is_some())
    {
        return Err(stop("a size without a place on the drawing", &s.name()));
    }
    if read.is_some() && side.is_none() {
        return Err(stop(NOT_SO, ""));
    }
    if cross.as_ref().is_some_and(|c| side != Some(c.side)) {
        return Err(stop(NO_HOLE, ""));
    }
    assumed.extend(only_for_reference(&mut all, side.is_some())?);
    if all.beside_axis {
        assumed.extend(super::bolt_circle::ready(&views, groups, &mut all.used));
    }
    let mut sizes = all.used.clone();
    let by = by.or_else(|| all.scale());
    let (known, on_page) = ((file, turn), (views.as_slice(), groups));
    let clean = tapped_holes(known, on_page, &mut all, (side, first, by))?;
    if let Some(clean) = &clean {
        (views, groups) = (clean.views.clone(), &clean.groups);
        assumed.extend(clean.told.iter().cloned());
    }
    // What is for reference only is not used, but it may be what the person looks for.
    let hint = |why: Stop| {
        // A length is no help at a round.
        let round = !why.rule.contains("place");
        let is = |s: &&(Given, bool)| matches!(s.0.kind, Kind::Diameter | Kind::Radius) == round;
        match all.aside.iter().find(is) {
            Some((s, _)) if why.rule.contains("without a size") => Stop {
                about: format!("{}; {} is only for reference", why.about, s.name()),
                ..why
            },
            _ => why,
        }
    };
    // A plate that is cut right through has slanted edges, and no section.
    let is_section = |i: &usize| file.plate.is_none() && hatching(groups, &views[*i]) >= HATCH;
    let hatched = (0..views.len()).find(is_section);
    left.strange = strange(groups, &all.threads, by);
    let drawn = views.clone();
    let edges = chamfers(file, &chosen.skip, &mut views, side, by)
        .map_err(|why| with_lack(why, file, turn, &views, &all, side))?;
    let mut side_found = side_holes::Found::default();
    let (mut draft, section) = match side {
        Some(i) => {
            turned_roles(&mut views, i, first);
            if let Some(s) = sizes.iter().find(|s| s.points.is_empty()) {
                return Err(stop("a size without a place on the drawing", &s.name()));
            }
            if let Some(s) = sizes.iter().find(|s| s.kind == Kind::Radius) {
                return Err(stop("a radius on a turned part", &s.name()));
            }
            let (axis, sign) = toward(Role::Front);
            // The leader of a hole across the axis goes aslant too.
            let least = if cross.is_some() { HATCH } else { 1 };
            let section = (hatching(groups, &views[i]) >= least).then_some(Section {
                view: i,
                axis,
                sign,
                at: 0.0,
            });
            let mut notes = all.threads.clone();
            let mut cut = None;
            if let Some(c) = &mut cross {
                if section.is_some() {
                    return Err(stop(NO_HOLE, ""));
                }
                c.roles(&views, first);
                c.taps(&mut notes, by, &mut sizes, &mut assumed)?;
                without_signs(&mut c.drawn, &sizes);
                let sized = c.sized(&mut sizes);
                let lacks = |why| with_lack(why, file, turn, &c.drawn, &all, side);
                cut = Some(sized.map_err(lacks)?);
            }
            threads_inside(&notes, &views, i, by, &mut sizes, &mut assumed)?;
            without_signs(&mut views, &sizes);
            let known = (edges.edges.as_slice(), &all.angles);
            let draft = turned_with_holes(groups, &views, i, &sizes, known);
            let lacks = |why| with_lack(hint(why), file, turn, &views, &all, side);
            let mut draft = draft.map_err(lacks)?;
            if let Some((c, sized)) = cross.zip(cut) {
                c.cut((groups, &views), &sized, &sizes, &mut draft)?;
                sizes.extend(sized.used);
                views = c.drawn;
            }
            (draft, section)
        }
        None => {
            let told = level(&mut views, &all, file);
            assumed.extend(told.iter().map(|t| on_part(t, &file.drawing)));
            across(&views, groups, &mut all.used);
            let found = side_holes::place(&mut views, groups, &all, first, by, &mut assumed);
            let lacks = |why| with_lack(why, file, turn, &views, &all, None);
            (side_found, sizes) = found.map_err(lacks)?;
            without_signs(&mut views, &sizes);
            let thick = all.thick.as_ref();
            let on_page = (views.as_mut_slice(), groups);
            let known = (sizes.as_slice(), side_found.holes.as_slice(), &all.angles);
            let paper = Paper::of(d);
            let made = match file.levels {
                Some(nth) => {
                    let made = levels(nth, on_page.0, known, first, hatched, &edges, paper);
                    made.map(|draft| (draft, None))
                }
                None => prism(on_page, known, first, hatched, &edges, thick, paper),
            };
            let made = made.map_err(|why| with_lack(hint(why), file, turn, &views, &all, None))?;
            restored(&mut views, &drawn, &edges.rims);
            made
        }
    };
    if let Some((drawn, closed)) = as_drawn {
        for (v, mut raw) in views.iter_mut().zip(drawn) {
            raw.role = v.role;
            *v = raw;
        }
        if let Some(v) = views.iter().find(|v| !closed && !v.arcs.is_empty()) {
            return Err(stop(GAP, v.called()));
        }
    }
    let taken = draft.taken();
    no_word_against(file, &chosen.skip, &taken, &draft.drilled)?;
    for s in &edges.sizes {
        draft.roles.insert(s.size, "chamfer".into());
    }
    sizes.extend(edges.sizes);
    sizes.extend(all.thick.clone());
    assumed.extend(edges.told);
    // The lines of the sizes that were set aside are explained as well.
    let aside = all.aside.iter().map(|s| &s.0).chain(&all.angles.all);
    let known: Vec<Given> = sizes.iter().chain(aside).cloned().collect();
    let threads = all_threads(&views, &sizes, &side_found.holes);
    let cut = section.map(|s| s.view).or(hatched);
    let holes = &side_found.holes;
    let mut over = no_line_beyond(groups, &views, &sizes, holes, page, cut.is_some())?;
    if side.is_none() {
        each_depth_used(&sizes, &draft.steps)?;
    }
    let arrows: Vec<[P; 2]> = file.arrows.iter().map(|a| a.map(|p| turn.at(p))).collect();
    let inside = passed_over(groups, &known, &views, &threads, cut, (&arrows, side))?;
    over.extend(inside.told);
    assumed.extend([inside.by_color, unread_marks(file, turn, &views)].concat());
    if file.plate.is_some() {
        over.extend(views.iter().filter_map(|v| hidden_in_face(v, &threads)));
    }
    assumed.extend(draft.assumed);
    if side.is_some() {
        sizes.iter_mut().for_each(Given::on_a_turned_part);
    }
    let aside = said_aside(&views, &all.aside, side.is_some())?;
    let set_aside: Vec<&Given> = all.aside.iter().map(|a| &a.0).collect();
    let aside = (set_aside.as_slice(), aside);
    let Left {
        rows: mut not,
        texts,
    } = left_out(file, chosen, &sizes, aside, &draft.steps, &taken);
    not.extend(draft.not);
    let marked: Vec<Given> = known.into_iter().chain(chosen.others.clone()).collect();
    let larger = d.larger.unwrap_or(1.0);
    let beside = beside_the_views(&left.loose, &marked, &views, &threads, (page, larger));
    let (framed, strange) = (left.has_frame, left.strange);
    let left = left.told(page).into_iter().chain(beside);
    not.extend(left.map(|text| on_part(&text, d)));
    let otherwise = by.map_or_else(Vec::new, |by| {
        drawn_otherwise(&views, &draft.drawn, &sizes, by)
    });
    if let Some(at) = side {
        let told: Vec<usize> = otherwise.iter().map(|o| o.size).collect();
        no_shared_width(&views[at], &draft.drawn, &told)?;
    }
    let unit = d.unit.unwrap_or(Unit::Mm);
    assumed.extend(otherwise.iter().map(|o| o.told(unit)));
    // A hole that was measured is a size of its own, and no note (no_drill.rs).
    let noted = sizes.iter().filter(|s| !s.measured);
    let taps = noted.filter_map(|s| Some((s.size, s.tap.clone()?)));
    let mut sheet = Sheet::new(groups, views, &sizes, side, section);
    sheet.with_side_holes(&side_found.holes, &sizes);
    let thick = all.thick.iter().map(|s| Marked::Thick(s.size, s.value));
    sheet.sizes.extend(thick);
    (sheet.asked, sheet.noted, sheet.cut) = (draft.asked, draft.deep, cut.is_some());
    sheet.rounded = by_its_print(file, &sizes);
    sheet.beyond = super::look_middle::beyond(d);
    // Of a plate the other views are left out, with their dashed lines.
    if bare(&sheet) && file.plate.is_none() {
        assumed.push(ASSUMED.into());
    }
    Ok(Plan {
        stands,
        framed,
        not,
        texts,
        over,
        can_be_edge: inside.can_be_edge || strange,
        otherwise: otherwise.into_iter().map(|o| o.size).collect(),
        assumed,
        taps: taps.collect(),
        chamfers: edges.said,
        ends: draft.ends,
        rounded: Vec::new(),
        levels: draft.levels.map(|fits| fits.on_part(d)),
        sheet,
        kind: draft.kind.into(),
        will: draft.will,
        roles: draft.roles,
        tolerated: draft.tolerated,
        left_off: Vec::new(),
        steps: draft.steps,
        sizes: sizes.iter().flat_map(Given::own_sizes).flatten().collect(),
    })
}

/// The plan of the part, or why there is none.
pub fn plan(file: &File) -> Res<Plan> {
    plan_with(file, Which::All)
}

pub fn plan_with(file: &File, which: Which) -> Res<Plan> {
    if file.drawing.lines.is_none() {
        return Err(stop("no lines of the drawing in the file", ""));
    }
    known::plan(file, which, || new_plan(file, which))
}

fn new_plan(file: &File, which: Which) -> Res<Plan> {
    work::planned();
    let turn = Turn::new(file.drawing.turn)?;
    let chosen = Chosen::new(file, &turn);
    let lost = (chosen.as_ref()).map_or_else(|_| Vec::new(), |c| fine_sides::told(file, c));
    let out = chosen.and_then(|c| another_way(file, c, which));
    let out = out.or_else(|why| without_curves(file, &turn, which).ok_or(why));
    let out = with_cross_holes(file, &turn, which, out);
    let out = out.map(|plan| fine_sides::with(plan, lost));
    let out = out.map(|plan| crate::whole_sheet::told(file, by_sizes_alone(file, plan)));
    out.map_err(|why| Stop {
        about: on_part(&why.about, &file.drawing),
        ..why
    })
}
