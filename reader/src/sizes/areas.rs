//! What belongs to the sheet and not to the part: its frame with the zones, the title block, tables, tolerance frames, notes,
//! scales and marks of the surface. Their numbers are no sizes; each is kept with the reason.
//! Provenance: port of `web/page/read-sheet.js`, of this repository.

use super::arrows::Arrows;
use super::balloons::balloons_of;
use super::blocks::{Parts, parts};
use super::geometry::{Area, holds};
use super::glued::unread_scale;
use super::ground::Ground;
use super::letters::upper;
use super::marks::{at_check, at_surface, in_circle, in_hexagon, stacked_scale};
use super::parts::in_parts;
use super::pattern::patterns;
use super::run::{Run, over};
use super::said::{Said, names_scale, names_view, says_none, scale_of};
use super::works::Work;
use super::zones::zones;
use crate::shapes::Point;
use std::collections::HashSet;

patterns! {
    /// NOTES: and "1. DEBURR ALL EDGES", but not 4 HOLES.
    NOTE = any_case(r"^(?:NOTES?:?|\d{{1,2}}[.)] )");
    WORD = any_case(r"[A-Z]{{3}}");
    COUNTED = any_case(r"HOLES|PLACES|PLCS");
}

/// Why a text is no size.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Why {
    Title,
    Table,
    Zone,
    /// Outside of the frame of a sheet that fills only a part of its page.
    Outside,
    Frame,
    Scale,
    Letter,
    Flag,
    Finish,
    Note,
    Strange,
    /// The same size in another unit: it went into the size beside it.
    Second,
    /// A size beside it has taken it.
    Joined,
    /// A tolerance that stands at no size, or as near to two.
    Tolerance,
    /// The 0 of a row of sizes from one edge: a place, and no size (zero_edge.rs).
    Nil,
    /// A finish, a hardness and so on: by its words, wherever it stands (works.rs).
    Work(Work),
}

/// What stands in a table can be about a hole. The other marks say how exact or how smooth something is.
pub const IN_TABLE: &str = "in a table";

impl Why {
    /// Whether the text stands between lines of the sheet: in its title block, in a table or at its edge.
    pub fn is_in_cell(self) -> bool {
        matches!(self, Self::Title | Self::Table | Self::Zone)
    }

    /// Whether a number that stands alone there is a mark: a zone, a place in a list, a remark or how smooth a face is.
    pub fn is_mark(self) -> bool {
        matches!(
            self,
            Self::Zone | Self::Letter | Self::Flag | Self::Finish | Self::Nil
        )
    }

    pub fn said(self) -> &'static str {
        match self {
            Self::Title => "in the title block",
            Self::Table => IN_TABLE,
            Self::Zone => "at the edge of the sheet",
            Self::Outside => "outside of the frame of the sheet",
            Self::Frame => "in a tolerance frame",
            Self::Scale => "a scale",
            Self::Letter => "alone in a circle",
            Self::Flag => "in a hexagon",
            Self::Finish => "at a surface sign",
            Self::Note => "a note",
            Self::Strange => "a letter of it cannot be read",
            Self::Second => "the same size in another unit",
            Self::Joined => "taken by a size beside it",
            Self::Nil => "the zero of a row of sizes",
            Self::Work(work) => work.said(),
            Self::Tolerance => "a tolerance that belongs to no size for sure",
        }
    }
}

pub struct Sheet {
    /// Of each run why it is no size.
    pub others: Vec<Option<Why>>,
    /// The runs that the lines of the title block go around.
    pub lined: HashSet<usize>,
    pub tables: Vec<Area>,
    pub balloons: HashSet<usize>,
    pub rim: Option<Area>,
    pub scale: Option<Said>,
    /// Those that stand beside a single view.
    pub views: Vec<Said>,
    /// Scales that do not agree: none of them is taken.
    pub unsure: Vec<String>,
    turn: [f64; 2],
}

pub fn turned([cos, sin]: [f64; 2], [x, y]: Point) -> Point {
    [x * cos - y * sin, x * sin + y * cos]
}

impl Sheet {
    /// A place in the axes in which most letters stand upright.
    pub fn up(&self, p: Point) -> Point {
        turned(self.turn, p)
    }
}

/// The way in which most letters run, in degrees clockwise on the page.
pub fn way_of(ground: &Ground) -> f64 {
    let mut by: Vec<(f64, f64, f64)> = Vec::new();
    let mut all = 0.0;
    for t in &ground.texts {
        let way = (t.along[1].atan2(t.along[0]).to_degrees() * 10.0).round() / 10.0;
        let n = t.text.trim().chars().count() as f64;
        all += n;
        match by.iter_mut().find(|b| b.0 == way.round()) {
            Some(b) => (b.1, b.2) = (b.1 + n, b.2 + way * n),
            None => by.push((way.round(), n, way * n)),
        }
    }
    let best = by.into_iter().find(|b| b.1 > 0.5 * all);
    best.map_or(0.0, |b| b.2 / b.1)
}

/// What stands in a cell of the frame around this run.
pub(super) fn in_cell(r: &Run, runs: &[Run], i: usize) -> String {
    let Some(f) = r.frame.as_ref().filter(|f| i < f.cells()) else {
        return String::new();
    };
    let own = runs.iter().filter(|o| {
        let [u, v] = r.local(o.middle());
        o.same_way(r) && u > f.posts[i] && u < f.posts[i + 1] && v > f.low && v < f.high
    });
    let own: Vec<&str> = own.map(|o| o.text.as_str()).collect();
    own.join(" ")
}

/// Is the frame around this run surely one of a tolerance: no words in the first cell, and a number in the second one?
fn is_tolerance(r: &Run, runs: &[Run]) -> bool {
    let number = in_cell(r, runs, 1);
    let number = number.trim_start_matches(['S', 'Ø', ' ', '.', ',']);
    number.starts_with(|c: char| c.is_ascii_digit())
        && !in_cell(r, runs, 0).contains(|c: char| c.is_ascii_alphanumeric())
}

fn is_label(text: &str) -> bool {
    let inner = text.trim_start_matches('(').trim_end_matches(')');
    let inner = inner.trim_start_matches('-').trim_end_matches('-');
    (1..=2).contains(&inner.len()) && inner.bytes().all(|c| c.is_ascii_uppercase())
}

fn why(
    ground: &Ground,
    runs: &[Run],
    i: usize,
    parts: &Parts,
    at: Point,
    [scale, listed, zone]: [bool; 3],
) -> Option<Why> {
    let r = &runs[i];
    let digits = |more: &str| {
        r.text
            .chars()
            .all(|c| c.is_ascii_digit() || more.contains(c))
    };
    let short = !r.text.is_empty() && r.text.len() <= 3 && digits("");
    Some(if parts.in_title(at) {
        Why::Title
    } else if parts.tables.iter().any(|b| holds(*b, at, 1.0)) {
        // A row that is clearly a tolerance frame stays one (#111).
        if is_tolerance(r, runs) {
            Why::Frame
        } else {
            Why::Table
        }
    } else if listed {
        Why::Table
    } else if parts.at_edge(at) {
        if parts.inner { Why::Outside } else { Why::Zone }
    } else if r.frame.as_ref().is_some_and(|f| f.cells() > 1) {
        Why::Frame
    } else if scale {
        Why::Scale
    } else if is_label(&r.text) || (short && in_circle(ground, r)) {
        Why::Letter
    } else if short && in_hexagon(ground, r) {
        Why::Flag
    } else if zone {
        // Not before the circles: 1, 2, 3 in circles are the numbers of an inspection plan.
        Why::Zone
    } else if r.text.len() <= 4 && digits(".") && (at_check(ground, r) || at_surface(ground, r)) {
        Why::Finish
    } else if (NOTE.is(&r.text) && WORD.is(&r.text) && !COUNTED.is(&r.text)) || r.size < 1.0 {
        Why::Note
    } else {
        return None;
    })
}

/// Does this scale stand at the name of one view: in the same text, right below it, or behind it in its row?
fn of_view(runs: &[Run], i: usize) -> bool {
    let r = &runs[i];
    let em = r.size;
    names_view(&r.text)
        || runs.iter().any(|o| {
            let (near_row, same_row) = ((o.y - r.y).abs(), (o.y - r.y).abs() < 0.5 * em);
            let stacked = near_row > 0.5 * em && near_row < 2.5 * em && over(o, r) > 0.0;
            let before = same_row && o.x1 <= r.x0 && r.x0 - o.x1 < 3.0 * em;
            o.same_way(r) && names_view(&o.text) && (stacked || before)
        })
}

pub fn sheet_of(ground: &Ground, runs: &[Run], arrows: &Arrows) -> Sheet {
    let way = -way_of(ground).to_radians();
    let turn = [way.cos(), way.sin()];
    let balloons = balloons_of(ground, runs);
    let parts = parts(runs, ground, turn, &balloons, arrows);
    let stacked = stacked_scale(ground, runs);
    let listed = in_parts(runs);
    let zoned = zones(runs);
    let mut found: Vec<(Said, Point, bool, bool)> = Vec::new();
    let mut views: Vec<Said> = Vec::new();
    let (mut others, mut lined) = (Vec::new(), HashSet::new());
    // On a picture: the scales that were not read whole. They speak against another one, and are none alone.
    let mut unread: Vec<String> = Vec::new();
    for (i, r) in runs.iter().enumerate() {
        let at = turned(turn, r.middle());
        let in_title = parts.in_title(at);
        if parts.in_lined_title(at) {
            lined.insert(i);
        }
        let up = upper(&r.text);
        let label = names_scale(&up) || up.contains("SIZE");
        let said = scale_of(&r.text);
        let is_scale = stacked.contains(&i) || (said.is_some() && label) || says_none(&r.text);
        let says_no_scale = said.is_none();
        // The scale below or behind the name of a view is that of the view, also when the sheet names no other one.
        match said.filter(|_| in_title || label) {
            Some(s) if !in_title && of_view(runs, i) => views.push(s),
            Some(s) => found.push((s, at, in_title, label)),
            None => {}
        }
        if ground.pictured && says_no_scale && (in_title || !of_view(runs, i)) {
            unread.extend(unread_scale(&r.text));
        }
        others.push(why(
            ground,
            runs,
            i,
            &parts,
            at,
            [is_scale, listed.contains(&i), zoned.contains(&i)],
        ));
    }
    let sheet = Sheet {
        others,
        lined,
        tables: parts.tables,
        balloons: balloons.runs,
        rim: parts.rim,
        scale: None,
        views: Vec::new(),
        unsure: Vec::new(),
        turn,
    };
    // A pair with a slash that is the number of the sheet, 1/2 in the cell SHEET, is no scale.
    let far = parts.size[0] + parts.size[1];
    let is_page =
        |s: &Said, at| s.slash && super::phrases::sheet_number(ground, runs, &sheet, at, far);
    let block: Vec<_> = found
        .iter()
        .filter(|(s, at, title, label)| *title && (*label || !is_page(s, *at)))
        .collect();
    let said = |list: Vec<&(Said, Point, bool, bool)>| -> Vec<Said> {
        list.into_iter().map(|f| f.0.clone()).collect()
    };
    let in_block = said(block.iter().copied().filter(|f| f.3).collect());
    let block = said(block);
    let named = said(found.iter().filter(|f| f.3).collect());
    let one = |list: &[Said]| {
        let first = list.first()?;
        let same = |s: &Said| (s.of / s.to - first.of / first.to).abs() < 1e-9;
        list.iter().all(same).then(|| first.clone())
    };
    let mut scale = one(&in_block)
        .or_else(|| one(&block))
        .or_else(|| one(&named).filter(|_| block.is_empty()));
    let beside = found
        .iter()
        .filter(|f| f.3 && !f.2 && Some(&f.0) != scale.as_ref());
    views.extend(beside.map(|f| f.0.clone()));
    let asked = [in_block, block, named].into_iter().find(|l| !l.is_empty());
    let mut unsure: Vec<String> = Vec::new();
    for s in asked.filter(|_| scale.is_none()).unwrap_or_default() {
        if !unsure.contains(&s.text) {
            unsure.push(s.text);
        }
    }
    if let Some(s) = &scale {
        let digits = |t: &str| t.replace(|c: char| !c.is_ascii_digit(), "");
        unread.retain(|u| digits(u) != digits(&s.text));
        if !unread.is_empty() {
            unsure.push(s.text.clone());
            unsure.append(&mut unread);
            scale = None;
        }
    }
    Sheet {
        scale,
        views,
        unsure,
        ..sheet
    }
}
