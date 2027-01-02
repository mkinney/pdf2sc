//! A thread on the drawing and the drilled hole of the part, for the look afterwards: a drawing shows a thread at its drill,
//! at its core or at its outside, and often at two of them. The part has the drilled hole. A round of another size than these
//! is no hole of the thread, and nothing of it is moved.
//! Provenance: original code; plane geometry.

use super::Given;
use super::page::{Arc, Line, P, View, dist, near};
use super::sheet::{Lines, Marked, Sheet, Shown};
use super::sides::{place_on, runs, toward};
use super::thread_note::Note;
use super::threads::Tap;
use super::unplaced::{OFF, ROUNDED, equal, own};
use crate::file::Kind;
use serde::{Deserialize, Serialize};

pub const EITHER: &str = "a thread that fits a hole with its size and another one that has none";

/// The least and the greatest radius in mm that a drawing gives the hole of a thread: it shows the drill, the core or the
/// outside.
pub fn shown_as(tap: &Tap) -> [f64; 2] {
    [0.5 * (1.0 - OFF) * tap.core, 0.5 * (1.0 + OFF) * tap.major]
}

/// A hole that has its size already and can be the one of this thread.
pub fn with_size<'a>(sizes: &'a [Given], note: &Note, tap: &Tap) -> Option<&'a Given> {
    let [low, high] = shown_as(tap);
    let fits = |s: &&Given| {
        let r = 0.5 * s.value;
        s.kind == Kind::Diameter && s.tap.is_none() && !s.wider && low <= r && r <= high
    };
    let all = || sizes.iter().filter(fits);
    let many = all().fold(0, |n: u32, s| n.saturating_add(s.count));
    all().find(|s| tap.typical || [s.count, many].contains(&note.count))
}

/// A threaded hole of a view: a drawing shows it at its drill, its core or its outside, and often at two of them.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Threaded {
    pub size: usize,
    pub view: usize,
    pub middle: P,
    /// In points: as it is drawn, and as far as its thread goes, with some slack.
    pub drawn: f64,
    pub outside: f64,
    /// The least and the greatest radius in mm that a drawing may give it.
    pub radius: [f64; 2],
    /// When the hole is seen only from the side in `view`, the paper axis across its walls.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub side: Option<usize>,
}

impl Threaded {
    /// The same in points, with what a drawing may be off. `scale`: points for a mm.
    pub fn range(&self, scale: f64) -> [f64; 2] {
        [
            self.radius[0] * scale - ROUNDED,
            self.radius[1] * scale + ROUNDED,
        ]
    }
}

pub fn threaded(views: &[View], sizes: &[Given]) -> Vec<Threaded> {
    let mut out = Vec::new();
    for s in sizes {
        let Some(tap) = &s.tap else { continue };
        for (view, v) in views.iter().enumerate() {
            let Some(arc) = own(v, s) else { continue };
            let one = |middle| Threaded {
                size: s.size,
                view,
                middle,
                drawn: arc.radius,
                outside: 1.1 * arc.radius * tap.major / s.value,
                radius: shown_as(tap),
                side: None,
            };
            out.extend(equal(v, arc, |_| true).into_iter().map(one));
        }
    }
    out
}

/// Whether this dashed round is the sign of a thread: about its hole, which is seen, and no wider than the outside of the thread (#374).
pub fn is_sign(c: &Arc, t: &Threaded) -> bool {
    let about_it = t.side.is_none() && dist(c.centre, t.middle) < 1.0;
    about_it && t.drawn - ROUNDED < c.radius && c.radius < t.outside + ROUNDED
}

/// Takes the signs of threads out of the hidden rounds of the views, since they do not say that a sheet shows what is hidden.
pub fn without_signs(views: &mut [View], sizes: &[Given]) {
    for t in threaded(views, sizes) {
        let v = &mut views[t.view];
        let signs = v.dashed_arcs.iter().filter(|c| is_sign(c, &t));
        v.taken_out.extend(signs.copied());
        v.dashed_arcs.retain(|c| !is_sign(c, &t));
    }
}

/// A thread, the view that shows it from above, and the radius of the built hole in points.
struct Hole<'a> {
    thread: &'a Threaded,
    from: &'a Shown,
    built: f64,
    /// How small and how large the drawing may show it, in points.
    range: [f64; 2],
}

/// Whether each thread stands at a hole that can be its own. `scale`: points for a mm.
pub fn in_place(sheet: &Sheet, scale: f64) -> Result<(), String> {
    for t in &sheet.threads {
        let [low, high] = t.range(scale);
        let how = match t.drawn {
            r if r < low => "smaller",
            r if r > high => "larger",
            _ => continue,
        };
        return Err(format!(
            "the hole of the thread {{{}}} is drawn {how} than that thread has it, so the note may be the one of another hole",
            t.size
        ));
    }
    Ok(())
}

/// How far the thread at this place of a view goes from its middle, in points; 0 where none is.
pub fn reach(sheet: &Sheet, view: usize, middle: P, scale: f64) -> f64 {
    let here = |t: &&Threaded| t.side.is_none() && t.view == view && dist(t.middle, middle) < 1.5;
    let all = sheet.threads.iter().filter(here);
    all.map(|t| t.radius[1] * scale).fold(0.0, f64::max)
}

/// The drilled holes of threads that a view of the built part shows from above.
pub fn walls(sheet: &Sheet, view: usize, scale: f64, seen: &Lines) -> Lines {
    let radius = |t: &Threaded| {
        sheet.sizes.iter().find_map(|m| match m {
            Marked::Round(size, r, ..) if *size == t.size => Some(r * scale),
            _ => None,
        })
    };
    let here = |t: &&Threaded| t.side.is_none() && t.view == view;
    let mut arcs = Vec::new();
    for t in sheet.threads.iter().filter(here) {
        let is = |c: &&Arc| {
            dist(c.centre, t.middle) < 1.0 && radius(t).is_some_and(|r| near(c.radius, r, 0.1))
        };
        arcs.extend(seen.arcs.iter().filter(is));
    }
    let lines = Vec::new();
    Lines { lines, arcs }
}

impl Hole<'_> {
    /// Whether a wall so far from the middle is one of this thread.
    fn has(&self, off: f64) -> bool {
        self.range[0] <= off && off <= self.range[1]
    }

    /// The line at the wall of the built hole; None when it is no line of this thread.
    fn moved(&self, line: &Line, view: &View) -> Option<Line> {
        let k = (0..2).find(|k| near(line.0[*k], line.1[*k], 0.05))?;
        if let Some(side_k) = self.thread.side {
            if k != side_k {
                return None;
            }
            let off = line.0[k] - self.thread.middle[k];
            let by = self.built * off.signum() - off;
            let mut out = *line;
            out.0[k] += by;
            out.1[k] += by;
            return self.has(off.abs()).then_some(out);
        }
        let (axis, at) = place_on(view, k, line.0[k]);
        let from = self.from.view();
        let j = (0..2).find(|j| runs(from.role)[*j].0 == axis)?;
        let off = at - place_on(&from, j, self.thread.middle[j]).1;
        let by = (self.built * off.signum() - off) * runs(view.role)[k].1;
        let mut out = *line;
        out.0[k] += by;
        out.1[k] += by;
        self.has(off.abs()).then_some(out)
    }
}

/// The lines of a view of the drawing, those of a thread moved to where the drilled hole is. `there`: whether the part has
/// this line as it is drawn; then it stays. `scale`: points for a mm.
pub fn as_built(
    on: &Lines,
    view_idx: usize,
    view: &View,
    sheet: &Sheet,
    scale: f64,
    there: impl Fn(&Line) -> bool,
) -> Lines {
    let hole = |thread: &'_ Threaded| {
        let radius = sheet.sizes.iter().find_map(|m| match m {
            Marked::Round(size, r, ..) | Marked::Side(size, r, _) if *size == thread.size => {
                Some(r * scale)
            }
            _ => None,
        });
        Some((thread.view, radius?))
    };
    let holes: Vec<Hole> = sheet
        .threads
        .iter()
        .filter_map(|thread| {
            let (view, built) = hole(thread)?;
            let from = sheet.views.get(view)?;
            Some(Hole {
                thread,
                from,
                built,
                range: thread.range(scale),
            })
        })
        .collect();
    let mut out = on.clone();
    let look = |v: &View| toward(v.role).0;
    let (above, beside): (Vec<&Hole>, Vec<&Hole>) = holes
        .iter()
        .filter(|h| h.thread.side.is_none() || h.thread.view == view_idx)
        .partition(|h| h.thread.side.is_none() && look(&h.from.view()) == look(view));
    for c in &mut out.arcs {
        let at = |h: &&&Hole| dist(c.centre, h.thread.middle) < 1.0 && h.has(c.radius);
        if let Some(h) = above.iter().find(at) {
            c.radius = h.built;
        }
    }
    for line in out.lines.iter_mut().filter(|l| !there(l)) {
        if let Some(moved) = beside.iter().find_map(|h| h.moved(line, view)) {
            *line = moved;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sign_of_a_thread_is_the_circle_about_its_hole() {
        let thread = Threaded {
            size: 0,
            view: 0,
            middle: [50.0, 50.0],
            drawn: 10.0,
            outside: 13.0,
            radius: [3.0, 4.0],
            side: None,
        };
        let round = |x: f64, radius: f64| Arc {
            centre: [x, 50.0],
            radius,
            from: 0.0,
            sweep: std::f64::consts::TAU,
            id: 0,
            other: None,
        };
        assert!(is_sign(&round(50.0, 12.0), &thread));
        // A counterbore from the back, a hole beside it, and one that begins behind and is narrower.
        assert!(!is_sign(&round(50.0, 18.0), &thread));
        assert!(!is_sign(&round(55.0, 12.0), &thread));
        assert!(!is_sign(&round(50.0, 6.0), &thread));
    }
}
