//! Prints what the reader finds on each drawing as JSON, one line for a file. A PDF is opened as the importer opens it
//! (plugin/importer/src/opened.rs), turned upright when it must be, and so is a picture. Places are shares of the page, 0 to 1.
//! Usage: draftforge-read <file.pdf or picture>... Provenance: original code.

use pdf2sc_reader::scan::{Shot, format_of};
use pdf2sc_reader::shapes::Point;
use pdf2sc_reader::sizes::{About, Doubt, Kind, Note, Size};
use pdf2sc_reader::{Drawing, Page, Refusal};
use serde_json::{Value, json};

fn page(bytes: Vec<u8>) -> Result<(Page, bool), Refusal> {
    if format_of(&bytes).is_some() {
        return Ok((Shot::open(&bytes)?.read()?, false));
    }
    let (page, turn) = Drawing::open(bytes)?.read_upright(0)?;
    Ok((page, turn.is_some()))
}

/// The doubts of this one number. Each number from a picture says that it is from a picture, and that tells nothing about it.
fn doubts(all: &[Doubt]) -> Vec<String> {
    let own = all.iter().filter(|d| **d != Doubt::Picture);
    own.map(ToString::to_string).collect()
}

fn share(points: &[Point], [w, h]: [f64; 2]) -> Vec<Point> {
    points.iter().map(|p| [p[0] / w, p[1] / h]).collect()
}

fn size(s: &Size, page: [f64; 2]) -> Value {
    let kind = match s.kind {
        Kind::Length => "length",
        Kind::Diameter => "diameter",
        Kind::Radius => "radius",
        Kind::Angle => "angle",
    };
    json!({
        "kind": kind, "text": s.text, "value": s.value, "count": s.count, "words": s.words, "fits": s.fits, "sure": s.sure(),
        "doubts": doubts(&s.doubts), "corners": share(&s.corners, page), "points": share(&s.points, page),
    })
}

fn note(n: &Note, page: [f64; 2]) -> Value {
    let kind = match n.about {
        About::Thread => "thread",
        About::Depth => "depth",
        About::Other => "other",
    };
    json!({"kind": kind, "text": n.text, "count": n.count, "doubts": doubts(&n.doubts), "corners": share(&n.corners, page)})
}

fn said(bytes: Vec<u8>) -> Result<Value, Refusal> {
    let (mut page, turned) = page(bytes)?;
    let got = page.sizes_settled(None)?;
    let paper = [page.width, page.height];
    Ok(json!({
        "page": paper, "turned": turned, "unit": got.unit.map(|u| u.to_string()), "scale": got.scale.said,
        "sizes": got.sizes.iter().map(|s| size(s, paper)).collect::<Vec<_>>(),
        "notes": got.notes.iter().map(|n| note(n, paper)).collect::<Vec<_>>(),
        "left": got.left.iter().map(|l| json!([l.text, l.why.said()])).collect::<Vec<_>>(),
    }))
}

fn main() -> std::io::Result<()> {
    for path in std::env::args().skip(1) {
        let line =
            said(std::fs::read(path)?).unwrap_or_else(|why| json!({"refused": why.to_string()}));
        println!("{line}");
    }
    Ok(())
}
