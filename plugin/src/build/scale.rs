//! What a length on the page is on the part, by the scale of the drawing.
//! Provenance: original code.

use super::Given;
use super::far_side::only_dashed;
use super::look_thread::shown_as;
use super::page::{Arc, View, circle, dist, near};
use super::unplaced::{EQUAL, OFF, ROUNDED, is_round, own};
use crate::file::{Drawing, File, Kind, PageUnit, Unit};
use crate::measure::tidy;

/// A size whose round is drawn in another size than its number says.
pub struct Otherwise {
    pub size: usize,
    /// How wide it is drawn, in mm of the part.
    pub wide: f64,
    /// It is not the round at the marks, but one that TYP or the count adds (#84).
    pub counted: bool,
}

impl Otherwise {
    pub fn told(&self, unit: Unit) -> String {
        let wide = self.wide / unit.factor();
        let wide = tidy(wide, if unit == Unit::Inch { 4 } else { 2 });
        let (size, sign) = (self.size, unit.sign());
        let who = if self.counted {
            "one of the rounds of "
        } else {
            ""
        };
        format!("{who}{{{size}}} is drawn {wide} {sign} wide, and its number counts")
    }
}

/// What the page measures as so many mm of the part, for one point of the page.
pub fn scale(drawing: &Drawing) -> Option<f64> {
    let (scale, unit) = (drawing.scale.as_ref()?, drawing.unit?);
    let long = dist(scale.from, scale.to);
    (long > 0.0).then(|| scale.distance * unit.factor() / long)
}

/// How many mm of the part a point of the page is, by the scale that the sheet states: `2:1` on a page in points of 1/72 inch.
pub fn stated(file: &File) -> Option<f64> {
    let text = file.drawing.title_block.scale.as_deref()?;
    let (paper, part) = text.trim().split_once(':')?;
    let [paper, part] = [paper, part].map(|n| n.trim().parse::<f64>().ok().filter(|n| *n > 0.0));
    let in_points = matches!(file.drawing.page.unit, PageUnit::Pt);
    Some(25.4 / 72.0 * part? / paper?).filter(|by| in_points && by.is_finite())
}

/// The marked diameters that are drawn in another size than the number says, each with the one that is drawn, in mm. The look
/// after building sees that only on a large sheet, because its slack is a length on the paper (#82). `by`: how many mm of the
/// part a point of the page is. `edges`: those of a turned part, with the size that each was built by, and whether it runs along
/// the part: each of these counts by itself, and of slanted ones, such as a small chamfer, the end that fits best. Elsewhere the
/// whole circle at the marks counts. A part of a circle is left out: a file that rounds its places draws its radius less well (alike.rs).
/// A hole of a thread may be drawn as its core, its drill or its outside.
pub fn drawn_otherwise(
    views: &[View],
    edges: &[(usize, f64, bool)],
    sizes: &[Given],
    by: f64,
) -> Vec<Otherwise> {
    // What has no size among the rounds in full lines is looked for among the dashed ones, as in far_side.rs.
    let hidden = views.iter().map(only_dashed);
    let all: Vec<View> = views.iter().cloned().chain(hidden).collect();
    let other = |s: &Given| {
        let (centre, r) = circle(&s.points)?;
        let said = 0.5 * s.value / by;
        let nearest = |a: &f64, b: &f64| (a - said).abs().total_cmp(&(b - said).abs());
        let its = |level: bool| {
            let mine = edges.iter().filter(move |e| e.0 == s.size && e.2 == level);
            mine.map(|e| e.1)
        };
        let marked = |a: &&Arc| a.whole() && dist(a.centre, centre) < 1.0 && near(a.radius, r, 1.0);
        let (seen, hidden) = all.split_at(views.len());
        let round = |of: &[View]| {
            let at = of.iter().flat_map(|v| &v.arcs).filter(marked);
            at.map(|a| a.radius).min_by(nearest)
        };
        let drawn = its(true).max_by(nearest);
        let drawn = drawn.or_else(|| its(false).chain(round(seen)).min_by(nearest));
        let drawn = drawn.or_else(|| round(hidden))?;
        let [low, high] = match &s.tap {
            Some(tap) => shown_as(tap).map(|r| r / by),
            None => [1.0 - OFF, 1.0 + OFF].map(|share| share * said),
        };
        let apart = |r: &f64| *r < low - ROUNDED || *r > high + ROUNDED;
        let its = Some((drawn, false)).filter(|d| apart(&d.0));
        // Equal on the paper can still be another size on the part, when the sheet is small.
        let more = || counted(&all, sizes, s).into_iter().filter(apart);
        let (drawn, counted) = its.or_else(|| Some((more().max_by(nearest)?, true)))?;
        Some(Otherwise {
            size: s.size,
            wide: 2.0 * drawn * by,
            counted,
        })
    };
    let diameters = sizes.iter().filter(|s| s.kind == Kind::Diameter);
    diameters.filter_map(other).collect()
}

/// The radii on the page of the whole circles that a size with TYP or a count is for, but for those with a size of their own.
fn counted(views: &[View], sizes: &[Given], s: &Given) -> Vec<f64> {
    let at = |s: &Given| {
        let mut all = views.iter().enumerate();
        all.find_map(|(i, v)| Some((i, *own(v, s)?)))
    };
    let Some((view, its)) = at(s).filter(|(_, its)| s.count > 1 && its.whole()) else {
        return Vec::new();
    };
    let others = sizes.iter().filter(|o| o.size != s.size && is_round(o));
    let others: Vec<(usize, usize)> = others.filter_map(at).map(|(i, a)| (i, a.id)).collect();
    let equal = |a: &&Arc| a.whole() && near(a.radius, its.radius, EQUAL);
    let all = views[view].arcs.iter().filter(equal);
    all.filter(|a| !others.contains(&(view, a.id)))
        .map(|a| a.radius)
        .collect()
}

/// `<12.5>` in a text becomes what it is on the part.
pub fn on_part(text: &str, drawing: &Drawing) -> String {
    let mut out = String::new();
    for (i, part) in text.split('<').enumerate() {
        let number = part
            .split_once('>')
            .and_then(|(n, rest)| Some((n.parse::<f64>().ok()?, rest)));
        out += &match (i, number, scale(drawing)) {
            (0, ..) | (_, None, _) => part.to_string(),
            (_, Some((n, rest)), Some(by)) if drawing.unit == Some(Unit::Inch) => {
                format!("about {} in{rest}", tidy(n * by / Unit::Inch.factor(), 2))
            }
            (_, Some((n, rest)), Some(by)) => format!("about {} mm{rest}", tidy(n * by, 1)),
            (_, Some((n, rest)), None) => format!("{} points of the page{rest}", tidy(n, 0)),
        };
    }
    out
}
