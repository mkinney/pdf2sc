//! The questions that a person new to CAD can answer when the sizes alone make no part (#201): whether it is one flat plate, all
//! missing lengths in one list, one line that does not fit the others, and whether it is one round part (#188). What is asked about
//! is lit up in the drawing: `points` are the ends of its lines, two for each.
//! Provenance: original code. When a yes makes a part, and which one comes first, only the plugin's rules
//! say (first.rs, plate.rs, measured.rs, build/look_odd.rs, build/turned_reading.rs).

use pdf2sc_plugin::answers::has_thickness;
use pdf2sc_plugin::assume::Taken;
use pdf2sc_plugin::build::given::Turn;
use pdf2sc_plugin::build::page::{Line, P};
use pdf2sc_plugin::build::turned_reading::Round;
use pdf2sc_plugin::file::{Dimension, File, Kind};
use pdf2sc_plugin::plate::Plate;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// The question in the shape that the page knows; `choices` as in make.rs.
pub fn ask(what: &str, text: &str, sizes: &[usize], choices: &Value) -> Value {
    json!({"state": "ask", "what": what, "text": text, "sizes": sizes, "choices": choices})
}

fn round(v: f64, by: f64) -> f64 {
    (v * by).round() / by
}

/// The places of the file, for some of the page as it is turned.
pub fn on_the_file(file: &File, points: &[P]) -> Vec<P> {
    let Ok(turn) = Turn::new(file.drawing.turn) else {
        return Vec::new();
    };
    let back = |p: &P| turn.back(*p).map(|v| round(v, 100.0));
    points.iter().map(back).collect()
}

/// "Is this one flat plate?"
pub fn plate(file: &File, plate: &Plate) -> Value {
    let known = has_thickness(file);
    let mut text = "Is this one flat plate, cut right through?".to_string();
    if !known {
        text += " How thick is it?";
    }
    if !plate.edges_only {
        text += " It is made from the marked view, without what the other views show.";
    }
    let choices = if known {
        json!([{"say": "Yes, one flat plate", "plate": plate.at}])
    } else {
        json!([])
    };
    let mut out = ask("plate", &text, &[], &choices);
    out["plate"] = json!(plate.at);
    let factor = file.drawing.unit.map_or(1.0, |u| u.factor());
    out["value"] = json!(plate.thick.map(|mm| round(mm / factor, 1e4)));
    let [x0, y0, x1, y1] = plate.bounds;
    let ends = [
        [x0, y0],
        [x1, y0],
        [x1, y0],
        [x1, y1],
        [x1, y1],
        [x0, y1],
        [x0, y1],
        [x0, y0],
    ];
    out["points"] = json!(on_the_file(file, &ends));
    out
}

/// The depth of a drill or the angle of its point, in words. None for a size that can stand alone.
fn of_drill(d: &Dimension) -> Option<String> {
    let value = d.value.filter(|_| d.of_thread)?;
    match d.kind {
        Kind::Angle => Some(format!("the point of a drill: {value}\u{b0}")),
        _ => Some(format!("a drill, {value} {} deep", d.unit?.sign())),
    }
}

/// All sizes that no text gives and the lines show, in one list.
pub fn lengths(new: &[Dimension], taken: &[Taken]) -> Value {
    let many = taken.len();
    let text = if many == 1 {
        "The page found no number for 1 size, and the lines of the drawing show it. Take it?".into()
    } else {
        format!(
            "The page found no numbers for {many} sizes, and the lines of the drawing show them. Take them all?"
        )
    };
    let choices =
        json!([{"say": "Yes, take what the lines show, and mark it \"check this\"", "take": true}]);
    let mut out = ask("lengths", &text, &[], &choices);
    let ends = new.iter().flat_map(|d| d.points.iter().take(2));
    out["points"] = json!(ends.collect::<Vec<_>>());
    // `whole` goes into the mark of the size: what the lines measure, and what was taken for it. `says`: what the page shows and does
    // not take. The work of the page has no place for the depth of a drill and the angle of its point, each with its thread. After the
    // yes nothing else is missing, and the rules take both themselves, as on a sheet without a list.
    let item = |(d, t): (&Dimension, &Taken)| json!({"kind": d.kind, "text": d.text, "value": d.value, "points": d.points, "whole": t.whole, "by": d.read_by.name, "says": of_drill(d)});
    out["items"] = json!(new.iter().zip(taken).map(item).collect::<Vec<_>>());
    out
}

/// What a yes to "Is this one round part?" is for: the ids of the lengths without a sign, and the circles. A yes to something else is
/// none to this.
#[derive(Serialize, Deserialize, PartialEq, Eq)]
pub struct AsRound {
    signs: Vec<String>,
    end: bool,
}

impl AsRound {
    pub fn new(file: &File, its: &Round) -> Self {
        let id = |i: &usize| Some(file.dimensions.get(*i)?.id.clone());
        AsRound {
            signs: its.signs.iter().filter_map(id).collect(),
            end: its.end,
        }
    }
}

/// "Is this one round part?" `ends`: those of a length that the reader took as a diameter. What it has now are places on a circle.
pub fn round_part(
    file: &File,
    its: &Round,
    ends: &BTreeMap<usize, [P; 2]>,
    called: &dyn Fn(usize) -> String,
) -> Value {
    let mut text = "Is this one round part?".to_string();
    let names: Vec<String> = its.signs.iter().map(|i| called(*i)).collect();
    match names.as_slice() {
        [] => {}
        [one] => {
            text += &format!(" The size {one} has no sign for a diameter, and is taken as one.")
        }
        all => {
            let all = all.join(", ");
            text +=
                &format!(" The sizes {all} have no sign for a diameter, and are taken as such.");
        }
    }
    if its.end {
        text += " The circles do not stand in line with its side, and are taken as its end.";
    }
    let choices = json!([{"say": "Yes, one round part", "round": AsRound::new(file, its)}]);
    let mut out = ask("round", &text, &its.signs, &choices);
    let points = |i: &usize| {
        let own = file.dimensions.get(*i).map(|d| d.points.as_slice());
        ends.get(i).map(<[P; 2]>::as_slice).or(own)
    };
    let ends = its.signs.iter().filter_map(points);
    out["points"] = json!(ends.flat_map(|p| p.iter().take(2)).collect::<Vec<_>>());
    out
}

/// "Build it all the same?" `about`: which line it is, and what the others show there.
pub fn line(file: &File, about: &str, (a, b): Line) -> Value {
    let text = format!(
        "One line does not fit the others. {} Build the part all the same?",
        about
    );
    let points = json!(on_the_file(file, &[a, b]));
    let choices = json!([{"say": "Yes, and mark it \"check this\"", "despite": points}]);
    let mut out = ask("line", &text, &[], &choices);
    out["points"] = points;
    out
}
