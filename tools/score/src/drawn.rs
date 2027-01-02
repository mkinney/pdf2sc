//! A line with its dashes as a CAD program writes it into a PDF: with a dash pattern, or each dash as a stroke of its own. Only operators are
//! written here. What kind of line that is, the reader says.
//! Provenance: original code; the operators of a page are those of the public PDF format.

use crate::case::{Case, numbers};
use pdf2sc_reader::shapes::Point;
use std::f64::consts::{FRAC_PI_2, TAU};

/// What the dashes run along: a straight line, or a circle from its right end on.
enum Way {
    Line(Point, Point),
    Round(Point, f64),
}

impl Way {
    fn long(&self) -> f64 {
        match self {
            Way::Line(a, b) => (b[0] - a[0]).hypot(b[1] - a[1]),
            Way::Round(_, r) => TAU * r,
        }
    }

    /// The operators of the piece from here to there, on a page that counts from below.
    fn piece(&self, from: f64, to: f64, high: f64) -> String {
        let p = |[x, y]: Point| format!("{x:.4} {:.4}", high - y);
        match self {
            Way::Line(a, b) => {
                let at = |s: f64| [0, 1].map(|k| a[k] + (b[k] - a[k]) * s / self.long());
                format!("{} m {} l S\n", p(at(from)), p(at(to)))
            }
            Way::Round(c, r) => {
                let (from, to) = (from / r, to / r);
                let many = ((to - from) / FRAC_PI_2 - 1e-9).ceil().max(1.0);
                let step = (to - from) / many;
                // How far the two inner points of a curve stand from its ends.
                let reach = 4.0 / 3.0 * (step / 4.0).tan() * r;
                let at = |t: f64, off: f64| {
                    let (y, x) = t.sin_cos();
                    p([c[0] + r * x - off * y, c[1] + r * y + off * x])
                };
                let mut out = format!("{} m", at(from, 0.0));
                for i in 0..many as usize {
                    let (t, u) = (from + step * i as f64, from + step * (i + 1) as f64);
                    out += &format!(" {} {} {} c", at(t, reach), at(u, -reach), at(u, 0.0));
                }
                out + " S\n"
            }
        }
    }
}

/// `thin 6,3 x1 y1 x2 y2`, or `thin 6,3 x y r` for a circle: the pen, how long its dashes and gaps are by turns, and where.
/// `apart`: each dash is a stroke of its own.
pub fn line(case: &Case, apart: bool, rest: &str) -> Result<String, String> {
    let (pen, rest) = rest.split_once(' ').ok_or("which pen?")?;
    let pen = case.pen(pen).ok_or("no such pen")?;
    let (pattern, rest) = rest.split_once(' ').ok_or("which dashes?")?;
    let length = |n: &str| n.parse().map_err(|_| format!("\"{n}\" is no length"));
    let pattern: Vec<f64> = pattern.split(',').map(length).collect::<Result<_, _>>()?;
    if pattern.len() % 2 == 1 || pattern.iter().any(|n| *n < 0.05) {
        return Err("it needs a dash and a gap by turns".into());
    }
    let way = if rest.split_whitespace().count() == 3 {
        let ([x, y, r], _) = numbers(rest)?;
        Way::Round([x, y], r)
    } else {
        let ([a, b, c, d], _) = numbers(rest)?;
        Way::Line([a, b], [c, d])
    };
    let (long, high) = (way.long(), case.page.height);
    if !apart {
        let dashes: Vec<String> = pattern.iter().map(f64::to_string).collect();
        let line = way.piece(0.0, long, high);
        return Ok(format!("{} w [{}] 0 d {line}", pen.width, dashes.join(" ")));
    }
    let (mut out, mut at) = (format!("{} w [] 0 d ", pen.width), 0.0);
    for two in pattern.chunks(2).cycle() {
        if at >= long - 0.01 {
            break;
        }
        out += &way.piece(at, (at + two[0]).min(long), high);
        at += two[0] + two[1];
    }
    Ok(out)
}
