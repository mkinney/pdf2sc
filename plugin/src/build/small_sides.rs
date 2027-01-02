//! Sides that are drawn smaller than two places that the builder takes as one (#78): a slant of a tenth of a mm on a thin bar, a small
//! cut corner, a view that is hardly wider than its lines. In a file whose lines meet exactly they are no accident. Such a sheet is
//! looked at larger, so that all limits of the builder are smaller on it; or the side is made straight, and that is said.
//! Provenance: original code; plane geometry. What is taken as one place is explained in docs/decisions/78-nothing-left-out.md.

use super::given::Turn;
use super::heaps::Heap;
use super::in_pieces::whole_sides;
use super::over::other_lines;
use super::page::{Arc, Group, Line, P, TOUCH, View, dist, outlines};
use super::pictures::pictures;
use super::plate_side::hidden;
use super::scale::on_part;
use super::views::{Chosen, marks};
use crate::file::{Dimension, File, Kind};

/// Points: less is the rounding of a file, also of one that is exact.
const LEAST: f64 = 0.025;
/// Points: in an exact file the ends of two lines that meet are not further apart, and a level line is level to this.
pub(super) const EXACT: f64 = 0.004;
/// Points: the places of a size have two digits after the point.
const WRITTEN: f64 = 0.011;
/// Points: so long the smallest side is on the larger sheet, clear of each limit of the builder.
const CLEAR: f64 = 2.0;
/// Times: a sheet is not looked at larger than this. The rounding of its file grows too.
const MOST: f64 = 32.0;
/// With more such sides it is a drawing of something else, such as letters or a thread.
pub(super) const MANY: usize = 24;

/// What is drawn so small.
#[derive(Clone, Debug)]
pub struct Small {
    /// Points: the smallest of them.
    least: f64,
    /// The sides whose ends would become one place, in the view between these bounds.
    sides: Vec<(Line, [f64; 4])>,
    /// The bounds of all views.
    views: Vec<[f64; 4]>,
}

/// How far a side goes along the paper's x and its y.
pub(super) fn reach((a, b): &Line) -> [f64; 2] {
    [(a[0] - b[0]).abs(), (a[1] - b[1]).abs()]
}

/// How far a side may go at most to be small in the view between these bounds: on a thin view the long ones are short too.
fn most(b: [f64; 4]) -> f64 {
    TOUCH.min((b[2] - b[0]).min(b[3] - b[1]) * 0.45)
}

fn is_small(by: f64, bounds: [f64; 4]) -> bool {
    (LEAST..most(bounds)).contains(&by)
}

/// Whether this end is exactly that of another line, or lies on one.
fn meets(p: P, own: usize, all: &[Line]) -> bool {
    all.iter().enumerate().any(|(i, (a, b))| {
        let way = [b[0] - a[0], b[1] - a[1]];
        let square = (way[0] * way[0] + way[1] * way[1]).max(1e-12);
        let t = ((p[0] - a[0]) * way[0] + (p[1] - a[1]) * way[1]) / square;
        let t = t.clamp(0.0, 1.0);
        i != own && dist(p, [a[0] + way[0] * t, a[1] + way[1] * t]) < EXACT
    })
}

/// The small sides of one view. None when its lines are not exact: then nobody can say what is a side and what is rounding.
fn sides_of(shape: &Heap) -> Option<Vec<Line>> {
    let b = shape.bounds;
    // Pieces of a curve are one side. On a thin view the corners of a hexagon look like such pieces.
    let thin = most(b) < TOUCH;
    let all = if thin {
        shape.lines.clone()
    } else {
        whole_sides(&shape.lines)
    };
    let level = all.iter().map(|l| (reach(l)[0].min(reach(l)[1]), reach(l)));
    let level = level.filter(|(off, [x, y])| *off < LEAST && x.max(*y) >= most(b));
    let offs: Vec<f64> = level.map(|(off, _)| off).collect();
    let exact = offs.iter().filter(|off| **off < EXACT).count();
    if exact < 2 || (offs.len() - exact) * 4 > exact {
        return None;
    }
    // The end of a thin view is no small side of it: that the whole view is thin is known.
    let is_end = |l: &Line| {
        let by = reach(l);
        (0..2).any(|k| by[1 - k] < EXACT && b[k + 2] - b[k] - by[k] < EXACT)
    };
    let small = |(i, l): &(usize, &Line)| {
        let on = [l.0, l.1].iter().all(|p| meets(*p, *i, &all));
        on && !is_end(l) && reach(l).into_iter().any(|by| is_small(by, b))
    };
    let small = all.iter().enumerate().filter(small);
    Some(small.map(|(_, l)| *l).collect())
}

/// What is drawn so small on this sheet, or None when nothing is. A picture and a page that the person has turned have no exact places.
pub fn small(file: &File) -> Option<Small> {
    if file.drawing.turn != 0.0 || file.drawing.is_picture() || file.plate.is_some() {
        return None;
    }
    let turn = Turn::new(0.0).ok()?;
    let chosen = Chosen::new(file, &turn).ok()?;
    // The short steps of a curve in a picture that is left out are no sides of the part (#637).
    let left_out = if chosen.by_person {
        Vec::new()
    } else {
        pictures(&chosen.shapes, &marks(file, &turn))
    };
    let (mut sides, mut least) = (Vec::new(), f64::INFINITY);
    for (i, shape) in chosen.shapes.iter().enumerate() {
        if left_out.contains(&i) {
            continue;
        }
        let Some(its) = sides_of(shape) else { continue };
        let b = shape.bounds;
        // A whole view that is as thin has its two edges in one place.
        let thin = (b[2] - b[0]).min(b[3] - b[1]);
        if (LEAST..2.0 * TOUCH).contains(&thin) {
            least = least.min(thin);
        }
        for side in its {
            let small = reach(&side).into_iter().filter(|by| is_small(*by, b));
            least = small.fold(least, f64::min);
            sides.push((side, b));
        }
    }
    (least.is_finite() && sides.len() <= MANY).then_some(Small {
        least,
        sides,
        views: chosen.shapes.iter().map(|s| s.bounds).collect(),
    })
}

/// The points of a file that lie on the page, each changed by `go`. The place beside the tip of an arrow stays one point away.
fn each_point(file: &mut File, go: &dyn Fn(P) -> P) {
    let to = |p: &mut P| *p = go(*p);
    for g in file.drawing.lines.iter_mut().flatten() {
        for l in &mut g.lines {
            let [a, b] = [go([l[0], l[1]]), go([l[2], l[3]])];
            *l = [a[0], a[1], b[0], b[1]];
        }
        for c in &mut g.arcs {
            [c[0], c[1]] = go([c[0], c[1]]);
        }
    }
    for d in &mut file.dimensions {
        d.points.iter_mut().for_each(to);
    }
    for u in &mut file.unusable {
        u.places().for_each(to);
    }
    for ends in file.unread.iter_mut().flatten() {
        ends.iter_mut().for_each(to);
    }
    for b in &mut file.unexplained {
        let [low, high] = [go([b[0], b[1]]), go([b[2], b[3]])];
        *b = [low[0], low[1], high[0], high[1]];
    }
    for [tip, back] in &mut file.arrows {
        let off = [back[0] - tip[0], back[1] - tip[1]];
        *tip = go(*tip);
        *back = [tip[0] + off[0], tip[1] + off[1]];
    }
    for corners in &mut file.signs {
        corners.iter_mut().for_each(to);
    }
    file.in_cells.iter_mut().flatten().for_each(to);
    if let Some(s) = &mut file.drawing.scale {
        to(&mut s.from);
        to(&mut s.to);
    }
}

/// How many lines, whole rounds and other rounds a view shows, and how many hidden ones of each.
fn kinds(shape: &Heap, groups: &[Group]) -> [usize; 6] {
    let of = |lines: &[Line], arcs: &[Arc]| {
        let whole = arcs.iter().filter(|c| c.whole()).count();
        [lines.len(), whole, arcs.len() - whole]
    };
    let (lines, arcs) = hidden(shape, groups);
    let ([a, b, c], [d, e, f]) = (of(&shape.lines, &shape.arcs), of(&lines, &arcs));
    [a, b, c, d, e, f]
}

/// How many lines and rounds of another width a view has that belong to no size (over.rs).
fn told_of<'a>(chosen: &'a Chosen, file: &File) -> impl Fn(&Heap) -> usize + 'a {
    let sizes = Turn::new(0.0).map(|turn| marks(file, &turn));
    let sizes = sizes.unwrap_or_default();
    move |shape| {
        let view = View::new(shape.lines.clone(), &shape.arcs);
        outlines(&chosen.groups, &sizes).map_or(0, |outline| {
            let all = (chosen.groups.as_slice(), outline.width);
            let (lines, arcs) = other_lines(all, &view, &sizes, &[], false);
            lines.len() + arcs.len()
        })
    }
}

/// Whether each view of a sheet is there on the page that is `by` times as large, with the same lines, rounds and hidden ones in number
/// and kind. One that is a mark on the sheet may be a view there. And no line is passed over there that the sheet has a row about.
pub fn shows_the_same(file: &File, larger: &File, by: f64) -> bool {
    let chosen = |file| Chosen::new(file, &Turn::new(0.0).ok()?).ok();
    let (Some(one), Some(other)) = (chosen(file), chosen(larger)) else {
        return false;
    };
    let (on_one, on_other) = (told_of(&one, file), told_of(&other, larger));
    one.shapes.iter().all(|a| {
        let is = |b: &Heap| {
            let same = |k: usize| (a.bounds[k] * by - b.bounds[k]).abs() < EXACT * by;
            (0..4).all(same)
                && kinds(a, &one.groups) == kinds(b, &other.groups)
                && on_one(a) <= on_other(b)
        };
        other.shapes.iter().any(is)
    })
}

impl Small {
    /// The same sheet on a larger page. Each number stays as it is, and so does the part: only what counts as one place is less. What
    /// each line is was settled at the size of the sheet (settled.rs). None when the views do not show the same there.
    pub fn larger(&self, file: &File) -> Option<File> {
        let by = (CLEAR / self.least).clamp(2.0, MOST);
        let mut out = file.clone();
        out.drawing.larger = Some(by);
        each_point(&mut out, &|p| [p[0] * by, p[1] * by]);
        for c in out
            .drawing
            .lines
            .iter_mut()
            .flatten()
            .flat_map(|g| &mut g.arcs)
        {
            c[2] *= by;
        }
        // What the title block says of the paper is so many times as large as well.
        let title = &mut out.drawing.title_block;
        if let Some((paper, part)) = title
            .scale
            .as_deref()
            .and_then(|t| t.trim().split_once(':'))
            && let Ok(paper) = paper.trim().parse::<f64>()
        {
            title.scale = Some(format!("{}:{part}", paper * by));
        }
        let page = &mut out.drawing.page;
        (page.width, page.height) = (page.width * by, page.height * by);
        shows_the_same(file, &out, by).then_some(out)
    }

    /// The sides that are aslant: a small step is no line that is a little aslant.
    fn slanted(&self) -> impl Iterator<Item = &(Line, [f64; 4])> {
        let aslant = |(l, _): &&(Line, [f64; 4])| reach(l).into_iter().all(|by| by > EXACT);
        self.sides.iter().filter(aslant)
    }

    /// The same sheet with each of these slanted sides straight: both ends at the place that lies further out in the view, and the
    /// edge that another view shows for it goes there too. A size of which that moves one end is no size of the part any more: its
    /// text is handed back. None without a slanted side.
    pub fn straight(&self, file: &File) -> Option<(File, Vec<String>)> {
        let mut moves: Vec<(usize, f64, f64)> = Vec::new();
        for ((a, b), bounds) in self.slanted() {
            for k in 0..2 {
                let (low, high) = (a[k].min(b[k]), a[k].max(b[k]));
                if is_small(high - low, *bounds) {
                    let out = low - bounds[k] < bounds[k + 2] - high;
                    moves.push(if out { (k, high, low) } else { (k, low, high) });
                    moves.extend(self.edges(file, high - low));
                }
            }
        }
        if moves.is_empty() {
            return None;
        }
        let mut out = file.clone();
        each_point(&mut out, &|mut p| {
            for (k, from, to) in &moves {
                if (p[*k] - from).abs() < WRITTEN {
                    p[*k] = *to;
                }
            }
            p
        });
        for g in out.drawing.lines.iter_mut().flatten() {
            g.lines.retain(|l| dist([l[0], l[1]], [l[2], l[3]]) > EXACT);
        }
        let long = |d: &Dimension| {
            d.points
                .first()
                .zip(d.points.last())
                .map(|(a, b)| dist(*a, *b))
        };
        let mut gone = Vec::new();
        let mut old = file.dimensions.iter().map(long);
        out.dimensions.retain(|d| {
            let same = match (old.next().flatten(), long(d)) {
                (Some(old), Some(new)) if d.kind == Kind::Length => (old - new).abs() < WRITTEN,
                _ => true,
            };
            if !same {
                gone.push(d.text.clone().unwrap_or_default());
            }
            same
        });
        Some((out, gone))
    }

    /// Where the other views show the edge of a side that goes so far aside: along the whole view, so far from its end. Each: along
    /// which axis it moves, from where, to where.
    fn edges(&self, file: &File, aside: f64) -> Vec<(usize, f64, f64)> {
        let mut out = Vec::new();
        for l in file.drawing.lines.iter().flatten().flat_map(|g| &g.lines) {
            for (b, k) in self.views.iter().flat_map(|b| [(b, 0), (b, 1)]) {
                let ends = [l[1 - k].min(l[3 - k]), l[1 - k].max(l[3 - k])];
                let whole =
                    (ends[0] - b[1 - k]).abs() < EXACT && (ends[1] - b[3 - k]).abs() < EXACT;
                if !whole || (l[k] - l[k + 2]).abs() > EXACT {
                    continue;
                }
                let to = [b[k], b[k + 2]].into_iter();
                let to = to.filter(|to| ((l[k] - to).abs() - aside).abs() < EXACT);
                out.extend(to.map(|to| (k, l[k], to)));
            }
        }
        out
    }

    /// Which sides these are, for a person: in which view, by its place on the sheet, and how far each goes aside.
    pub fn told(&self, file: &File) -> String {
        words(file, self.sides.iter())
    }

    /// The same of the slanted ones alone, for who wants no guess. None when there is none.
    pub fn asked(&self, file: &File) -> Option<String> {
        Some(words(file, self.slanted())).filter(|t| !t.is_empty())
    }
}

/// Where these sides are: each with its view between these bounds, and how far it goes aside on the paper.
pub(super) fn words<'a>(file: &File, sides: impl Iterator<Item = &'a (Line, [f64; 4])>) -> String {
    let page = [0.0, 0.0, file.drawing.page.width, file.drawing.page.height];
    let times = file.drawing.larger.unwrap_or(1.0);
    let mut all: Vec<String> = Vec::new();
    for ((a, b), bounds) in sides {
        let by = reach(&(*a, *b)).into_iter().filter(|by| *by > EXACT);
        let by = by.fold(f64::INFINITY, f64::min) / times;
        let [x, y] = [0, 1].map(|k| (a[k].min(b[k]) - bounds[k]).max(0.0));
        let text = format!(
            "in the view {}, <{x:.2}> from its left end and <{y:.2}> from its upper end, {by:.2} points of the paper aslant",
            super::frame::place(*bounds, page)
        );
        if !all.contains(&text) {
            all.push(text);
        }
    }
    all.truncate(4);
    on_part(&all.join("; "), &file.drawing)
}
