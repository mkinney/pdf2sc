//! The design: the part from its parameters, and the drawing that it was made from, hidden. Or without a part the drawing with its
//! views as sketches (#201).
//! Provenance: original code; the fields are those of SolidCraft's design format (crates/doc, v0.75.0), as in the importer.

use crate::features::written;
use crate::part::Built;
use crate::png::Picture;
use pdf2sc_plugin::file::{File, PageUnit};
use pdf2sc_plugin::mark::NAME;
use pdf2sc_plugin::sketches::Sketches;
use pdf2sc_plugin::unit_named::Named;
use serde_json::{Value, json};

/// The design format of SolidCraft 0.75.0. A newer one opens it too; an older one says that it needs an update.
const FORMAT: &str = "solidcraft/104";
/// The canvas has the id 1.
const FIRST: u64 = 2;
/// mm between the sheet and the part.
const APART: f64 = 20.0;
/// mm: how long a picture is that does not say how large its paper was, as an A4 sheet.
const LONG: f64 = 297.0;

/// How wide the drawing is on paper, in mm, as the person has turned it.
pub struct Paper {
    wide: f64,
    /// mm for one unit of the page.
    unit: f64,
}

impl Paper {
    pub fn new(file: &File) -> Self {
        let page = &file.drawing.page;
        let lies = (file.drawing.turn / 90.0).round() as i64 % 2 != 0;
        let (wide, high) = if lies {
            (page.height, page.width)
        } else {
            (page.width, page.height)
        };
        let mm = match page.unit {
            PageUnit::Pt => 25.4 / 72.0,
            PageUnit::Px => LONG / wide.max(high),
        };
        Paper {
            wide: wide * mm,
            unit: mm,
        }
    }
}

pub fn design(built: &Built, unit: &Named, paper: &Paper, picture: Option<&Picture>) -> Value {
    let made = written(&built.features, &built.params.names, &built.body, FIRST);
    let params = [built.params.all.as_slice(), &made.params].concat();
    // Left of the part, so that it covers nothing when somebody shows it. A finished part comes alone.
    let left = built.ends()[0][0] - APART - paper.wide;
    let canvas = picture.map(|p| canvas(p, left, paper.wide, false));
    let mut out = whole("", &params, &made.features, canvas);
    out["reserved_body_names"] = json!([built.body]);
    unit.put(&mut out);
    out
}

/// `title`: it says that this is no part. The drawing is as large as the sketches of its views. It lies under them, or left of them when
/// they lie on their own planes.
pub fn without_part(
    title: &str,
    sketches: Option<&Sketches>,
    params: &[Value],
    unit: &Named,
    paper: &Paper,
    picture: Option<&Picture>,
) -> Value {
    let wide = paper.wide / paper.unit * sketches.map_or(paper.unit, |s| s.by);
    let (features, own) = sketches.map_or_else(Default::default, |s| s.features(FIRST));
    let params = [params, &own].concat();
    let begins = sketches.and_then(Sketches::begins);
    let left = begins.map_or(0.0, |x| x - APART - wide);
    let canvas = picture.map(|p| canvas(p, left, wide, true));
    let mut out = whole(title, &params, &features, canvas);
    unit.put(&mut out);
    out
}

fn canvas(p: &Picture, left: f64, wide: f64, seen: bool) -> Value {
    let high = wide * f64::from(p.pixels[1]) / f64::from(p.pixels[0]);
    json!({
        "id": 1, "name": NAME, "format": "png", "data": "", "image_blob": p.name, "pixels": p.pixels,
        "plane": {"type": "origin", "name": "XY"}, "center": [left + wide / 2.0, high / 2.0],
        "width": wide, "opacity": 1.0, "visible": seen, "locked": true,
    })
}

fn whole(name: &str, params: &[Value], features: &[Value], canvas: Option<Value>) -> Value {
    let canvases: Vec<Value> = canvas.into_iter().collect();
    json!({
        "format": FORMAT, "name": name, "units": "mm", "params": params, "next_id": FIRST + features.len() as u64,
        "features": features, "canvases": canvases,
    })
}
