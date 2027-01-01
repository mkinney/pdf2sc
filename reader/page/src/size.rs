//! One size or note as the page shows it: how sure it is as a number, and why a person has to look at it.
//! Provenance: the form and the shares are those of `finish` in `web/page/read.js`, of this repository.

use pdf2sc_reader::sizes::{About, Doubt, InFrame, Kind, Note, Off, Size, Word};
use serde_json::{Value, json};

const SURE: f64 = 0.98;
const SURE_NOTE: f64 = 0.95;
/// A text that is no number that anybody can read.
const UNREAD: f64 = 0.1;

/// What is left of being sure with this doubt. The page calls less than 0.8 a doubt by itself; any doubt here asks for a look.
fn left_by(doubt: &Doubt) -> f64 {
    match doubt {
        Doubt::DoesNotFit => 0.4,
        // `UnreadSign`: the page saves no reason, only that a size is doubtful, and it does that below 0.6 (proposals.js).
        Doubt::NotJoined | Doubt::NoSign | Doubt::UnreadSign => 0.5,
        Doubt::NotTheSame { .. } | Doubt::Rough(_) => 0.6,
        Doubt::OddSign | Doubt::Hidden(_) => 0.7,
        Doubt::Among(_) | Doubt::TimesOrBy(..) => 0.75,
        Doubt::AsNear(_)
        | Doubt::OnlyFits
        | Doubt::Pushed
        | Doubt::LetterN
        | Doubt::MaybeLimits(_)
        | Doubt::CrossedBar
        | Doubt::Where(_) => 0.8,
        // It asks, and the number itself is read without any doubt.
        Doubt::Chamfer(_) | Doubt::MaybeChamfer(_) | Doubt::Circles { .. } => 1.0,
        Doubt::OtherCircle
        | Doubt::TwoLimits(..)
        | Doubt::OneLimit(_)
        | Doubt::Frame
        | Doubt::Word(Word::Typical | Word::Basic | Word::Spaced) => 0.95,
        _ => 0.9,
    }
}

fn sure(from: f64, doubts: &[Doubt]) -> f64 {
    let left: f64 = doubts.iter().map(left_by).product();
    (from * left * 100.0).round() / 100.0
}

/// Each sentence once.
fn hints(doubts: &[Doubt], told: &[String], frames: &[&str]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let say = |d: &Doubt| match (d, frames) {
        (Doubt::Frame, [_, ..]) => format!(
            "A tolerance frame stands at it, and is not read: {}.",
            frames.join(", ")
        ),
        _ => d.to_string(),
    };
    for text in doubts.iter().map(say).chain(told.iter().cloned()) {
        if !out.contains(&text) {
            out.push(text);
        }
    }
    out
}

/// `frames`: what the tolerance frames at it say. That goes with its words, and into nothing else of it. `basic`: the note that calls
/// each plain size basic.
pub fn size(s: &Size, frames: &[InFrame], basic: Option<&str>) -> Value {
    let frames = frames.iter().filter(|f| f.sizes.contains(&s.at));
    let framed: Vec<&str> = frames.map(|f| f.text.as_str()).collect();
    let kind = match s.kind {
        Kind::Length => "length",
        Kind::Diameter => "diameter",
        Kind::Radius => "radius",
        Kind::Angle => "angle",
    };
    let unread = |d: &Doubt| matches!(d, Doubt::Unread(_) | Doubt::Strange);
    // Its text stands in its words then, and nothing is said to be a number.
    let is_unread = s.value.is_none() && s.doubts.iter().any(unread);
    let mut hints = hints(&s.doubts, &s.told, &framed);
    if s.basic {
        hints.push(match basic {
            Some(note) => format!("Basic size: the exact one. The drawing says so: {note}"),
            None => "Basic size (in a box): the exact one, its tolerance stands in a frame.".into(),
        });
    }
    if s.reference {
        hints.push("In brackets or marked REF: only for reference.".to_string());
    }
    // The length that it is when the person says that the part is not round (web/page/no-sign.js).
    let no_sign = s.doubts.iter().find_map(|d| match d {
        Doubt::AsDiameter(its) => Some(its.ends),
        _ => None,
    });
    let tolerance = s.tolerance.filter(|_| s.value.is_some());
    let words = s.words.iter().map(String::as_str);
    let words: Vec<&str> = words.chain(framed.iter().copied()).collect();
    let words = Some(words.join(", ")).filter(|w| !w.is_empty());
    json!({
        "kind": kind, "about": null, "text": (!is_unread).then_some(&s.text), "value": s.value,
        "tolerance": tolerance.map(|t| json!({"upper": t.upper, "lower": t.lower})),
        "count": s.count, "counted": s.counted, "others": s.others, "hints": hints, "points": s.points, "fits": s.fits,
        "sure": if is_unread { UNREAD } else { sure(SURE, &s.doubts) },
        "reference": s.reference, "basic": s.basic, "words": words,
        "look": !s.doubts.is_empty() || s.reference, "box": s.corners, "at": s.at,
        "alike": Some(&s.alike).filter(|a| !a.is_empty()), "noSign": no_sign,
    })
}

/// A row of a table of holes that fits no circle: a size that is missing on the drawing. Without a number nothing is built from it,
/// here and in the plugin, until the person has marked its circle or taken it out.
pub fn off(row: &Off) -> Value {
    json!({
        "kind": "diameter", "about": null, "name": format!("hole {} of the table", row.name), "text": null, "value": null,
        "tolerance": null, "count": 1, "counted": false, "others": [], "points": [], "fits": null, "sure": UNREAD,
        "hints": ["No circle fits this row of the table of holes: the place or the size there is another one than that of the circle. Mark the circle and type its size, or delete the row when the part has no such hole."],
        "reference": false, "basic": false, "words": row.text, "look": true, "box": row.corners, "at": row.corners[0], "alike": null,
    })
}

/// `page`: its width and its height. A note points at its own text.
pub fn note(n: &Note, page: [f64; 2]) -> Value {
    let about = match n.about {
        About::Thread => "thread",
        About::Depth => "depth",
        About::Other => "other",
    };
    let on = [0, 1].map(|i| n.at[i].clamp(0.0, page[i]));
    json!({
        "kind": "note", "about": about, "text": n.text, "value": null, "tolerance": null, "count": n.count, "others": [],
        "hints": hints(&n.doubts, &[], &[]), "points": [on], "fits": null, "sure": sure(SURE_NOTE, &n.doubts), "reference": false,
        "basic": false, "words": null, "look": !n.doubts.is_empty(), "box": n.corners, "at": n.at,
    })
}
