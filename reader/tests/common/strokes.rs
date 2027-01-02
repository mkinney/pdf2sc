//! Lines that are drawn as single strokes, and what the reader makes of them. Original code.

use super::with;

/// The outline of a part that the strokes do not touch: it says which pen is the heavy one.
const PART: &str = "1.02 w 20 120 400 200 re S 0.72 w\n";

pub const MM: f64 = 72.0 / 25.4;
/// A dash and a gap, as Autodesk Fusion writes them.
pub const DASH: f64 = 6.8;
pub const GAP: f64 = 3.4;

/// The thin lines of a page: how many, and those that are dashed, as "dash" or "chain" with both ends.
pub fn thin(content: &str) -> (usize, Vec<(&'static str, [f64; 4])>) {
    let page = with(&format!("{PART}{content}")).read().unwrap();
    let (mut whole, mut rows) = (0, Vec::new());
    for kind in page.linework(None).unwrap() {
        if kind.dash != "none" {
            rows.extend(kind.lines.iter().map(|line| (kind.dash, *line)));
        } else if kind.width < 1.0 {
            whole += kind.lines.len();
        }
    }
    (whole, rows)
}

pub fn path(points: &[[f64; 2]]) -> String {
    let way = points.iter().enumerate();
    let way = way.map(|(i, [x, y])| format!("{x} {y} {} ", if i == 0 { "m" } else { "l" }));
    way.collect::<String>() + "S\n"
}

/// A line between two places with a pattern that began so far before it, each dash a line of its own.
pub fn running([a, b]: [[f64; 2]; 2], start: f64) -> String {
    let long = (b[0] - a[0]).hypot(b[1] - a[1]);
    let at = |t: f64| [0, 1].map(|k| a[k] + (b[k] - a[k]) * t / long);
    let dashes = (0..).map(|i| f64::from(i) * (DASH + GAP) - start);
    let dashes = dashes.take_while(|from| *from < long);
    let dashes = dashes.map(|from| [from.max(0.0), (from + DASH).min(long)]);
    let dashes = dashes.filter(|[from, to]| to - from > 0.01);
    dashes.map(|ends| path(&ends.map(at))).collect()
}

/// The same with a first and a last dash that fit the line, so that both touch what it ends at. Short ones are two strokes or one.
pub fn fitted([a, b]: [[f64; 2]; 2], _: f64) -> String {
    let long = (b[0] - a[0]).hypot(b[1] - a[1]);
    let at = |t: f64| [0, 1].map(|k| a[k] + (b[k] - a[k]) * t / long);
    if long < 10.0 {
        return path(&[a, b]);
    }
    let inner = ((long - 2.0 * DASH - GAP) / (DASH + GAP)).round().max(0.0);
    let first = (long - inner * (DASH + GAP) - GAP) / 2.0;
    let inner = (0..inner as u32).map(|i| first + GAP + f64::from(i) * (DASH + GAP));
    let mut all: Vec<[f64; 2]> = inner.map(|from| [from, from + DASH]).collect();
    all.extend([[0.0, first], [long - first, long]]);
    all.iter().map(|ends| path(&ends.map(at))).collect()
}
