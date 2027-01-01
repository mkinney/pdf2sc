//! A case as one line of text: the exact lines of one value, and how high a capital is. The reader is asked about it alone.
//!
//! The ink: each sign begins with `F` (filled) or `S` and the width of its pen; then the corners of its outlines or strokes as
//! `across,down`, and `/` before the next outline. All numbers are hundredths of a point.
//! Provenance: original code.

use crate::boxes::Around;
use crate::group::Value;
use crate::rows::Gap;
use crate::take::corners;
use hayro::hayro_interpret::kurbo::{Point, Rect};
use pdf2sc_letters::{Fill, Page, Reader, Stroke};
use std::fmt::Write;

/// Points: room around the value.
const ROOM: f64 = 20.0;
/// A gap wider than this part of a capital is a blank between two numbers too; digits of one number can stand wide.
const WIDE: f64 = 0.95;
/// A case is small: one that is longer is no case.
const MOST: usize = 2_000_000;

fn hundredth(x: f64) -> i64 {
    (x * 100.0).round() as i64
}

pub fn ink(out: &mut String, lines: &[Vec<Point>], filled: bool, pen: f64, from: Point) {
    let head = if filled {
        "F".to_string()
    } else {
        format!("S{}", hundredth(pen))
    };
    out.push_str(&head);
    for (i, line) in lines.iter().enumerate() {
        out.push_str(if i > 0 { " /" } else { "" });
        for p in line {
            let _ = write!(
                out,
                " {},{}",
                hundredth(p.x - from.x),
                hundredth(p.y - from.y)
            );
        }
    }
    out.push(' ');
}

/// The corners of a box, or of a ring.
fn outline(around: &Around) -> Vec<Point> {
    match around {
        Around::Box(r) => [
            (r.x0, r.y0),
            (r.x1, r.y0),
            (r.x1, r.y1),
            (r.x0, r.y1),
            (r.x0, r.y0),
        ]
        .map(Point::from)
        .to_vec(),
        Around::Ring(m, r) => (0..=48)
            .map(|k| {
                let at = f64::from(k) / 48.0 * std::f64::consts::TAU;
                Point::new(m.x + r * at.cos(), m.y + r * at.sin())
            })
            .collect(),
    }
}

/// The height of a capital, the parts with their shapes, and the ink. A part: `main`, `small` or `sign`, `[]` or `()` when it has
/// a box or a ring, its box in hundredths of a point, and the keys of its shapes; `_` is a blank,
/// `__` a wide one, and `~` a gap beside a narrow digit that can be its room or a blank.
pub fn line(value: &Value, keys: &[u64]) -> String {
    let cap = value
        .parts
        .iter()
        .filter(|p| !p.alone)
        .map(|p| p.cap)
        .fold(0.0, f64::max);
    let boxes = value.parts.iter().filter_map(|p| p.around.as_ref());
    let areas = value
        .parts
        .iter()
        .map(|p| p.area)
        .chain(boxes.map(|a| match a {
            Around::Box(r) => *r,
            Around::Ring(m, r) => Rect::from_center_size(*m, (2.0 * r, 2.0 * r)),
        }));
    let whole = areas.reduce(|a, b| a.union(b)).unwrap_or(Rect::ZERO);
    let from = whole.origin();
    let (mut parts, mut all) = (String::new(), String::new());
    for (i, part) in value.parts.iter().enumerate() {
        let kind = if part.alone {
            "sign"
        } else if part.cap <= 0.88 * cap {
            "small"
        } else {
            "main"
        };
        let around = match part.around {
            None => "",
            Some(Around::Box(_)) => "[]",
            Some(Around::Ring(..)) => "()",
        };
        let a = part.area - from.to_vec2();
        let bar = if i > 0 { "|" } else { "" };
        let sides = [a.x0, a.y0, a.x1, a.y1]
            .map(|x| hundredth(x).to_string())
            .join(",");
        let _ = write!(parts, "{bar}{kind}{around} {sides}");
        let mut before = f64::MAX;
        for placed in &part.signs {
            let wide = (placed.sign.area.x0 - before) / part.cap > WIDE;
            let blank = match placed.sign.gap {
                Gap::No => "",
                Gap::Unclear => " ~",
                Gap::Blank if wide => " __",
                Gap::Blank => " _",
            };
            before = placed.sign.area.x1;
            let _ = write!(parts, "{blank} {:016x}", keys[placed.shape]);
            let lines = corners(&placed.sign.path, cap / 300.0);
            ink(&mut all, &lines, placed.sign.filled, placed.sign.pen, from);
        }
    }
    let mut seen: Vec<Around> = Vec::new();
    for around in value.parts.iter().filter_map(|p| p.around) {
        if !seen.contains(&around) {
            ink(&mut all, &[outline(&around)], false, 0.35, from);
            seen.push(around);
        }
    }
    let sizes = format!(
        "{}\t{}\t{}",
        hundredth(cap),
        hundredth(whole.width()),
        hundredth(whole.height())
    );
    format!("{sizes}\t{parts}\t{}", all.trim_end())
}

/// The page that a case is.
pub fn page(cap: &str, wide: &str, high: &str, ink: &str) -> Result<Page, String> {
    if ink.len() > MOST {
        return Err("the case is too long".into());
    }
    let number = |s: &str| -> Result<f64, String> {
        let n: f64 = s.parse().map_err(|_| format!("no number: {s:.20}"))?;
        Ok(n / 100.0)
    };
    let mut page = Page {
        width: number(wide)? + 2.0 * ROOM,
        height: number(high)? + 2.0 * ROOM,
        cap: Some(number(cap)?),
        ..Page::default()
    };
    let mut lines: Vec<Vec<[f64; 2]>> = Vec::new();
    let mut pen: Option<f64> = None;
    let mut put = |lines: &mut Vec<Vec<[f64; 2]>>, pen: Option<f64>| match pen {
        Some(pen) => page
            .strokes
            .extend(lines.drain(..).map(|points| Stroke { points, pen })),
        None if lines.is_empty() => {}
        None => page.fills.push(Fill {
            rings: std::mem::take(lines),
        }),
    };
    for word in ink.split(' ') {
        if word == "F" || word.starts_with('S') {
            put(&mut lines, pen);
            pen = word.strip_prefix('S').map(number).transpose()?;
            lines.push(Vec::new());
        } else if word == "/" {
            lines.push(Vec::new());
        } else {
            let (x, y) = word.split_once(',').ok_or("the ink of a case is broken")?;
            let last = lines.last_mut().ok_or("the ink of a case is broken")?;
            last.push([number(x)? + ROOM, number(y)? + ROOM]);
        }
    }
    put(&mut lines, pen);
    Ok(page)
}

/// What the reader says: `sure` or `marked`, and each text as `left,top,right,bottom,turned letters` from the left, with a tab
/// between two. Places are hundredths of a point in the case.
pub fn said(reader: &Reader, page: &Page) -> String {
    let Ok(read) = reader.read(page) else {
        return "refused".into();
    };
    let mut texts = read.texts;
    let left = |a: &pdf2sc_letters::Found| a.claim.value().area.left;
    texts.sort_by(|a, b| left(a).total_cmp(&left(b)));
    let sure = texts.iter().all(|t| t.claim.is_sure());
    let mut out = String::from(if sure { "sure" } else { "marked" });
    for text in &texts {
        let (value, a) = (text.claim.value(), text.claim.value().area);
        let sides = [a.left, a.top, a.right, a.bottom].map(|x| hundredth(x - ROOM).to_string());
        let letters = value.letters.replace(['\t', '\n'], " ");
        let _ = write!(
            out,
            "\t{},{} {letters}",
            sides.join(","),
            text.turned.round()
        );
    }
    out
}
