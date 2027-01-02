//! The views of one part among all that stands on the sheet (#102, #103): the person names them by their numbers, and a
//! picture of the part, seen aslant, is left out by itself. What is left out is named, with its sizes.
//! Provenance: original code; plane geometry.

use super::frame::{place, without_frame};
use super::given::Turn;
pub use super::given::marks;
use super::heaps::{Heap, heaps, line_up, numbered};
use super::one_width::Widths;
use super::page::{Arc, Group, Line, P, bounds, dist, near, outlines, way_of};
use super::settled::settled;
use super::{Given, Res, Stop, stop};
use crate::file::{File, Kind};
use std::collections::BTreeSet;

pub const NO_LINE_UP: &str = "views that do not line up with one front view";
pub const SMALL_SHAPE: &str = "a small shape that lines up with no view";
pub const NOT_THERE: &str = "a view that is not on the sheet";
pub const NO_PROJECTION: &str = "the sheet does not name its projection";
pub const EITHER: &str = "a size that may belong to a view of the part or to another one";

/// How the text about the views begins that the person, or a way to read the sheet (readings.rs), left out.
pub const NOT_CHOSEN: &str = "what you did not choose: ";

/// Points: the middle lines of a view go so far beyond it.
const BEYOND: f64 = 25.0;
/// So many views are listed, no more.
const LISTED: usize = 12;

/// What the plan is made from.
pub struct Chosen {
    pub groups: Vec<Group>,
    /// The sizes that belong to what is left out.
    pub skip: BTreeSet<usize>,
    /// The same with their marks: the lines at them belong to a size, though not to one of this part.
    pub others: Vec<Given>,
    /// What is left out, in words.
    pub told: Vec<String>,
    /// The sheet may have several scales: only the sizes of the part say its own.
    pub by_person: bool,
    pub(super) shapes: Vec<Heap>,
    pub(super) page: [f64; 4],
    /// Which other way to read a turned part is tried (turned_reading.rs).
    pub(super) reading: Option<usize>,
    /// It is tried as a turned part with holes across its axis (cross_holes.rs).
    pub(super) across: bool,
    /// The width of a line does not say what is an edge (one_width.rs).
    pub(super) widths: Widths,
    /// A shape was too full to look for holes in it.
    pub(super) is_passed: bool,
}

/// Whether two views may be of one part. A round end lies on the middle of its part, however small it is.
pub(super) fn belong(a: &Heap, b: &Heap) -> bool {
    let (p, q) = (&a.bounds, &b.bounds);
    let middle = |k: usize| near(p[k] + p[k + 2], q[k] + q[k + 2], 2.0);
    let beside = |k: usize| p[k + 2] < q[k] || q[k + 2] < p[k];
    let round = a.is_round() || b.is_round();
    line_up(p, q) || round && (0..2).any(|k| middle(k) && beside(1 - k))
}

/// The views that line up with each other, by their numbers from 0.
pub fn parts(shapes: &[Heap]) -> Vec<Vec<usize>> {
    let mut out: Vec<Vec<usize>> = Vec::new();
    for i in 0..shapes.len() {
        let mine = |part: &Vec<usize>| part.iter().any(|k| belong(&shapes[*k], &shapes[i]));
        let (with, mut rest): (Vec<_>, Vec<_>) = out.into_iter().partition(mine);
        let mut part = with.concat();
        part.push(i);
        part.sort_unstable();
        rest.push(part);
        out = rest;
    }
    out.sort();
    out
}

/// `1, 3 and 4`.
pub(super) fn listed(all: &[usize]) -> String {
    let all: Vec<String> = all.iter().map(|i| (i + 1).to_string()).collect();
    match all.as_slice() {
        [first @ .., last] if !first.is_empty() => format!("{} and {last}", first.join(", ")),
        _ => all.concat(),
    }
}

/// Which of these views line up. When none of them can be the front view of all the others they are not one part, and each two
/// that line up are named.
fn in_line(shapes: &[Heap], part: &[usize]) -> String {
    let fits = |i: &usize, k: &usize| i == k || belong(&shapes[*i], &shapes[*k]);
    let has_front = part.iter().any(|i| part.iter().all(|k| fits(i, k)));
    let more = "views of two parts can line up too";
    if part.len() == 2 {
        format!("views {} line up", listed(part))
    } else if has_front {
        format!("views {} line up ({more})", listed(part))
    } else {
        let after = |n: usize| part[n + 1..].iter().map(move |k| [part[n], *k]);
        let pairs = (0..part.len())
            .flat_map(after)
            .filter(|p| fits(&p[0], &p[1]));
        let mut all: Vec<String> = pairs.map(|p| listed(&p)).collect();
        let n = all.len();
        if n > LISTED {
            all.truncate(LISTED);
            all.push(format!("and {} more pairs", n - LISTED));
        }
        format!(
            "views {} are not those of one part, though these line up: {} ({more})",
            listed(part),
            all.join(", ")
        )
    }
}

/// How far apart two boxes are.
pub(super) fn gap(a: &[f64; 4], b: &[f64; 4]) -> f64 {
    let along = |k: usize| (a[k] - b[k + 2]).max(b[k] - a[k + 2]).max(0.0);
    along(0).hypot(along(1))
}

/// Whether the marks of a size are at places of this shape: a length at two of its ends, a round at its arc.
pub fn at_places(s: &Given, shape: &Heap) -> bool {
    match s.points.as_slice() {
        &[p, q] => {
            let k = way_of(p, q);
            let mut spots: Vec<P> = shape.lines.iter().flat_map(|l| [l.0, l.1]).collect();
            for c in &shape.arcs {
                spots.push(c.centre);
                spots.extend(c.extremes());
            }
            let met = |e: &P| spots.iter().any(|at| near(at[k], e[k], 0.5));
            met(&p) && met(&q)
        }
        all @ [_, _, _] if matches!(s.kind, Kind::Diameter | Kind::Radius) => {
            let on = |c: &Arc| all.iter().all(|p| near(dist(*p, c.centre), c.radius, 0.5));
            shape.arcs.iter().any(on)
        }
        _ => false,
    }
}

/// The shapes that a size may belong to: those that have its places, or else all, and of them the nearest.
pub fn owners(s: &Given, shapes: &[Heap]) -> Vec<usize> {
    if s.points.is_empty() {
        return Vec::new();
    }
    let mut all: Vec<usize> = (0..shapes.len())
        .filter(|i| at_places(s, &shapes[*i]))
        .collect();
    if all.is_empty() {
        all = (0..shapes.len()).collect();
    }
    let mine = bounds(&s.points);
    let far = |i: &usize| gap(&mine, &shapes[*i].bounds);
    let least = all.iter().map(far).fold(f64::INFINITY, f64::min);
    all.retain(|i| far(i) <= 1.25 * least + 1.0);
    all
}

/// The lines without those of the shapes that are left out, and without the middle lines and the like at them.
fn without(groups: &[Group], out: &[&Heap], kept: &[&Heap]) -> Vec<Group> {
    let within = |a: &[f64; 4], b: &[f64; 4], by: f64| {
        (0..2).all(|k| b[k] - by < a[k] && a[k + 2] < b[k + 2] + by)
    };
    let goes = |b: [f64; 4]| {
        let its = |h: &&Heap| {
            let touches = gap(&b, &h.bounds) < 1.0;
            within(&b, &h.bounds, 1.0) || touches && within(&b, &h.bounds, BEYOND)
        };
        out.iter().any(its) && !kept.iter().any(|h| gap(&b, &h.bounds) < 1.0)
    };
    let line = |l: &&Line| !goes(bounds(&[l.0, l.1]));
    let arc = |c: &&Arc| !goes(bounds(&c.extremes()));
    let left = |g: &Group| Group {
        lines: g.lines.iter().filter(line).copied().collect(),
        arcs: g.arcs.iter().filter(arc).copied().collect(),
        threads: g.threads.clone(),
        ..*g
    };
    groups.iter().map(left).collect()
}

/// The shapes on the sheet that may be views. None when the sizes point at no outlines. Their lines are not counted here: what is no
/// view goes first (#367), and a file has at most 8000 (rules.rs).
pub(super) fn shapes(groups: &[Group], sizes: &[Given], page: [f64; 4]) -> Vec<Heap> {
    match outlines(groups, sizes) {
        Ok(o) => {
            let all = heaps(&without_frame(o, groups, sizes, page).0);
            numbered(all, sizes, page)
        }
        Err(_) => Vec::new(),
    }
}

fn names(sizes: &[usize]) -> String {
    let all: Vec<String> = sizes.iter().map(|i| format!("{{{i}}}")).collect();
    all.join(", ")
}

impl Chosen {
    pub fn new(file: &File, turn: &Turn) -> Res<Self> {
        let d = &file.drawing;
        let page = bounds(&[[0.0, 0.0], turn.at([d.page.width, d.page.height])]);
        let sizes = marks(file, turn);
        let (groups, widths, is_passed) = settled(file, turn, &sizes, page);
        let shapes = shapes(&groups, &sizes, page);
        let mut out = Chosen {
            groups,
            skip: BTreeSet::new(),
            others: Vec::new(),
            told: Vec::new(),
            by_person: !file.picked.is_empty() || file.plate.is_some(),
            shapes,
            page,
            reading: None,
            across: false,
            widths,
            is_passed,
        };
        let made = if let Some(at) = file.plate {
            out.plate(file, &sizes, turn.at(at))
        } else if out.by_person {
            out.pick(file, &sizes)
        } else {
            out.no_views(file, &sizes);
            Ok(())
        };
        made.map_err(|why| out.not_looked(why))?;
        Ok(out)
    }

    fn at(&self, i: usize) -> String {
        format!("view {} {}", i + 1, place(self.shapes[i].bounds, self.page))
    }

    pub(super) fn leave(&mut self, gone: &[usize]) {
        let is_gone = |i: &usize| gone.contains(i);
        let (out, kept): (Vec<usize>, Vec<usize>) = (0..self.shapes.len()).partition(is_gone);
        let these =
            |all: &[usize]| -> Vec<&Heap> { all.iter().map(|i| &self.shapes[*i]).collect() };
        self.groups = without(&self.groups, &these(&out), &these(&kept));
    }

    fn pick(&mut self, file: &File, sizes: &[Given]) -> Res<()> {
        let n = self.shapes.len();
        if let Some(wrong) = file.picked.iter().find(|i| **i == 0 || **i > n) {
            let about = format!("view {wrong}; {}", self.list());
            return Err(stop(NOT_THERE, &about));
        }
        let gone: Vec<usize> = (0..n).filter(|i| !file.picked.contains(&(i + 1))).collect();
        let (mut others, mut nowhere) = (Vec::new(), Vec::new());
        for s in sizes {
            let owners = owners(s, &self.shapes);
            let out = owners.iter().filter(|i| gone.contains(i)).count();
            if s.points.is_empty() {
                nowhere.push(s.size);
            } else if out > 0 && out == owners.len() {
                others.push(s.size);
            } else if out > 0 {
                let about = format!("{}, at views {}", s.name(), listed(&owners));
                return Err(stop(EITHER, &about));
            }
        }
        if gone.is_empty() {
            // All that is on the sheet is one part, and a size without a place is for it.
            nowhere.clear();
        }
        self.skip = others.iter().chain(&nowhere).copied().collect();
        // The depth of a hole goes with the hole.
        let id = |i: &usize| file.dimensions[*i].id.as_str();
        let with: BTreeSet<&str> = self.skip.iter().map(id).collect();
        let whose = |i: &usize| {
            let owner = file.dimensions[*i].belongs_to.as_deref();
            owner.is_some_and(|o| with.contains(o))
        };
        let deep: Vec<usize> = (0..file.dimensions.len()).filter(whose).collect();
        self.skip.extend(deep);
        let is_other = |s: &&Given| self.skip.contains(&s.size);
        self.others = sizes.iter().filter(is_other).cloned().collect();
        if !gone.is_empty() {
            let views: Vec<String> = gone.iter().map(|i| self.at(*i)).collect();
            let its = if others.is_empty() {
                String::new()
            } else {
                format!(
                    ", with {} of the sizes ({}), which become parameters all the same when they are ticked",
                    others.len(),
                    names(&others)
                )
            };
            let text = format!("{NOT_CHOSEN}{}{its}", views.join(", "));
            self.told.push(text);
        }
        self.no_place(&nowhere);
        self.leave(&gone);
        Ok(())
    }

    /// Names the sizes that are left out because nobody knows whose they are.
    pub(super) fn no_place(&mut self, sizes: &[usize]) {
        if !sizes.is_empty() {
            let what = "which have no place on the drawing, so that nobody knows whether they are for this part";
            self.told.push(format!("{}, {what}", names(sizes)));
        }
    }

    /// All views with their numbers, and which of them line up.
    pub(super) fn list(&self) -> String {
        let n = self.shapes.len();
        let mut all: Vec<String> = (0..n.min(LISTED)).map(|i| self.at(i)).collect();
        if n > LISTED {
            all.push(format!("and {} more", n - LISTED));
        }
        let parts = parts(&self.shapes);
        let together = parts.iter().filter(|p| p.len() > 1);
        all.extend(together.map(|p| in_line(&self.shapes, p)));
        format!("on the sheet are {n}: {}", all.join("; "))
    }

    /// A refusal because of the views says which ones are on the sheet. With several parts on it nothing else is worth
    /// saying before the person has chosen one.
    pub(super) fn with_views(&self, why: Stop) -> Stop {
        let about_sheet = [
            NO_PROJECTION,
            "a drawing without a unit",
            "a shape as wide as the page",
        ];
        let about_views = [NO_LINE_UP, SMALL_SHAPE, "two views on the same side"];
        let rule = why.rule.as_str();
        if self.shapes.len() < 2 || about_sheet.contains(&rule) {
            why
        } else if about_views.contains(&rule) {
            let before = if why.about.is_empty() {
                String::new()
            } else {
                format!("{}; ", why.about)
            };
            stop(rule, &format!("{before}{}", self.list()))
        } else if !self.by_person && self.told.is_empty() && parts(&self.shapes).len() > 1 {
            stop(NO_LINE_UP, &self.list())
        } else {
            why
        }
    }
}

/// The numbers in what the person typed, such as `1, 3`: none when it is empty, an error when it says anything else.
pub fn typed(text: &str) -> Result<Vec<usize>, String> {
    let pieces = text.split(|c: char| c.is_whitespace() || ",;+".contains(c));
    let pieces = pieces.filter(|p| !p.is_empty() && !p.eq_ignore_ascii_case("and"));
    let number = |p: &str| p.parse::<usize>().ok().filter(|n| (1..1000).contains(n));
    let all: Option<Vec<usize>> = pieces.map(number).collect();
    all.ok_or_else(|| {
        "Type only the numbers of the views, such as 1, 3. You are told them when it is not clear which views belong together.".into()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_typed_is_numbers_and_nothing_else() {
        assert_eq!(typed(" "), Ok(vec![]));
        for text in ["1, 3", "1 3", "1 and 3", "1;3"] {
            assert_eq!(typed(text), Ok(vec![1, 3]), "{text}");
        }
        for text in ["0", "1-3", "front", "-1", "1.5"] {
            assert!(typed(text).is_err(), "{text}");
        }
    }

    #[test]
    fn views_are_listed_in_words() {
        assert_eq!(listed(&[0]), "1");
        assert_eq!(listed(&[0, 2, 4]), "1, 3 and 5");
    }
}
