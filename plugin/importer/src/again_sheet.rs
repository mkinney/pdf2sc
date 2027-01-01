//! The sheet as the check takes it (slices/11-check): the views that the builder found with the sides they show, each size at its
//! place. The scale is that of the sheet, and never that of the part.
//! Provenance: original code. Which view shows which side is `plugin/src/build/sides.rs` of this repository.

use crate::again_num::Sizes;
use crate::solid::P3;
use pdf2sc_check::draw::Frame;
use pdf2sc_check::flat::Path;
use pdf2sc_check::given::{Cut, Kind, Look, Place, Size, Stroke, last_digit};
use pdf2sc_plugin::build::page::{MARK_OFF, P, Role, circle, dist};
use pdf2sc_plugin::build::plan::Plan;
use pdf2sc_plugin::build::scale::scale;
use pdf2sc_plugin::build::sheet::{Marked, Sheet};
use pdf2sc_plugin::build::sides::{runs, upward};
use pdf2sc_plugin::file::{self, Dimension, File, Unit};
use pdf2sc_sheet::Area;

fn frame(role: Role) -> Frame {
    let way = |k: usize| -> P3 {
        let mut out = [0.0; 3];
        out[runs(role)[k].0] = upward(role, k);
        out
    };
    Frame {
        right: way(0),
        up: way(1),
    }
}

/// Share by which sizes that agree on a scale may differ in it, as after rounding.
const AS_ROUNDED: f64 = 0.02;
/// Share by which the scale of the file may differ from theirs.
const THE_SAME: f64 = 0.002;

/// How many mm of the part a point of the page is. The file has it from one size, and that one can have been corrected since: where
/// most lengths agree on another one, that one counts. None of it comes from the part.
fn agreed(sheet: &Sheet, by: f64) -> f64 {
    let long = sheet.sizes.iter().filter_map(|m| match m {
        Marked::Length(_, mm, _, [a, b]) if (a - b).abs() > 1.0 => Some(((a - b).abs(), *mm)),
        _ => None,
    });
    let mut long: Vec<(f64, f64)> = long.map(|(points, mm)| (mm / points, points)).collect();
    long.sort_by(|a, b| a.0.total_cmp(&b.0));
    // The middle one, a long one counting for more: rounding shows least there, and one wrong size does not move it.
    let half = long.iter().map(|l| l.1).sum::<f64>() / 2.0;
    let mut sum = 0.0;
    let middle = long.iter().find(|l| {
        sum += l.1;
        sum >= half
    });
    let Some((middle, _)) = middle.copied() else {
        return by;
    };
    let fits = |k: f64, share: f64| (k / middle - 1.0).abs() < share;
    let most: Vec<_> = long.iter().filter(|l| fits(l.0, AS_ROUNDED)).collect();
    if fits(by, THE_SAME) || most.len() < 2 || 2 * most.len() <= long.len() {
        return by;
    }
    // All that agree say it more exactly than one that is rounded.
    let squares = |of: fn(f64) -> f64| most.iter().map(|(k, p)| of(*k) * p * p).sum::<f64>();
    squares(|k| k) / squares(|_| 1.0)
}

/// The views, at the scale of the sheet. None when nothing says it.
pub fn looks(file: &File, sheet: &Sheet, unit: f64) -> Option<Vec<Look>> {
    // An importer turns no page: what stands otherwise was turned by a person.
    let by = scale(&file.drawing).filter(|_| file.drawing.turn == 0.0)?;
    let by = agreed(sheet, by);
    let all = sheet.views.iter().enumerate().map(|(i, shown)| Look {
        area: Area::of(shown.bounds),
        frame: frame(shown.view().role),
        scale: unit / by,
        cut: match sheet.section.filter(|s| s.view == i) {
            Some(s) => Cut::Section {
                at: s.at * s.sign / unit,
            },
            None => Cut::Plain,
        },
    });
    Some(all.collect())
}

/// One of the last digit, in the unit of the sheet, also where the size names the other unit.
fn step(d: &Dimension, value: f64, sheet: Unit) -> f64 {
    let text = d.text.as_deref().unwrap_or_default();
    let has = |all: &[&str]| all.iter().any(|sign| text.contains(sign));
    // How many of the unit of the sheet one of the text is.
    let one = match sheet {
        Unit::Inch if has(&["mm"]) => 1.0 / Unit::Inch.factor(),
        Unit::Mm if has(&["in", "\""]) => Unit::Inch.factor(),
        _ => 1.0,
    };
    one * last_digit(text, value / one)
}

/// The view that a size stands at: of those that reach from the one end to the other, the nearest.
fn view_of(looks: &[Look], k: usize, ends: [f64; 2], across: Option<f64>) -> Option<usize> {
    let sides = |l: &Look, k: usize| match k {
        0 => [l.area.left, l.area.right],
        _ => [l.area.top, l.area.bottom],
    };
    let off = |l: &Look| {
        let [low, high] = sides(l, 1 - k);
        across.map_or(0.0, |at| (low - at).max(at - high).max(0.0))
    };
    let reaches = |l: &Look| {
        let [low, high] = sides(l, k);
        ends.iter().all(|e| low - 1.0 < *e && *e < high + 1.0)
    };
    let all = looks.iter().enumerate().filter(|(_, l)| reaches(l));
    let nearest = all.min_by(|a, b| off(a.1).total_cmp(&off(b.1)));
    nearest.map(|(i, _)| i)
}

fn arcs(strokes: &[Stroke]) -> impl Iterator<Item = (P, f64)> {
    strokes.iter().filter_map(|s| match s.path {
        Path::Arc { c, r, .. } => Some((c, r)),
        Path::Line { .. } => None,
    })
}

/// A round of this view, or of the one that it stands in. A circle through three marks is less exact than the one that is drawn
/// there, most of all at a short arc, and that one says how long the size is.
fn round(
    looks: &[Look],
    strokes: &[Stroke],
    (middle, radius): (P, f64),
    marks: &[P],
) -> Option<(usize, Place)> {
    let most = |(c, r): &(P, f64)| {
        let off = marks.iter().map(|m| (dist(*m, *c) - r).abs());
        off.fold(0.0, f64::max)
    };
    let under = arcs(strokes).filter(|a| marks.len() > 2 && most(a) < MARK_OFF);
    let under = under.min_by(|a, b| most(a).total_cmp(&most(b)));
    let (middle, radius) = under.unwrap_or((middle, radius));
    let view = looks.iter().position(|l| {
        let a = l.area;
        a.left - 1.0 < middle[0]
            && middle[0] < a.right + 1.0
            && a.top - 1.0 < middle[1]
            && middle[1] < a.bottom + 1.0
    })?;
    let near = |c: &(P, f64)| dist(c.0, middle) < MARK_OFF && (c.1 - radius).abs() < MARK_OFF;
    let off = |c: &(P, f64)| (c.1 - radius).abs();
    let drawn = arcs(strokes).filter(near);
    let drawn = drawn.min_by(|a, b| off(a).total_cmp(&off(b)));
    let (middle, radius) = drawn.unwrap_or((middle, radius));
    Some((view, Place::Round { middle, radius }))
}

/// Where along the paper's k a line, a circle or its middle stands in the view that is at this place; the place itself when there is none.
fn drawn_at(look: &Look, strokes: &[Stroke], k: usize, at: f64) -> f64 {
    let a = look.area;
    let here = |p: P| {
        a.left - 1.0 < p[0] && p[0] < a.right + 1.0 && a.top - 1.0 < p[1] && p[1] < a.bottom + 1.0
    };
    let across = strokes.iter().filter_map(|s| match s.path {
        Path::Line { a, b } if (a[k] - b[k]).abs() < 0.02 && here(s.path.at(0.5)) => {
            Some((a[k] + b[k]) / 2.0)
        }
        _ => None,
    });
    let rounds = arcs(strokes).filter(|(c, _)| here(*c));
    let sides = rounds.flat_map(|(c, r)| [c[k] - r, c[k], c[k] + r]);
    let near = across.chain(sides);
    near.filter(|x| (x - at).abs() < MARK_OFF)
        .min_by(|a, b| (a - at).abs().total_cmp(&(b - at).abs()))
        .unwrap_or(at)
}

/// Where the size stands: its view and its place there. None when the check has no word for the place, such as that of a hole
/// that is seen only from the side.
fn place(
    file: &File,
    sheet: &Sheet,
    (looks, strokes): (&[Look], &[Stroke]),
    (i, mm): (usize, f64),
    turned: bool,
) -> Option<(usize, Place)> {
    let d = file.dimensions.get(i)?;
    if d.kind == file::Kind::Note {
        // A depth stands at its hole.
        let hole = file
            .dimensions
            .iter()
            .find(|h| Some(&h.id) == d.belongs_to.as_ref())?;
        return circle(&hole.points)
            .filter(|_| !turned)
            .and_then(|its| round(looks, strokes, its, &hole.points));
    }
    let mut own = sheet.sizes.iter().filter(|m| m.size() == i);
    let mark = own.next().filter(|_| own.next().is_none())?;
    match mark {
        // Counted from an axis: the builder gives the way from there to the edge, and that is another length.
        Marked::Length(_, its, ..) if (its - mm).abs() > 1e-6 * mm.abs().max(1.0) => None,
        Marked::Length(_, _, k, ends) => {
            let across = d.points.iter().map(|p| p[1 - k]).sum::<f64>() / d.points.len() as f64;
            let beside = (!turned).then_some(across);
            let at = |e: f64| if *k == 0 { [e, across] } else { [across, e] };
            let view = view_of(looks, *k, *ends, beside)?;
            // A mark names a line, and that one is more exact.
            let ends = ends.map(|e| drawn_at(&looks[view], strokes, *k, e));
            let (from, to) = (at(ends[0]), at(ends[1]));
            let line = [from, to];
            Some((view, Place::Between { from, to, line }))
        }
        Marked::Round(_, _, middle, radius) => {
            let marks = if turned { &[][..] } else { &d.points };
            round(looks, strokes, (*middle, *radius), marks)
        }
        Marked::Pitch(..) => circle(&d.points)
            .filter(|_| !turned)
            .and_then(|its| round(looks, strokes, its, &d.points)),
        Marked::Thick(..) => Some((0, Place::Thick)),
        Marked::Side(..) => None,
    }
}

/// The sizes at their places, in the order of `sizes.taken`; those without a place that the check knows have none.
pub fn sizes(
    file: &File,
    plan: &Plan,
    on: (&[Look], &[Stroke]),
    sizes: &Sizes,
) -> Vec<Option<Size>> {
    let unit = file.drawing.unit.unwrap_or(Unit::Mm);
    let one = |i: &usize| {
        let d = file.dimensions.get(*i)?;
        let (view, place) = place(file, &plan.sheet, on, (*i, sizes.mm[*i]), plan.stands)?;
        let value = sizes.mm[*i] / sizes.unit;
        Some(Size {
            kind: match d.kind {
                file::Kind::Note => Kind::Depth,
                file::Kind::Diameter => Kind::Diameter,
                file::Kind::Radius => Kind::Radius,
                _ => Kind::Length,
            },
            value: Some(value),
            step: step(d, value, unit),
            count: d.count as u32,
            view,
            place,
            not_to_scale: file.not_to_scale.contains(i),
            words: d.text.clone().unwrap_or_default(),
        })
    };
    sizes.taken.iter().map(one).collect()
}
