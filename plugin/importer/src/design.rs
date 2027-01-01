//! The new design: the part in its true size, with a picture of the page that is hidden; or without a part the picture, and on it
//! the views as sketches in true size. When no view is found, the drawing's lines as one sketch at the size of the paper, in mm.
//! Provenance: original code; the fields are those of SolidCraft's design format (docs/plugins.md, crates/doc, v0.75.0).

use crate::kept::Kept;
use crate::without::Without;
use pdf2sc_plugin::mark::NAME;
use pdf2sc_plugin::sketches::{Sketches, title};
use pdf2sc_plugin::unit_named::Named;
use pdf2sc_reader::Page;
use pdf2sc_reader::picture::Picture;
use serde_json::{Value, json};
use std::f64::consts::TAU;

const MM: f64 = 25.4 / 72.0;
/// The design format that SolidCraft's own tests at v0.75.0 write.
const FORMAT: &str = "solidcraft/98";

/// RFC 4648, with padding.
fn base64(bytes: &[u8]) -> String {
    const SIGNS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for three in bytes.chunks(3) {
        let n =
            three.iter().fold(0_u32, |n, b| (n << 8) | u32::from(*b)) << (8 * (3 - three.len()));
        for i in 0..4 {
            if i <= three.len() {
                out.push(char::from(SIGNS[(n >> (18 - 6 * i)) as usize & 63]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// Construction lines: they are no profile, so nobody makes a solid of them by accident.
fn sketch(page: &Page, left: f64, mm: f64) -> Value {
    let mut points = vec![json!({"id": "origin", "pos": [0.0, 0.0], "fixed": true})];
    let mut curves = Vec::new();
    // The page has y down, the sketch y up.
    let mut point = |x: f64, y: f64| {
        let id = format!("p{}", points.len());
        points
            .push(json!({"id": id, "pos": [x * mm + left, (page.height - y) * mm], "fixed": true}));
        points.len() - 1
    };
    for (i, ([a, b], _)) in page.lines.iter().enumerate() {
        let id = format!("l{}", i + 1);
        let (a, b) = (point(a[0], a[1]), point(b[0], b[1]));
        curves.push(json!({"id": id, "type": "line", "a": a, "b": b, "construction": true}));
    }
    for (i, (arc, _)) in page.arcs.iter().enumerate() {
        let [x, y] = arc.centre;
        let c = point(x, y);
        if arc.sweep > TAU - 0.01 {
            let (id, r) = (format!("c{}", i + 1), arc.radius * mm);
            curves.push(json!({"id": id, "type": "circle", "c": c, "r": r, "construction": true}));
        } else {
            // With y up the arc runs the other way round.
            let id = format!("a{}", i + 1);
            let [a, b] = [arc.from + arc.sweep, arc.from]
                .map(|t| point(x + arc.radius * t.cos(), y + arc.radius * t.sin()));
            curves.push(
                json!({"id": id, "type": "arc", "c": c, "a": a, "b": b, "construction": true}),
            );
        }
    }
    json!({"points": points, "curves": curves, "constraints": []})
}

/// The ids of the sheet are 1 and 2.
pub const FIRST: u64 = 3;
/// mm between the sheet and the part.
const APART: f64 = 20.0;

/// What stands in the design besides the sheet.
#[derive(Default)]
pub struct More {
    pub params: Vec<Value>,
    pub unit: Named,
    pub features: Vec<Value>,
    pub body: Option<String>,
    /// Where the part begins from the left, in mm. The sheet lies left of it.
    pub from: Option<f64>,
    /// The views, when there is no part.
    pub sketches: Option<Sketches>,
    /// The name of the design. Without one it is called after the file.
    pub title: String,
}

impl More {
    /// There is no part: what is there instead. `name`: that of the drawing.
    pub fn without(&mut self, there: Without, name: Option<&str>) -> Kept {
        self.title = title(name);
        self.params = there.params;
        self.unit = there.unit;
        self.sketches = there.sketches;
        there.kept
    }
}

/// The picture, with the paper as wide as it is. What it has more in height than the page stands above it (mark.rs).
fn canvas(p: &Picture, page: &Page, left: f64, mm: f64, seen: bool) -> Value {
    let width = page.width * mm;
    let high = width * f64::from(p.pixels[1]) / f64::from(p.pixels[0]);
    json!({
        "id": 2, "name": NAME, "format": "png", "data": base64(&p.png), "pixels": p.pixels,
        "plane": {"type": "origin", "name": "XY"}, "center": [left + width / 2.0, high / 2.0], "width": width,
        "opacity": 1.0, "locked": true, "visible": seen,
    })
}

/// `page`: none when the sizes come from a saved file.
///
/// A finished part comes alone (#188): then the original is one picture, hidden, so that one eye in the browser shows it. Its
/// lines would be a second one in another folder. Without a part the sheet is shown, and its views as sketches at the same places;
/// all its lines are a sketch too, which is hidden as long as there are views.
pub fn design(page: Option<&Page>, picture: Option<&Picture>, more: &More) -> Value {
    let alone = more.body.is_some();
    let views = more.sketches.as_ref();
    let mm = views.map_or(MM, |s| s.by);
    let (its, own) = views.map_or_else(Default::default, |s| s.features(FIRST));
    let params = [more.params.as_slice(), &own].concat();
    let mut features = Vec::new();
    let mut canvases = Vec::new();
    let mut hidden = Vec::new();
    if let Some(page) = page {
        // Views on their own planes stand beside the sheet, as a part does.
        let from = more.from.or(views.and_then(Sketches::begins));
        let left = from.map_or(0.0, |x| x - APART - page.width * mm);
        canvases.extend(picture.map(|p| canvas(p, page, left, mm, !alone)));
        if !alone || picture.is_none() {
            let plane = json!({"type": "origin", "name": "XY"});
            features.push(json!({
                "id": 1, "name": NAME, "type": "sketch", "plane": plane, "sketch": sketch(page, left, mm),
            }));
            if alone || views.is_some() {
                hidden.push(1);
            }
        }
    }
    let added = more.features.len() + its.len();
    features.extend(more.features.iter().cloned().chain(its));
    let mut out = json!({
        "format": FORMAT, "name": more.title, "units": "mm", "params": params,
        "next_id": FIRST + added as u64, "features": features, "canvases": canvases,
    });
    more.unit.put(&mut out);
    if let Some(body) = &more.body {
        out["reserved_body_names"] = json!([body]);
    }
    if !hidden.is_empty() {
        out["visibility"] = json!({"hidden_sketches": hidden});
    }
    out
}

#[cfg(test)]
mod tests {
    use super::base64;

    #[test]
    fn base64_is_that_of_rfc_4648() {
        for (plain, coded) in [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foob", "Zm9vYg=="),
            ("foobar", "Zm9vYmFy"),
        ] {
            assert_eq!(base64(plain.as_bytes()), coded);
        }
    }
}
