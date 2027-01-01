//! Lines that belong together, and what stands beside the views (#78): nothing that may be a view of the part is left out in
//! silence. What lines up with a view is one, however small it is; a closed shape that nobody can place is a question.
//! Provenance: original code; plane geometry.

use super::closed::closed_shapes;
use super::frame::{SMALL, encloses_nothing, frame, from_line, hangs_on_frame, place};
use super::left_lines::{Left, Shape};
use super::meets::{NOTHING, wider};
use super::page::{Arc, Bounds, Group, Line, P, TOUCH, View, bounds, near};
use super::signs::is_of_frame;
use super::title_block::Block;
use super::views::SMALL_SHAPE;
use super::{Given, Res, stop};

/// More views than a part has sides that a sheet shows are refused later (sides.rs).
const SIDES: usize = 5;
/// A share of the page: as wide as the frame of the sheet.
const WIDE: f64 = 0.9;
/// Points: the head of an arrow that is drawn as a closed shape is not longer, as ARROW (over.rs) with the width of its lines.
const HEAD: f64 = 12.0;

/// The place of the lines with long and short pieces among the other kinds (`no_other_view`).
const CHAIN: usize = 2;

/// Whether a level or upright line goes over a view, or along its side, from one side to the other: of a line with long and short
/// pieces that is a middle line, also of half a view.
fn goes_over((a, b): &Line, v: &View) -> bool {
    let own = [v.x0, v.y0, v.x1, v.y1];
    (0..2).any(|k| {
        let across = 1 - k;
        near(a[across], b[across], 0.3)
            && a[k].min(b[k]) < own[k] + TOUCH
            && own[k + 2] - TOUCH < a[k].max(b[k])
            && own[across] - TOUCH < a[across]
            && a[across] < own[across + 2] + TOUCH
    })
}

/// Lines and arcs whose boxes touch each other.
#[derive(Clone)]
pub struct Heap {
    pub bounds: Bounds,
    pub lines: Vec<Line>,
    pub arcs: Vec<Arc>,
}

/// Whether two boxes begin and end at the same places along the paper's x or y, one beside the other.
pub fn line_up(a: &Bounds, b: &Bounds) -> bool {
    let same = |k: usize| near(a[k], b[k], 1.0) && near(a[k + 2], b[k + 2], 1.0);
    let beside = |k: usize| a[k + 2] < b[k] || b[k + 2] < a[k];
    (0..2).any(|k| same(k) && beside(1 - k))
}

/// Points: so near at a view the lines of a boss begin, when the edge under them was drawn over their ends.
const BESIDE: f64 = 3.0;

/// Whether a box touches the one of a view, or nearly so.
fn is_beside(view: &Bounds, b: &Bounds) -> bool {
    (0..2).all(|k| view[k] - BESIDE < b[k + 2] && b[k] - BESIDE < view[k + 2])
}

pub fn heaps(group: &Group) -> Vec<Heap> {
    let lines = group.lines.iter().map(|l| Heap {
        bounds: bounds(&[l.0, l.1]),
        lines: vec![*l],
        arcs: Vec::new(),
    });
    let arcs = group.arcs.iter().map(|c| Heap {
        bounds: bounds(&c.extremes()),
        lines: Vec::new(),
        arcs: vec![*c],
    });
    let touch =
        |a: &Bounds, b: &Bounds| (0..2).all(|k| a[k] - 1.0 < b[k + 2] && b[k] - 1.0 < a[k + 2]);
    // Each heap is the other way round until the end: a new line goes before the others, and thousands are not moved for it each time.
    let mut out: Vec<Heap> = Vec::new();
    for mut mine in lines.chain(arcs) {
        while let Some(i) = out.iter().position(|h| touch(&h.bounds, &mine.bounds)) {
            let mut other = out.remove(i);
            let (a, b) = (mine.bounds, other.bounds);
            mine.bounds = [
                a[0].min(b[0]),
                a[1].min(b[1]),
                a[2].max(b[2]),
                a[3].max(b[3]),
            ];
            other.lines.append(&mut mine.lines);
            other.arcs.append(&mut mine.arcs);
            (mine.lines, mine.arcs) = (other.lines, other.arcs);
        }
        out.push(mine);
    }
    for heap in &mut out {
        heap.lines.reverse();
        heap.arcs.reverse();
    }
    out
}

impl Heap {
    pub fn size(&self) -> f64 {
        let b = self.bounds;
        (b[2] - b[0]).max(b[3] - b[1])
    }

    /// Whether a whole circle goes around all of it.
    pub fn is_round(&self) -> bool {
        let size = self.size();
        let around = |c: &Arc| c.whole() && near(2.0 * c.radius, size, 1.0);
        self.arcs.iter().any(around)
    }

    /// Whether it is larger than the marks of a sheet, so that it is a view wherever it stands.
    pub fn is_large(&self) -> bool {
        self.size() > SMALL
    }

    pub fn many(&self) -> usize {
        self.lines.len() + self.arcs.len()
    }

    /// Whether each end meets something else, as in the outline of a view. An arrow or a letter has loose ends.
    pub fn closed(&self) -> bool {
        self.loose() == 0
    }

    /// Whether something in it goes around: a whole circle, or three lines or more that meet others at both ends. The lines of
    /// a size do not, also when they are as wide as an outline.
    pub fn goes_around(&self) -> bool {
        self.arcs.iter().any(Arc::whole) || self.many() >= self.loose() + 3
    }

    /// How many lines and arcs have an end that meets nothing.
    fn loose(&self) -> usize {
        let straight = self.lines.iter().map(|l| (vec![*l], [l.0, l.1]));
        let round = self.arcs.iter().filter(|c| !c.whole());
        let all: Vec<(Vec<Line>, [P; 2])> = straight
            .chain(round.map(|c| (c.pieces(), c.ends())))
            .collect();
        // The box of each says at once of most that they are far from a place: a file can have thousands.
        let boxes: Vec<Bounds> = all
            .iter()
            .map(|(lines, _)| bounds(&lines.iter().flat_map(|l| [l.0, l.1]).collect::<Vec<P>>()))
            .collect();
        let close = |b: &Bounds, p: P| {
            b[0] - TOUCH <= p[0]
                && p[0] <= b[2] + TOUCH
                && b[1] - TOUCH <= p[1]
                && p[1] <= b[3] + TOUCH
        };
        let met = |i: usize, p: P| {
            let others = boxes.iter().enumerate();
            let mut others = others.filter(|(k, b)| *k != i && close(b, p));
            others.any(|(k, _)| all[k].0.iter().any(|l| from_line(p, *l) < TOUCH))
        };
        let ends = |i: &usize| all[*i].1.iter().all(|p| met(*i, *p));
        (0..all.len()).filter(|i| !ends(i)).count()
    }
}

fn wide(h: &Heap, page: Bounds) -> bool {
    h.bounds[2] - h.bounds[0] >= WIDE * (page[2] - page[0])
}

/// The heaps that may be views, from left to right and from above: so they have their numbers for the person.
pub fn numbered(mut all: Vec<Heap>, page: Bounds) -> Vec<Heap> {
    all.retain(|h| {
        !encloses_nothing(&h.lines, &h.arcs) && !wide(h, page) && (h.size() > SMALL || h.closed())
    });
    all.sort_by(|a, b| {
        let [a, b] = [a, b].map(|h| [h.bounds[0].round(), h.bounds[1]]);
        a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1]))
    });
    all
}

/// The heaps that are views; what the others are is counted in `left`, or it is a question.
pub fn views_among(all: Vec<Heap>, page: Bounds, left: &mut Left) -> Res<Vec<Heap>> {
    let (nothing, shapes): (Vec<Heap>, Vec<Heap>) = all
        .into_iter()
        .partition(|h| encloses_nothing(&h.lines, &h.arcs));
    left.single += nothing.iter().map(Heap::many).sum::<usize>();
    if let Some(h) = shapes.iter().find(|h| wide(h, page)) {
        return Err(stop("a shape as wide as the page", &place(h.bounds, page)));
    }
    let (mut views, small): (Vec<Heap>, Vec<Heap>) = shapes.into_iter().partition(Heap::is_large);
    let large: Vec<Bounds> = views.iter().map(|h| h.bounds).collect();
    for h in small {
        // Where all is small there is no large view to line up with, and each closed shape is a view.
        if large.iter().any(|b| line_up(b, &h.bounds)) || large.is_empty() && h.closed() {
            views.push(h);
        } else if h.closed() {
            let at = place(h.bounds, page);
            return Err(stop(SMALL_SHAPE, &at));
        } else if large.iter().any(|b| is_beside(b, &h.bounds)) {
            left.at_view += h.many();
        } else {
            left.small += h.many();
        }
    }
    Ok(views)
}

/// The head of an arrow that is drawn closed, as a triangle: not longer than an arrow, and a line that closes nothing by
/// itself ends in it and goes on beyond it for more than its length: a dimension line or a leader. It can be no view of the part.
fn is_head(b: &Bounds, lines: &[Line]) -> bool {
    let size = (b[2] - b[0]).max(b[3] - b[1]);
    let within = |p: &P| (0..2).all(|k| b[k] - TOUCH < p[k] && p[k] < b[k + 2] + TOUCH);
    let leaves = |p: &P| (0..2).any(|k| p[k] < b[k] - size || b[k + 2] + size < p[k]);
    let ends_here = |(from, to): &Line| within(from) && leaves(to) || within(to) && leaves(from);
    size <= HEAD && lines.iter().any(ends_here)
}

/// Which of these can be a view with a gap in it: together, all that stands on one side of a view and goes no further along it lines
/// up with that view. Lines in one direction, such as the marks of a frame, do not.
fn open_views(all: &[Heap], views: &[View]) -> Vec<bool> {
    let mut out = vec![false; all.len()];
    for v in views {
        let own = [v.x0, v.y0, v.x1, v.y1];
        for (k, before) in [(0, true), (0, false), (1, true), (1, false)] {
            let beside = |b: &Bounds| {
                let within = own[k] - 1.0 < b[k] && b[k + 2] < own[k + 2] + 1.0;
                let across = if before {
                    b[3 - k] < own[1 - k]
                } else {
                    own[3 - k] < b[1 - k]
                };
                within && across
            };
            let mine = || all.iter().filter(|h| beside(&h.bounds));
            let together = mine().map(|h| h.bounds).fold(NOTHING, wider);
            let lines: Vec<Line> = mine().flat_map(|h| h.lines.iter().copied()).collect();
            let arcs: Vec<Arc> = mine().flat_map(|h| h.arcs.iter().copied()).collect();
            if line_up(&own, &together) && !encloses_nothing(&lines, &arcs) {
                for (open, h) in out.iter_mut().zip(all) {
                    *open |= beside(&h.bounds);
                }
            }
        }
    }
    out
}

/// A view that is drawn in another kind of line than the others, or that hangs on the frame of the sheet, is none for the
/// builder: that is a question. A closed shape in line with no view is counted in `left`, when it can be a view: the
/// closed head of an arrow is none. `gone`: the lines that were taken for the frame. `aside`: the sizes that the builder does not go by.
pub fn no_other_view(
    (groups, [sizes, aside]): (&[Group], [&[Given]; 2]),
    outline: &Group,
    gone: &Group,
    views: &[View],
    page: Bounds,
    left: &mut Left,
) -> Res<()> {
    let all_groups = groups;
    let kind = |g: &Group| (g.width, g.dash, g.chain);
    // One shape can have lines in two widths.
    let others = [(false, false), (true, false), (true, true)].map(|how| {
        let like = |g: &&Group| (g.dash, g.chain) == how && kind(g) != kind(outline);
        groups.iter().filter(like).collect::<Vec<_>>()
    });
    // What lies inside of a view is looked at with that view.
    let inside = |b: &Bounds| {
        let has = |v: &View| v.holds(&[b[0], b[1]]) && v.holds(&[b[2], b[3]]);
        views.iter().any(has)
    };
    let around = |b: &Bounds| {
        let has = |v: &View| b[0] < v.x0 && b[1] < v.y0 && v.x1 < b[2] && v.y1 < b[3];
        views.iter().any(has)
    };
    let view = |b: &&Bounds| {
        let beside = |v: &View| line_up(&[v.x0, v.y0, v.x1, v.y1], b);
        views.iter().any(beside) && !inside(b)
    };
    let find = |groups: &[&Group], rule: &str| {
        let Some(found) = closed_shapes(groups) else {
            let rule = "more lines close to each other than the builder can look through";
            return Err(stop(rule, ""));
        };
        if let Some(b) = found.whole.iter().chain(&found.parts).find(view) {
            return Err(stop(rule, &place(*b, page)));
        }
        // Without the lines of a size that touch it and go on beyond the view beside it. What goes around a view is a frame, and
        // two of its marks can stand in line with the view.
        let strips = views
            .iter()
            .flat_map(|v| [(0, v.x0, v.x1), (1, v.y0, v.y1)]);
        for (k, low, high) in strips.filter(|_| views.len() <= SIDES) {
            if let Some(b) = found.between(k, low, high, &around).iter().find(view) {
                return Err(stop(rule, &place(*b, page)));
            }
        }
        Ok(found)
    };
    let mut hangs = Group::default();
    let sheet = frame(all_groups, sizes, page);
    for (n, groups) in others.into_iter().enumerate() {
        let mut found = find(&groups, "a view in another kind of line")?;
        let lines = [&found.loose.lines[..], &found.others.lines[..]].concat();
        let may_be_a_view = |b: &Bounds| !inside(b) && !is_head(b, &lines);
        for b in std::mem::take(&mut found.whole) {
            if !may_be_a_view(&b) {
                continue;
            }
            let shape = Shape {
                bounds: b,
                around_a_view: around(&b),
            };
            match sheet.filter(|(frame, _)| is_of_frame(&b, frame, views)) {
                Some(frame) => left.blocks.push(Block {
                    shape,
                    pieces: found.pieces_of(&b),
                    frame,
                    counted: false,
                }),
                None => left.shapes.push(shape),
            }
        }
        // Full lines only: a middle line that ends at the frame carries nothing.
        if n == 0 {
            (found.loose, hangs) = hangs_on_frame(&found.loose, all_groups, [sizes, aside], page);
        }
        if n == CHAIN {
            let over = |l: &Line| views.iter().any(|v| goes_over(l, v));
            found.loose.lines.retain(|l| !over(l));
        }
        left.loose.lines.append(&mut found.loose.lines);
        left.loose.arcs.append(&mut found.loose.arcs);
    }
    let rule = "a view that touches the frame of the sheet";
    let mut found = find(&[gone, &hangs], rule)?;
    // Its lines are counted as those of the sheet, and it has to be known all the same.
    for b in std::mem::take(&mut found.whole) {
        left.blocks.extend(sheet.map(|frame| Block {
            shape: Shape {
                bounds: b,
                around_a_view: around(&b),
            },
            pieces: found.pieces_of(&b),
            frame,
            counted: true,
        }));
    }
    let hangs = heaps(&hangs);
    let open = open_views(&hangs, views);
    for (mut h, open) in hangs.into_iter().zip(open) {
        if open {
            left.loose.lines.append(&mut h.lines);
            left.loose.arcs.append(&mut h.arcs);
        } else {
            left.frame += h.many();
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn group(lines: &[[f64; 4]]) -> Group {
        Group {
            lines: lines.iter().map(|l| ([l[0], l[1]], [l[2], l[3]])).collect(),
            ..Group::default()
        }
    }

    #[test]
    fn a_letter_and_an_arrow_are_not_closed() {
        let heap = |lines: &[[f64; 4]]| heaps(&group(lines)).remove(0);
        let letter = [[0.0, 0.0, 8.0, 0.0], [4.0, 0.0, 4.0, 9.0]];
        assert!(!heap(&letter).closed());
        let arrow = [[0.0, 0.0, 8.0, 0.0], [0.0, 0.0, 0.0, 9.0]];
        assert!(!heap(&arrow).closed());
        let roof = [
            [0.0, 0.0, 8.0, 0.0],
            [8.0, 0.0, 4.0, 9.0],
            [4.0, 9.0, 0.0, 0.0],
        ];
        assert!(heap(&roof).closed());
    }

    /// A closed triangle at the end of a dimension line is its head, and a small closed shape that no line ends in may be a view.
    #[test]
    fn the_closed_head_of_an_arrow_is_no_shape_that_may_be_a_view() {
        let head = [230.0, 380.6, 238.0, 383.4];
        let line = ([230.0, 382.0], [374.0, 382.0]);
        assert!(is_head(&head, &[line]));
        let slanted = ([236.0, 382.0], [300.0, 300.0]);
        assert!(is_head(&head, &[slanted]));
        assert!(!is_head(&head, &[]), "no line ends in it");
        let past = ([100.0, 390.0], [374.0, 390.0]);
        assert!(!is_head(&head, &[past]), "a line that passes by");
        let short = ([234.0, 382.0], [240.0, 382.0]);
        assert!(!is_head(&head, &[short]), "a stroke of a letter");
        let large = [230.0, 370.0, 260.0, 395.0];
        assert!(!is_head(&large, &[line]), "larger than an arrow");
    }
}
