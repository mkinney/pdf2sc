//! What one size of the reader is in a file of dimensions: its words, its kind, whether it is doubtful, and what is
//! known of one that no part can go by.
//! Provenance: port of `propose` in `web/page/proposals.js`, of this repository; moved out of sizes.rs.

use pdf2sc_plugin::file;
use pdf2sc_plugin::short;
use pdf2sc_plugin::unusable::Unusable;
use pdf2sc_reader::sizes::{Doubt, Kind, Size};

pub fn words(size: &Size) -> Option<String> {
    let reference = size.reference.then(|| "for reference".to_string());
    let all = reference.into_iter().chain(size.words.iter().cloned());
    let all: Vec<String> = all.collect();
    Some(short(&all.join(", "), 200)).filter(|w| !w.is_empty())
}

pub fn kind_of(kind: Kind) -> file::Kind {
    match kind {
        Kind::Length => file::Kind::Length,
        Kind::Diameter => file::Kind::Diameter,
        Kind::Radius => file::Kind::Radius,
        Kind::Angle => file::Kind::Angle,
    }
}

/// Whether its own number or its place is not sure. What is drawn beside it, as lines (#50, #366) or as a sign that nobody knows (#301),
/// says nothing against either.
pub fn is_doubtful(size: &Size) -> bool {
    let beside = |d: &Doubt| matches!(d, Doubt::DrawnText | Doubt::Beside | Doubt::UnreadSign);
    let own = !size.doubts.iter().all(beside);
    !size.others.is_empty() || own || size.fits == Some(false)
}

/// What is known of a size that no part can go by. `unit`: "inch" or "mm", of the sheet.
pub fn unusable(size: &Size, unit: &str) -> Unusable {
    // That it has no line, or stands at an odd place or by a word, says nothing against its number. Digits, a point or a unit
    // beside it can.
    let is_word = |t: &str| t.chars().filter(|c| c.is_alphabetic()).count() > 3;
    let harmless = |d: &Doubt| match d {
        Doubt::NotJoined | Doubt::Where(_) | Doubt::Picture => true,
        Doubt::Near(t) => is_word(t) && !t.contains(|c: char| c.is_numeric()),
        _ => false,
    };
    let sure = size.others.is_empty() && size.doubts.iter().all(harmless);
    let unit = if unit == "inch" {
        file::Unit::Inch
    } else {
        file::Unit::Mm
    };
    Unusable {
        value: size.value.filter(|_| sure).map(|v| v * unit.factor()),
        kind: kind_of(size.kind),
        text: size.text.clone(),
        points: size.points.clone(),
        corners: Some(size.corners),
    }
}
