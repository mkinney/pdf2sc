//! The lines of the sizes in a sketch of a view (#361): they are no real lines of it, also when nobody could read their numbers.
//! What is sure to belong to a size is left out, what is doubtful goes in for construction, and both are counted. Which lines
//! these are is known from their form (`reader/src/size_lines.rs`).
//! Provenance: original code; plane geometry.

use crate::build::frame::from_line;
use crate::build::given::Turn;
use crate::build::heaps::Heap;
use crate::build::page::{Arc, Line, P, dist, near};

/// So many real lines and arcs make a view of what only doubtful lines close.
const LEAST: usize = 3;
/// Points: places are rounded on their way here.
const SAME: f64 = 0.1;

/// The lines and arcs of the sizes in the pen of the edges, as the file has its lines, and whether each is sure to be one.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SizeLines {
    pub lines: Vec<([f64; 4], bool)>,
    pub arcs: Vec<([f64; 5], bool)>,
    /// The ends of edges that run on as the extension line of a size.
    pub ends: Vec<[f64; 4]>,
}

/// How many of them a sketch would have had as edges.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counted {
    pub left_out: usize,
    pub doubtful: usize,
}

impl Counted {
    fn count(&mut self, sure: bool) {
        self.left_out += usize::from(sure);
        self.doubtful += usize::from(!sure);
    }
}

/// The same on the page as it is turned.
pub struct Placed {
    lines: Vec<(Line, bool)>,
    arcs: Vec<(Arc, bool)>,
    ends: Vec<Line>,
    /// The other lines in the pen of the edges: the reader took them for edges.
    edges: Vec<Line>,
}

fn lies_on((a, b): &Line, on: &Line) -> bool {
    from_line(*a, *on).max(from_line(*b, *on)) < SAME
}

impl SizeLines {
    /// `drawn`: all lines in the pen of the edges, on the page as it is turned.
    pub fn placed(&self, turn: &Turn, drawn: &[Line]) -> Placed {
        let line = |([a, b, c, d], sure): &([f64; 4], bool)| {
            ((turn.at([*a, *b]), turn.at([*c, *d])), *sure)
        };
        let arc = |([x, y, radius, from, sweep], sure): &([f64; 5], bool)| {
            let arc = Arc {
                centre: turn.at([*x, *y]),
                radius: *radius,
                from: from + turn.by,
                sweep: *sweep,
                id: 0,
                other: None,
            };
            (arc, *sure)
        };
        let lines: Vec<(Line, bool)> = self.lines.iter().map(line).collect();
        // Only one that lies on the line of a size is ever asked for.
        let is_edge = |l: &&Line| {
            let mut on = lines.iter().filter(|(s, _)| lies_on(l, s)).peekable();
            on.peek().is_some() && on.all(|(s, _)| !lies_on(s, l))
        };
        Placed {
            edges: drawn.iter().filter(is_edge).copied().collect(),
            lines,
            arcs: self.arcs.iter().map(arc).collect(),
            ends: self
                .ends
                .iter()
                .map(|[a, b, c, d]| (turn.at([*a, *b]), turn.at([*c, *d])))
                .collect(),
        }
    }
}

impl Placed {
    /// Of a line that lies on one of them and on no edge: whether that one is sure.
    fn line(&self, l: &Line) -> Option<bool> {
        let its = self.lines.iter().find(|(s, _)| lies_on(l, s))?.1;
        (!self.edges.iter().any(|e| lies_on(l, e))).then_some(its)
    }

    /// Cuts an edge where it begins to be the line of a size, and says how many ends went.
    fn cut(&self, line: &mut Line) -> usize {
        let mut went = 0;
        for (a, b) in &self.ends {
            if from_line(*a, *line).max(from_line(*b, *line)) >= SAME || dist(*a, *b) < SAME {
                continue;
            }
            let is = |p: &P, q: &P| dist(*p, *q) < SAME;
            for (end, edge) in [(a, b), (b, a)] {
                if is(end, &line.0) {
                    line.0 = *edge;
                    went += 1;
                } else if is(end, &line.1) {
                    line.1 = *edge;
                    went += 1;
                }
            }
        }
        went
    }

    fn arc(&self, c: &Arc) -> Option<bool> {
        let on = |o: &Arc| {
            dist(o.centre, c.centre) < SAME
                && near(o.radius, c.radius, SAME)
                && [0.0, 0.5, 1.0].iter().all(|t| o.carries(c.at(t * c.sweep)))
        };
        self.arcs.iter().find(|(o, _)| on(o)).map(|o| o.1)
    }

    /// Takes them out of a view, counts them, and gives those that are doubtful.
    pub fn taken_out(&self, shape: &mut Heap, counted: &mut Counted) -> (Vec<Line>, Vec<Arc>) {
        let mut doubtful = (Vec::new(), Vec::new());
        for line in &mut shape.lines {
            counted.left_out += self.cut(line);
        }
        if self.lines.is_empty() && self.arcs.is_empty() {
            return doubtful;
        }
        shape.lines.retain(|l| {
            let its = self.line(l);
            its.iter().for_each(|sure| counted.count(*sure));
            doubtful.0.extend((its == Some(false)).then_some(*l));
            its.is_none()
        });
        shape.arcs.retain(|c| {
            let its = self.arc(c);
            its.iter().for_each(|sure| counted.count(*sure));
            doubtful.1.extend((its == Some(false)).then_some(*c));
            its.is_none()
        });
        doubtful
    }
}

/// Whether what is left goes around something, by itself or with its doubtful lines: a stamp over an edge does not hide the view.
pub fn still_goes_around(shape: &Heap, (lines, arcs): &(Vec<Line>, Vec<Arc>)) -> bool {
    let with = || {
        let mut all = shape.clone();
        all.lines.extend(lines);
        all.arcs.extend(arcs.iter().cloned());
        all.goes_around()
    };
    shape.goes_around() || shape.lines.len() + shape.arcs.len() >= LEAST && with()
}
