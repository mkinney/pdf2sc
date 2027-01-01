//! Which question comes first when the sizes alone make no part (#201). The importer proposes by it in its report, and the page asks by
//! it: the order stands only here (docs/decisions/201-asked.md).
//! Provenance: original code. When an answer makes a part, only build/, plate.rs and measured.rs say.

use crate::answers::{ONE_VIEW, has_thickness, thick};
use crate::assume::{Taken, take_all, undo};
use crate::build::Stop;
use crate::build::num::sizes_in;
use crate::build::places::NO_SIZE;
use crate::build::views::NO_PROJECTION;
use crate::build::walls::NO_DEPTH_AT_ALL;
use crate::file::{Dimension, File, Kind};
use crate::measured::measure;
use crate::plate::{Plate, plate_of};

/// What can still be asked: not what the person has answered, nor what there is no way to answer.
pub struct Open {
    /// "Is this one flat plate?"
    pub plate: bool,
    /// All missing sizes in one list.
    pub lines: bool,
    /// One length alone. The importer's form has no field for it.
    pub length: bool,
    /// As in `assume`.
    pub middle: bool,
}

pub enum First {
    /// One view, and nobody says how thick it is. That alone can be enough.
    Thickness,
    Plate(Plate),
    /// The sizes that the lines show, and what is to say about each of them.
    Lines(Vec<Dimension>, Vec<Taken>),
    Length,
    /// The reason itself is the question: how the views stand, how deep a hole is, a number that nobody could read.
    Reason,
    /// All of them were tried, and none makes a part.
    Nothing,
}

/// The largest length in mm: so thick that each depth fits into the part.
pub fn largest(file: &File) -> f64 {
    let lengths = file.dimensions.iter().filter(|d| d.kind != Kind::Angle);
    let factor = file.drawing.unit.map_or(1.0, |u| u.factor());
    lengths.filter_map(|d| d.value).fold(1.0, f64::max) * factor
}

/// Whether the thickness alone makes a part of the one view. Then nobody has to know what goes through.
fn thickness_is_enough(file: &mut File, middle: bool) -> bool {
    thick(file, largest(file));
    let (taken, stop) = take_all(file, middle);
    undo(file, taken);
    file.dimensions.pop();
    stop.is_none()
}

/// The reason itself is the question: another view can show that the hole ends, and a number that stands there is better than any
/// answer.
fn is_the_question(file: &File, why: &Stop) -> bool {
    let is_hole = why.rule == NO_DEPTH_AT_ALL && sizes_in(&why.about).next().is_some();
    is_hole || why.rule == NO_SIZE && !file.unusable.is_empty()
}

/// Whether a plate would hide what a person can say. How the views stand is no loss when all others show only its edge.
pub fn hides_a_question(file: &File, why: &Stop, edges_only: bool) -> bool {
    is_the_question(file, why) || why.rule == NO_PROJECTION && !edges_only
}

/// `why`: what stops `assume` on this file. The file is as it was then.
pub fn first(file: &mut File, why: &Stop, open: &Open) -> First {
    let rule = why.rule.as_str();
    let is_open = rule == ONE_VIEW && !has_thickness(file);
    if is_open && (!open.plate || thickness_is_enough(file, open.middle)) {
        return First::Thickness;
    }
    if is_the_question(file, why) {
        return First::Reason;
    }
    let plate = open.plate.then(|| plate_of(file, open.middle)).flatten();
    let plate = match plate {
        // All other views show only its edge.
        Some(plate) if plate.whole && plate.edges_only => return First::Plate(plate),
        other => other,
    };
    if is_open {
        return First::Thickness;
    }
    // The views make a part as soon as somebody says how they stand, and the plate would lose what they show.
    if rule == NO_PROJECTION {
        return First::Reason;
    }
    let given = file.dimensions.len();
    let measured = measure(file, open.middle).ok();
    let new = file.dimensions.split_off(given);
    let can = measured.is_some();
    // What belongs to a thread is taken without a yes. A list of nothing else would come again after it.
    let stands_alone = new.iter().any(|d| !d.of_thread);
    if let Some(taken) = measured.filter(|_| open.lines && stands_alone) {
        // One length alone the person types.
        if !(open.length && taken.len() < 2 && why.gap.is_some()) {
            return First::Lines(new, taken);
        }
    }
    // One length after the other, and at the end no part: then the one answer that makes one comes first.
    let plate = match plate {
        Some(plate) if plate.whole && !can => return First::Plate(plate),
        other => other,
    };
    if open.length && rule == NO_SIZE && why.gap.is_some() {
        return First::Length;
    }
    match plate {
        Some(plate) => First::Plate(plate),
        None if can => First::Reason,
        None => First::Nothing,
    }
}
