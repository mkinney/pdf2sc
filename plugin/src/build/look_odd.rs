//! The one line of a view that no other line supports (#201): which one it is, and which sizes lead there. With a clear yes of the person the part is built all the same, and these sizes say "?? check this:".
//! Decision: docs/decisions/201-asked.md. Provenance: original code; plane geometry.

use super::look::{built, looked};
use super::looked::Looked;
use super::page::{Line, dist, near};
use super::sheet::{Marked, Sheet};
use crate::measure::tidy;
use serde_json::Value;

/// More lines than this are not looked through one by one.
const MOST: usize = 400;
/// Points: two lines at one place.
const SAME: f64 = 0.5;

/// Which line the person has said yes to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Yes {
    /// The one that the question named: its two ends on the page as it is turned.
    To(Line),
    /// Whichever it is: the form of SolidCraft is filled in before the drawing is open, and the report names the line then.
    Any,
}

/// The one line.
#[derive(Clone, Debug)]
pub struct Odd {
    pub line: Line,
    /// `the view from above`
    view: &'static str,
    /// How long it is and where, in words.
    place: String,
    /// The sizes that lead to its place, by their numbers. There is always one.
    pub sizes: Vec<usize>,
}

impl Odd {
    /// Which line it is and what is wrong with it, in words. `number`: that of its view in the browser of SolidCraft, whose
    /// sketches are called "View 3".
    pub fn text(&self, number: Option<usize>) -> String {
        let bare = self.view.trim_start_matches("the view ");
        let bare = bare.trim_start_matches("the ");
        let view = number.map_or_else(
            || format!("T{}", &self.view[1..]),
            |n| format!("View {n} ({bare})"),
        );
        format!(
            "{view} has a line that no other view shows. It is {}",
            self.place
        )
    }

    pub fn middle(&self) -> [f64; 2] {
        middle(&self.line)
    }
}

/// The paper's way across a line, when it is level or upright.
fn across((a, b): &Line) -> Option<usize> {
    (0..2).find(|k| near(a[*k], b[*k], 0.3))
}

fn middle((a, b): &Line) -> [f64; 2] {
    [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]
}

/// The sizes that end at this place along the paper's k, or else the shortest one that goes over it.
pub(super) fn sizes_at(sheet: &Sheet, k: usize, at: f64) -> Vec<usize> {
    let lengths = || {
        sheet.sizes.iter().filter_map(|s| match s {
            Marked::Length(size, _, way, ends) if *way == k => Some((*size, *ends)),
            _ => None,
        })
    };
    let ends_there = |ends: [f64; 2]| ends.iter().any(|e| near(*e, at, 1.0));
    let mut out: Vec<usize> = lengths().filter(|s| ends_there(s.1)).map(|s| s.0).collect();
    if out.is_empty() {
        let over = |ends: &[f64; 2]| ends[0].min(ends[1]) <= at && at <= ends[0].max(ends[1]);
        let long = |ends: &[f64; 2]| (ends[0] - ends[1]).abs();
        let shortest = lengths().filter(|s| over(&s.1));
        let shortest = shortest.min_by(|a, b| long(&a.1).total_cmp(&long(&b.1)));
        out.extend(shortest.map(|s| s.0));
    }
    if out.is_empty() {
        out.extend(sheet.sizes.first().map(Marked::size));
    }
    out
}

/// The one straight line without which the whole drawing looks like the part, and what that look has worked out. None when more than
/// that is wrong. `unit`: how many mm one of the drawing is, and its sign.
fn odd(
    sheet: &Sheet,
    shots: &[Value],
    (factor, sign): (f64, &str),
) -> Option<(Odd, Option<Looked>)> {
    let (scale, parts) = built(sheet, shots).ok()?;
    if sheet
        .views
        .iter()
        .map(|v| v.seen.lines.len())
        .sum::<usize>()
        > MOST
    {
        return None;
    }
    for (i, part) in parts.iter().enumerate() {
        for (n, line) in sheet.views[i].seen.lines.iter().enumerate() {
            let mut all = sheet.clone();
            all.views[i].seen.lines.remove(n);
            let Ok(looked) = looked(&all, shots) else {
                continue;
            };
            let k = across(line).unwrap_or(0);
            let (view, at) = (&part.view, middle(line)[k]);
            let long = |points: f64| {
                let long = tidy(points / scale / factor, if factor > 1.0 { 3 } else { 2 });
                format!("{long} {sign}")
            };
            let (from, end) = [(view.x0, "left"), (view.y0, "upper")][k];
            let odd = Odd {
                line: *line,
                view: view.called(),
                place: format!(
                    "{} long, and {} from the {end} end of the view",
                    long(dist(line.0, line.1)),
                    long((at - from).abs())
                ),
                sizes: sizes_at(sheet, k, at),
            };
            return Some((odd, looked));
        }
    }
    None
}

impl Yes {
    fn means(self, odd: &Odd) -> bool {
        let same = |(a, b): Line| {
            let (p, q) = odd.line;
            dist(a, p) < SAME && dist(b, q) < SAME || dist(a, q) < SAME && dist(b, p) < SAME
        };
        match self {
            Yes::Any => true,
            Yes::To(line) => same(line),
        }
    }
}

/// The line that a person said yes to, and what the look has worked out.
pub type Agreed = (Option<Odd>, Option<Looked>);

/// What `look.rs` has worked out, and when only one line is wrong, that line. With a yes to it the part is as good as one that looks
/// like its drawing, and the line comes back for the marks.
pub fn agree(
    sheet: &Sheet,
    shots: &[Value],
    unit: (f64, &str),
    yes: Option<Yes>,
) -> Result<Agreed, (String, Option<Odd>)> {
    let why = match looked(sheet, shots) {
        Ok(looked) => return Ok((None, looked)),
        Err(why) => why,
    };
    match odd(sheet, shots, unit) {
        Some((odd, looked)) if yes.is_some_and(|yes| yes.means(&odd)) => Ok((Some(odd), looked)),
        odd => Err((why, odd.map(|o| o.0))),
    }
}
