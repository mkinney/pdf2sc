//! What the other views say against one flat plate (#382): each of them that shows how thick it is has to be a plain rectangle, apart
//! from the walls of what is cut right through. A slope, a step or a channel there stops this way of building, and the view is named.
//! It counts wherever the view stands: beside a front view, the view from the side is in line with that one and not with the face.
//! Provenance: original code; plane geometry.

use super::frame::place;
use super::heaps::Heap;
use super::page::{Arc, Group, Line, P, dist, near};
use super::plate_side::{AT, against, ends_inside, hidden};
use super::scale::on_part;
use super::views::Chosen;
use crate::file::File;

/// Points: a line that is off by less is level or upright, and lies on a face.
const LEVEL: f64 = 0.3;

/// Which way of the paper a view shows how thick the plate is: its other way is as long as a side of the face, whichever way it was
/// turned. None for the other face, and for what is no view of this plate in its scale. A block can be as high as it is deep or long:
/// then the way in which the view is in line with the face is not the thick one, and out of line it can be either.
fn thick_ways(of: &Heap, face: &Heap, groups: &[Group]) -> Vec<usize> {
    let long = |h: &Heap, k: usize| h.bounds[k + 2] - h.bounds[k];
    let is_side = |k: usize| (0..2).any(|m| near(long(of, k), long(face, m), AT));
    let in_line = |k: usize| {
        let ends = [k, k + 2];
        ends.iter().all(|&e| near(of.bounds[e], face.bounds[e], AT))
    };
    match [is_side(0), is_side(1)] {
        [true, false] => vec![1],
        [false, true] => vec![0],
        [true, true] if !is_other_face(of, face, groups) => match [in_line(0), in_line(1)] {
            [true, false] => vec![1],
            [false, true] => vec![0],
            _ => vec![0, 1],
        },
        _ => Vec::new(),
    }
}

/// Whether a view looks like the face, turned or mirrored, and has nothing dashed: a plate that is cut right through looks so from behind.
fn is_other_face(of: &Heap, face: &Heap, groups: &[Group]) -> bool {
    let (dashed, rounds) = hidden(of, groups);
    let alike = of.lines.len() == face.lines.len() && of.arcs.len() == face.arcs.len();
    if !alike || !dashed.is_empty() || !rounds.is_empty() {
        return false;
    }
    let f = face.bounds;
    // Bit 0 and 1 mirror a way of the paper, bit 2 changes the two ways.
    (0..8).any(|turn: usize| {
        let to_face = |p: P| {
            let from = |k: usize| {
                let b = of.bounds;
                if turn >> k & 1 == 1 {
                    b[k + 2] - p[k]
                } else {
                    p[k] - b[k]
                }
            };
            let k = turn >> 2;
            [f[0] + from(k), f[1] + from(1 - k)]
        };
        let line = |l: &Line| {
            let (p, q) = (to_face(l.0), to_face(l.1));
            let is = |a: P, b: P| dist(a, p) < AT && dist(b, q) < AT;
            face.lines.iter().any(|m| is(m.0, m.1) || is(m.1, m.0))
        };
        let arc = |a: &Arc| {
            let c = to_face(a.centre);
            let is = |b: &Arc| dist(b.centre, c) < AT && near(b.radius, a.radius, AT);
            face.arcs.iter().any(is)
        };
        of.lines.iter().all(line) && of.arcs.iter().all(arc)
    })
}

/// What such a view shows and the edge of a flat plate does not, in words.
fn shape(of: &Heap, k: usize, groups: &[Group]) -> Option<&'static str> {
    let b = of.bounds;
    let (dashed, rounds) = hidden(of, groups);
    let level = |l: &Line, k: usize| near(l.0[k], l.1[k], LEVEL);
    let slanted = |l: &Line| !level(l, 0) && !level(l, 1);
    let inside = |l: &Line, off: f64| {
        let on_face = near(l.0[k], b[k], off) || near(l.0[k], b[k + 2], off);
        level(l, k) && !level(l, 1 - k) && !on_face
    };
    if of.lines.iter().chain(&dashed).any(slanted) {
        Some("shows a slanted line")
    } else if !of.arcs.is_empty() || !rounds.is_empty() {
        Some("shows a round")
    } else if of.lines.iter().any(|l| inside(l, LEVEL))
        || dashed.iter().any(|l| inside(l, AT))
        || ends_inside(of, k, groups)
    {
        Some("shows a step or a channel")
    } else {
        None
    }
}

impl Chosen {
    /// The first other view that shows more than the edge of a flat plate with its face in this place, in a sentence.
    pub fn no_flat_side(&self, file: &File, at: P) -> Option<String> {
        let kept = self.at_place(at)?;
        let face = &self.shapes[kept];
        let others = self.shapes.iter().enumerate().filter(|(i, _)| *i != kept);
        let mut shown = others.filter_map(|(i, h)| {
            let mut ways = thick_ways(h, face, &self.groups).into_iter();
            let what = ways.find_map(|k| shape(h, k, &self.groups));
            let other = || against(h, face, &self.groups).then_some("shows what no flat plate has");
            let what = what.or_else(other)?;
            let place = place(h.bounds, self.page);
            Some(format!(
                "It is no flat plate: view {} {place}, {what}.",
                i + 1
            ))
        });
        Some(on_part(&shown.next()?, &file.drawing))
    }
}
