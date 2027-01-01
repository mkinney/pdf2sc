//! The true input of a sheet in the form that main's comparison takes: the lines of each view and the marks of the sizes
//! as plugin/src/build/sheet.rs keeps them, and the part drawn again as SolidCraft's pictures say it (look.rs reads them).
//! Lengths go to main in mm.
//! Provenance: original code; the two forms are read from plugin/src/build/sheet.rs and plugin/src/build/look.rs.

use pdf2sc_check::draw::{Frame, cut_open, draw};
use pdf2sc_check::flat::Path;
use pdf2sc_check::given::{Cut, Given, Kind, Look, Place};
use pdf2sc_check::ink::{ink, thick_width};
use pdf2sc_plugin::build::sheet::Sheet;
use serde_json::{Value, json};

/// Main keeps places in hundredths of a point and angles in 1/100 000.
fn lines(paths: &[Path]) -> Value {
    let small = |x: f64| (x * 100.0).round() as i64;
    let fine = |x: f64| (x * 1e5).round() as i64;
    let (mut straight, mut round) = (Vec::new(), Vec::new());
    for path in paths {
        match *path {
            Path::Line { a, b } => straight.push(json!([a[0], a[1], b[0], b[1]].map(small))),
            // Main's arcs go one way round only.
            Path::Arc { c, r, from, sweep } => round.push(json!([
                small(c[0]),
                small(c[1]),
                small(r),
                fine(from.min(from + sweep)),
                fine(sweep.abs())
            ])),
        }
    }
    json!([straight, round])
}

/// Left, top, right, bottom of these paths.
fn reach(paths: &[Path]) -> Option<[f64; 4]> {
    let mut out: Option<[f64; 4]> = None;
    let mut add = |p: [f64; 2]| {
        let o = out.get_or_insert([p[0], p[1], p[0], p[1]]);
        *o = [
            o[0].min(p[0]),
            o[1].min(p[1]),
            o[2].max(p[0]),
            o[3].max(p[1]),
        ];
    };
    for path in paths {
        let n = if path.is_round() { 720 } else { 1 };
        (0..=n).for_each(|i| add(path.at(f64::from(i) / f64::from(n))));
    }
    out
}

/// The number that main has for the side from which a view looks.
fn side(frame: &Frame) -> u8 {
    let sides = [Frame::FRONT, Frame::ABOVE, Frame::RIGHT, Frame::LEFT];
    sides.iter().position(|f| f == frame).unwrap_or(0) as u8
}

/// The part in one view as SolidCraft would say it: lines in mm, x to the right and y up.
fn shot(given: &Given, look: &Look, mm: f64) -> Option<Value> {
    let solid = given.part.made(&given.values());
    let drawn = match look.cut {
        Cut::Section { at } => draw(&cut_open(&solid, &look.frame, at), &look.frame),
        _ => draw(&solid, &look.frame),
    };
    if drawn.cannot {
        return None;
    }
    let all: Vec<Path> = drawn.pieces.iter().map(|p| p.path).collect();
    let [left, low, right, high] = reach(&all)?;
    let pieces: Vec<Value> = drawn
        .pieces
        .iter()
        .map(|piece| {
            let step = match piece.path {
                Path::Line { a, b } => json!({"type": "line", "a": a.map(|x| x * mm), "b": b.map(|x| x * mm)}),
                Path::Arc { c, r, from, sweep } => json!({
                    "type": "arc", "center": c.map(|x| x * mm), "radius": r * mm, "start": from, "sweep": sweep
                }),
            };
            let visibility = if piece.seen { "visible" } else { "hidden" };
            json!({"source": {"tangent": false}, "pieces": [{"visibility": visibility, "path": [step]}]})
        })
        .collect();
    Some(json!({
        "boundary_mm": {"min": [left * mm, low * mm], "max": [right * mm, high * mm]},
        "lines": pieces,
    }))
}

/// The sheet and the pictures of the part. None: the part cannot be drawn here, or a view has no outline.
pub fn of(given: &Given, mm: f64) -> Option<(Sheet, Vec<Value>)> {
    let (thick, _) = thick_width(&given.strokes, &given.views);
    let (mut views, mut shots, mut section) = (Vec::new(), Vec::new(), Value::Null);
    let mut edges: Vec<Path> = Vec::new();
    for look in given.views.iter().filter(|l| l.cut != Cut::Detail) {
        let ink = ink(&given.strokes, &given.sizes, look, thick);
        let bounds = reach(&ink.thick)?;
        edges.extend(ink.thick.iter().chain(&ink.dashed).copied());
        if let (Cut::Section { at }, true) = (look.cut, section.is_null()) {
            section = json!({"view": views.len(), "axis": 0, "sign": 1.0, "at": at * mm});
        }
        views.push(json!({
            "side": side(&look.frame), "bounds": bounds,
            "seen": lines(&ink.thick), "hidden": lines(&ink.dashed), "middles": lines(&[]),
        }));
        shots.push(shot(given, look, mm)?);
    }
    let is = |path: &Path, middle: [f64; 2], radius: f64| match *path {
        Path::Arc { c, r, .. } => {
            (c[0] - middle[0]).hypot(c[1] - middle[1]) < 1.0 && (r - radius).abs() < 1.0
        }
        Path::Line { .. } => false,
    };
    let mut sizes = Vec::new();
    for (n, size) in given.sizes.iter().enumerate() {
        let in_detail = given
            .views
            .get(size.view)
            .is_none_or(|l| l.cut == Cut::Detail);
        let (Some(value), false) = (size.value, in_detail) else {
            continue;
        };
        match (size.kind, size.place) {
            // Main's rule has these too, and no case has one.
            (Kind::Depth, _) | (_, Place::Thick | Place::NoWord) => {}
            (_, Place::Between { from, to, line }) => {
                // Along the paper's x or y, as its dimension line runs.
                let k = usize::from((line[0][1] - line[1][1]).abs() > 0.3);
                sizes.push(json!({"Length": [n, value * mm, k, [from[k], to[k]]]}));
            }
            // A circle that is no edge (holes stand on it) is a matter of main's centre lines, which it is not told here.
            (_, Place::Round { middle, radius })
                if !edges.iter().any(|e| is(e, middle, radius)) => {}
            (kind, Place::Round { middle, radius }) => {
                let r = if kind == Kind::Diameter {
                    value / 2.0
                } else {
                    value
                };
                sizes.push(json!({"Round": [n, r * mm, middle, radius]}));
            }
        }
    }
    let sheet =
        json!({"views": views, "sizes": sizes, "side": null, "section": section, "threads": []});
    serde_json::from_value(sheet)
        .ok()
        .map(|sheet| (sheet, shots))
}
