//! Prints the sizes, the unit and the scale of the first page of each PDF as JSON, one line for a file, for web/tests/sizes.mjs.
//! Usage: cargo run --example sizes -- <file.pdf>... Provenance: original code.

use pdf2sc_reader::Drawing;
use pdf2sc_reader::sizes::{
    About, Common, Doubt, Field, For, General, Kind, Note, Size, Sizes, State,
};
use serde_json::{Value, json};

/// The name of a doubt without what it tells, "Near"; of a word that the page has a sentence for, the word too: "Word(Typical)".
fn code(doubt: &Doubt) -> String {
    let name = format!("{doubt:?}");
    let whole = matches!(doubt, Doubt::Word(_));
    let end = name.find(['(', ' ', '{']).filter(|_| !whole);
    name[..end.unwrap_or(name.len())].into()
}

fn doubts(all: &[Doubt]) -> Vec<Value> {
    let one = |d: &Doubt| json!([code(d), d.to_string()]);
    all.iter().map(one).collect()
}

fn size(s: &Size) -> Value {
    let kind = match s.kind {
        Kind::Length => "length",
        Kind::Diameter => "diameter",
        Kind::Radius => "radius",
        Kind::Angle => "angle",
    };
    let tolerance = s.tolerance.map(|t| json!([t.upper, t.lower]));
    json!({
        "kind": kind, "text": s.text, "value": s.value, "tolerance": tolerance, "count": s.count, "counted": s.counted, "others": s.others,
        "words": s.words, "points": s.points, "fits": s.fits, "reference": s.reference, "basic": s.basic, "sure": s.sure(),
        "at": s.at, "alike": s.alike, "doubts": doubts(&s.doubts), "told": s.told,
    })
}

fn note(n: &Note) -> Value {
    let about = match n.about {
        About::Thread => "thread",
        About::Depth => "depth",
        About::Other => "other",
    };
    json!({"about": about, "text": n.text, "count": n.count, "at": n.at, "doubts": doubts(&n.doubts)})
}

fn common(c: &Common) -> Value {
    let rules = c.rules.iter().map(|r| {
        let (of, places) = match r.of {
            For::All => ("all", None),
            For::Decimals(places) => ("decimals", places),
            For::Fractions => ("fraction", None),
            For::Angles => ("angle", None),
        };
        json!({"for": of, "places": places, "upper": r.tolerance.upper, "lower": r.tolerance.lower})
    });
    json!({"rules": rules.collect::<Vec<_>>(), "standard": c.standard})
}

fn general(g: &General) -> Value {
    let state = match g.questions.is_empty() {
        // Taken, and a person has to look: that is not sure (docs/decisions/311-sheet-facts.md, point 4).
        true if g.basic.is_some() => "basic",
        true if g.sure() && !g.alone.is_empty() => "marked",
        true if g.sure() => "read",
        true => "none",
        false => "doubt",
    };
    let own = common(&Common {
        rules: g.rules.clone(),
        standard: g.standard.clone(),
    });
    let doubts = g.questions.iter().map(|q| {
        let why = format!("{:?}", q.why).to_lowercase();
        json!({"text": q.text, "why": why, "use": q.says.as_ref().map(common)})
    });
    json!({
        "state": state, "text": g.text, "rules": own["rules"], "standard": g.standard, "unit": g.unit.map(|u| u.to_string()),
        "place": if g.in_title { "in the title block" } else { "on the drawing" }, "part": g.in_part, "angles": g.angles,
        "doubts": doubts.collect::<Vec<_>>(),
    })
}

fn field(f: &Field) -> Value {
    json!({"text": f.text, "others": f.others, "says": f.says})
}

fn as_json(got: &Sizes) -> Value {
    let state = match got.scale.state {
        State::None => "none",
        State::Lines => "lines",
        State::Words => "words",
        State::Agree => "agree",
        State::Differ => "differ",
        State::Unit => "unit",
    };
    let left = got.left.iter();
    let others = got.kinds.others.iter();
    let others = others.map(|o| json!([o.text, o.unit.to_string(), format!("{:?}", o.by)]));
    json!({
        "unit": got.unit.map(|u| u.to_string()),
        "units": got.units.iter().map(ToString::to_string).collect::<Vec<_>>(),
        "kind": got.kinds.kind.map(|k| format!("{k:?}").to_lowercase()), "others": others.collect::<Vec<_>>(),
        "foreign": got.foreign, "scale": state, "perPoint": got.scale.per_point, "perWords": got.scale.per_words,
        "said": got.scale.said, "fit": got.scale.fit, "of": got.scale.of,
        "sizes": got.sizes.iter().map(size).collect::<Vec<_>>(),
        "notes": got.notes.iter().map(note).collect::<Vec<_>>(),
        "general": general(&got.general), "plan": got.plan, "bare": got.bare,
        "numbered": got.numbered.iter().map(|n| json!([n.number, n.beside])).collect::<Vec<_>>(),
        "title": {
            "part_name": field(&got.title.part_name), "drawing_number": field(&got.title.drawing_number),
            "revision": field(&got.title.revision), "material": field(&got.title.material),
        },
        "left": left.map(|l| json!([l.text, l.why.said()])).collect::<Vec<_>>(),
    })
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    for path in std::env::args().skip(1) {
        let page = Drawing::open(std::fs::read(path)?)?.read(0);
        let line = match page.and_then(|mut page| page.sizes_settled(None)) {
            Ok(sizes) => as_json(&sizes),
            Err(why) => json!({"refused": why.to_string()}),
        };
        println!("{line}");
    }
    Ok(())
}
