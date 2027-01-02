//! Prints what the reader finds on the first page of a PDF, as JSON, for web/tests/readers.mjs.
//! Usage: cargo run --example read -- <file.pdf>. Provenance: original code.

use pdf2sc_reader::{Drawing, Page, Pen};
use serde_json::{Value, json};

fn pen(pen: &Pen) -> Value {
    json!({"width": pen.width, "dash": pen.dash})
}

fn as_json(page: &Page) -> Value {
    let texts = page.texts.iter().map(|t| {
        json!({"text": t.text, "at": t.at, "along": t.along, "width": t.width, "height": t.height, "unsure": t.unsure})
    });
    let lines = page
        .lines
        .iter()
        .map(|(l, p)| json!({"a": l[0], "b": l[1], "pen": p.as_ref().map(pen)}));
    let arcs = page.arcs.iter().map(|(a, p)| {
        json!({"centre": a.centre, "radius": a.radius, "from": a.from, "sweep": a.sweep, "pen": pen(p)})
    });
    json!({
        "width": page.width, "height": page.height, "unseen": page.unseen, "images": page.images, "unsure": page.unsure,
        "texts": texts.collect::<Vec<_>>(), "lines": lines.collect::<Vec<_>>(), "arcs": arcs.collect::<Vec<_>>(),
        "fills": page.fills, "drawn_letters": page.drawn_letters,
    })
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args().nth(1).ok_or("usage: read <file.pdf>")?;
    let page = Drawing::open(std::fs::read(path)?)?.read(0)?;
    println!("{}", as_json(&page));
    Ok(())
}
