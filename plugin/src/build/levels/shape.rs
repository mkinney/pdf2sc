//! From full boxes to areas (#362): seen from one of the views the part has one height in each cell. Equal heights that hang together are
//! one area, and each area is made for itself: raised from the area around it, or cut down from the highest one beside it. What another
//! view sees right through is cut from there.
//! Provenance: original code.

use super::super::{Res, stop};
use super::fit::Boxes;
use super::grid::Net;

pub const UNDERCUT: &str = "a place that is wider below than above";
pub const BLIND_SIDE: &str = "a hole or a pocket from the side that ends inside";
pub const ROOTS: &str = "a round or slanted edge where two walls meet";

/// Heights are counted in places of the net from the far side of the part.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum What {
    Body { to: usize },
    Raise { from: usize, to: usize },
    Lower { from: usize, to: usize },
    Through,
}

/// One feature: the cells of a view that it is made of.
#[derive(Clone, Debug)]
pub struct Act {
    pub view: usize,
    pub cells: Vec<bool>,
    pub what: What,
}

pub struct Shape {
    pub acts: Vec<Act>,
    /// The corners that are cut through all that they pass, by their number in the net.
    pub corners: Vec<usize>,
}

impl Shape {
    /// How much there is to make.
    pub fn many(&self) -> usize {
        self.acts.len() + self.corners.len()
    }
}

/// The cells of a view.
#[derive(Clone, Copy)]
pub struct Cells(pub [usize; 2]);

impl Cells {
    pub fn all(self) -> impl Iterator<Item = [usize; 2]> {
        let [wide, high] = self.0;
        (0..high).flat_map(move |j| (0..wide).map(move |i| [i, j]))
    }

    pub fn at(self, c: [usize; 2]) -> usize {
        c[1] * self.0[0] + c[0]
    }

    pub fn many(self) -> usize {
        self.0[0] * self.0[1]
    }

    /// The four beside a cell. None: outside of the view.
    pub fn beside(self, i: usize) -> [Option<usize>; 4] {
        let (x, y) = (i % self.0[0], i / self.0[0]);
        let there = |x: Option<usize>, y: Option<usize>| {
            let (x, y) = (x?, y?);
            (x < self.0[0] && y < self.0[1]).then(|| self.at([x, y]))
        };
        [
            there(x.checked_sub(1), Some(y)),
            there(Some(x + 1), Some(y)),
            there(Some(x), y.checked_sub(1)),
            there(Some(x), Some(y + 1)),
        ]
    }

    /// The heaps of cells that hang together and are alike.
    fn heaps<T: PartialEq>(self, of: &dyn Fn(usize) -> Option<T>) -> Vec<Vec<usize>> {
        let mut seen = vec![false; self.many()];
        let mut out = Vec::new();
        for start in 0..self.many() {
            let Some(kind) = of(start).filter(|_| !seen[start]) else {
                continue;
            };
            seen[start] = true;
            let mut heap = vec![start];
            let mut next = 0;
            while next < heap.len() {
                for i in self.beside(heap[next]).into_iter().flatten() {
                    if !seen[i] && of(i).as_ref() == Some(&kind) {
                        seen[i] = true;
                        heap.push(i);
                    }
                }
                next += 1;
            }
            out.push(heap);
        }
        out
    }

    /// The four cells around a place where lines cross: whether they are among these.
    pub fn around(self, cells: &[bool], at: [usize; 2]) -> [[bool; 2]; 2] {
        let is = |dx: usize, dy: usize| {
            let (x, y) = ((at[0] + dx).checked_sub(1), (at[1] + dy).checked_sub(1));
            let (Some(x), Some(y)) = (x, y) else {
                return false;
            };
            x < self.0[0] && y < self.0[1] && cells[self.at([x, y])]
        };
        [[is(0, 0), is(0, 1)], [is(1, 0), is(1, 1)]]
    }
}

/// How a corner lies in some cells: `Some(true)` when only its own cell is among them, `Some(false)` when only that one is not.
pub fn corner_in(net: &Net, corner: usize, cells: &[bool]) -> Option<bool> {
    let c = &net.corners[corner];
    let mut around = Cells(net.cells(c.view)).around(cells, c.at);
    let own = std::mem::take(&mut around[c.cell[0] + 1 - c.at[0]][c.cell[1] + 1 - c.at[1]]);
    match (own, around.iter().flatten().filter(|a| **a).count()) {
        (true, 0) => Some(true),
        (false, 3) => Some(false),
        _ => None,
    }
}

struct Maker<'a> {
    cells: Cells,
    base: usize,
    heights: &'a [usize],
    acts: Vec<Act>,
}

impl Maker<'_> {
    fn act(&mut self, heap: &[usize], what: What) {
        let mut cells = vec![false; self.cells.many()];
        heap.iter().for_each(|i| cells[*i] = true);
        self.acts.push(Act {
            view: self.base,
            cells,
            what,
        });
    }

    /// Makes all areas among these cells, which have no gap inside. `now`: how high the part is there already.
    fn make(&mut self, hull: &[usize], now: Option<usize>) {
        let (cells, heights) = (self.cells, self.heights);
        let mut within = vec![false; cells.many()];
        hull.iter().for_each(|i| within[*i] = true);
        let areas = cells.heaps(&|i| within[i].then(|| heights[i]));
        let at_edge = |heap: &Vec<usize>| {
            let mut beside = heap.iter().flat_map(|i| cells.beside(*i));
            beside.any(|b| b.is_none_or(|b| !within[b]))
        };
        let rims: Vec<Vec<usize>> = areas.into_iter().filter(at_edge).collect();
        let top = rims.iter().map(|r| heights[r[0]]).max().unwrap_or(0);
        match now {
            None => self.act(hull, What::Body { to: top }),
            Some(from) if top > from => self.act(hull, What::Raise { from, to: top }),
            Some(from) if top < from => self.act(hull, What::Lower { from, to: top }),
            Some(_) => {}
        }
        let mut rim_of = vec![None; cells.many()];
        for (n, rim) in rims.iter().enumerate() {
            rim.iter().for_each(|i| rim_of[*i] = Some(n));
        }
        // What lies inside of one area only is made after it, from its height.
        let inside = cells.heaps(&|i| (within[i] && rim_of[i].is_none()).then_some(()));
        let around = |heap: &Vec<usize>| -> Option<usize> {
            let beside = heap.iter().flat_map(|i| cells.beside(*i)).flatten();
            let mut rims = beside.filter_map(|b| rim_of[b]);
            let first = rims.next()?;
            rims.all(|r| r == first).then_some(first)
        };
        let inside: Vec<(Vec<usize>, Option<usize>)> = inside
            .into_iter()
            .map(|h| (around(&h), h))
            .map(|(a, h)| (h, a))
            .collect();
        for (n, rim) in rims.iter().enumerate() {
            let to = heights[rim[0]];
            if to < top {
                let mine = inside.iter().filter(|i| i.1 == Some(n));
                let filled = mine.fold(rim.clone(), |all, i| [all, i.0.clone()].concat());
                self.act(&filled, What::Lower { from: top, to });
            }
        }
        for (heap, rim) in &inside {
            let from = rim.map_or(top, |n| heights[rims[n][0]]);
            self.make(heap, Some(from));
        }
    }
}

/// The cells of a view that it sees right through.
fn open_cells(net: &Net, full: &Boxes, view: usize) -> Vec<bool> {
    let cells = Cells(net.cells(view));
    let open = |c: [usize; 2]| net.row(view, c).iter().all(|b| !full[*b]);
    cells.all().map(open).collect()
}

/// The part as heights over one view. An error says what it has that this cannot make.
pub fn shape(net: &Net, full: &Boxes, base: usize) -> Res<Shape> {
    let cells = Cells(net.cells(base));
    let deep = net.looks[base].deep;
    let mut free = vec![false; net.boxes()];
    let mut through: Vec<Act> = Vec::new();
    let mut heights = Vec::new();
    for cell in cells.all() {
        // From the far side to the eye.
        let column: Vec<usize> = net.row(base, cell).into_iter().rev().collect();
        let height = column.iter().rposition(|b| full[*b]).map_or(0, |t| t + 1);
        for b in column.iter().take(height).filter(|b| !full[**b]) {
            if !free[*b] {
                let act = seen_through(net, full, deep, *b)?;
                let its = Cells(net.cells(act.view));
                for c in its.all().filter(|c| act.cells[its.at(*c)]) {
                    net.row(act.view, c).iter().for_each(|b| free[*b] = true);
                }
                through.push(act);
            }
        }
        heights.push(height);
    }
    // What is open to the outside is no window.
    let zeros = cells.heaps(&|i| (heights[i] == 0).then_some(()));
    let outside = zeros
        .into_iter()
        .filter(|h| h.iter().any(|i| cells.beside(*i).contains(&None)));
    let mut hull = vec![true; cells.many()];
    outside.flatten().for_each(|i| hull[i] = false);
    let hull: Vec<usize> = (0..cells.many()).filter(|i| hull[*i]).collect();
    let mut maker = Maker {
        cells,
        base,
        heights: &heights,
        acts: Vec::new(),
    };
    maker.make(&hull, None);
    let mut acts = maker.acts;
    acts.extend(through);
    let corners = through_corners(net, full, base, &acts)?;
    Ok(Shape { acts, corners })
}

/// The opening of another view that this empty box belongs to.
fn seen_through(net: &Net, full: &Boxes, deep: usize, b: usize) -> Res<Act> {
    let mut why = UNDERCUT;
    for (view, _) in net.looks.iter().enumerate().filter(|l| l.1.deep != deep) {
        let cells = Cells(net.cells(view));
        let Some(cell) = cells.all().find(|c| net.row(view, *c).contains(&b)) else {
            continue;
        };
        let open = open_cells(net, full, view);
        if open[cells.at(cell)] {
            let heaps = cells.heaps(&|i| open[i].then_some(()));
            let mut mine = vec![false; cells.many()];
            let heap = heaps.into_iter().find(|h| h.contains(&cells.at(cell)));
            heap.into_iter().flatten().for_each(|i| mine[i] = true);
            return Ok(Act {
                view,
                cells: mine,
                what: What::Through,
            });
        }
        let row = net.row(view, cell);
        let at = row.iter().position(|r| *r == b).unwrap_or(0);
        if row[..at].iter().all(|r| !full[*r]) || row[at..].iter().all(|r| !full[*r]) {
            why = BLIND_SIDE;
        }
    }
    Err(stop(why, ""))
}

/// The corners of the other views. One that no opening has already is cut through all, when only one of the four cells around it has
/// anything of the part.
fn through_corners(net: &Net, full: &Boxes, base: usize, acts: &[Act]) -> Res<Vec<usize>> {
    let deep = net.looks[base].deep;
    let mut out: Vec<usize> = Vec::new();
    for (i, c) in net.corners.iter().enumerate().filter(|c| c.1.view != base) {
        let look = &net.looks[c.view];
        let same = |k: &usize| {
            let d = &net.corners[*k];
            (net.looks[d.view].deep, d.at, d.cell) == (look.deep, c.at, c.cell)
        };
        // The view from the other side shows it once more.
        if (0..net.corners.len()).any(|k| k != i && net.corners[k].view == base && same(&k))
            || out.iter().any(same)
        {
            continue;
        }
        let mut openings = acts
            .iter()
            .filter(|a| a.view == c.view && a.what == What::Through);
        if openings.any(|a| corner_in(net, i, &a.cells).is_some()) {
            continue;
        }
        let material: Vec<bool> = open_cells(net, full, c.view).iter().map(|o| !o).collect();
        if look.deep == deep || corner_in(net, i, &material) != Some(true) {
            return Err(stop(ROOTS, ""));
        }
        out.push(i);
    }
    Ok(out)
}
