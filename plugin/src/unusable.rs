//! The sizes that stand on a drawing and that no part can go by. They still say that the drawing has a size there (#201).
//! Provenance: original code. The rules are docs/decisions/201-assumed.md.

use crate::build::flat::is_thickness;
use crate::build::given::Turn;
use crate::file::{Dimension, File, Kind};
use crate::general::Role;

#[derive(Clone, Debug, PartialEq)]
pub struct Unusable {
    pub kind: Kind,
    pub text: String,
    /// In mm. None when the number can be another one.
    pub value: Option<f64>,
    /// None when no line was found.
    pub points: Vec<[f64; 2]>,
    /// Around its text, the lower left one first and then on along its line. None when nobody knows where it stands.
    pub corners: Option<[[f64; 2]; 4]>,
}

impl Unusable {
    /// All its places, for what moves the whole sheet.
    pub fn places(&mut self) -> impl Iterator<Item = &mut [f64; 2]> {
        let corners = self.corners.iter_mut().flatten();
        self.points.iter_mut().chain(corners)
    }
}

/// The sizes that the importer left out, and those in the file without a number or a line: some of these stop no part, such as one
/// for reference.
pub fn unusable(file: &File, turn: &Turn) -> Vec<Unusable> {
    let bare = |d: &&Dimension| {
        // The builder finds the place of a round without a line, but not of one for reference.
        let no_place = d.kind == Kind::Length || d.role == Some(Role::Reference);
        let lost = d.value.is_none() || no_place && d.points.is_empty();
        d.kind != Kind::Note && lost && !is_thickness(d)
    };
    let by = |d: &Dimension| d.unit.or(file.drawing.unit).map(|u| u.factor());
    let own = file.dimensions.iter().filter(bare).map(|d| Unusable {
        kind: d.kind,
        text: d.text.clone().unwrap_or_default(),
        value: d
            .value
            .filter(|_| d.other_readings.is_empty())
            .and_then(|v| Some(v * by(d)?)),
        points: d.points.clone(),
        corners: None,
    });
    let all = own.chain(file.unusable.iter().cloned());
    all.map(|mut u| {
        u.places().for_each(|p| *p = turn.at(*p));
        u
    })
    .collect()
}
