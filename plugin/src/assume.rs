//! Puts what can be taken for a missing size into the file of dimensions, one after the other, until there is a part (#201). The
//! importer and the page both do it here. Each thing that was taken comes back with the sentence that marks it "?? check this:".
//! When there is no part all the same, nothing stays in the file, and the person reads the question.
//! Provenance: original code. What can be taken, and what speaks against it, only build/lack.rs says.

use crate::answers::add;
use crate::build::Stop;
use crate::build::lack::{Lack, Lines};
use crate::build::num::sizes_in;
use crate::build::plan::{Which, plan_with};
use crate::file::{About, Dimension, File, Kind, New, Unit};
use crate::measure::tidy;
use crate::neat::{number, places};

/// Who has read a size that no text gives. By this the page knows it too (web/page/judge.js).
pub const MEASURED: &str = "measured from the lines";
/// The same for a radius that is half of a width that the drawing gives (#420).
pub const HALF: &str = "half of a printed width";
/// How the sentence about such a length, diameter or radius begins: "No size was read for this length, ...".
pub const NO_SIZE: &str = "No size was read for this";
/// What stands for the word CENTERED at a hole that was put into the middle without one. No word of a drawing becomes this: those
/// that the builder takes for CENTERED are in capital letters (given.rs).
pub const AS_DRAWN: &str = "drawn in the middle";

/// So many things are taken for one part, and no more: nobody would check them all, and the page has to answer soon.
const MOST: usize = 40;

/// Whether no text gives this size.
pub fn is_measured(d: &Dimension) -> bool {
    matches!(d.read_by.name.as_deref(), Some(MEASURED | HALF))
}

/// Whether it is half of a width, and no line was measured for it.
pub fn is_half(d: &Dimension) -> bool {
    d.read_by.name.as_deref() == Some(HALF)
}

/// What was in the file before.
enum Before {
    /// Not this size.
    Nothing,
    Count(f64),
    Elsewhere,
}

/// One thing that the drawing does not say.
pub struct Taken {
    /// The number of its size in the file.
    pub size: usize,
    /// The question about it, and all that is to say.
    pub ask: String,
    pub whole: String,
    before: Before,
}

impl Taken {
    /// Whether it is a size that was not in the file.
    pub fn is_new(&self) -> bool {
        matches!(self.before, Before::Nothing)
    }
}

/// `from`: the edge that it was measured from, in words. Without one it says in which view and which way.
fn measured(file: &mut File, kind: Kind, lines: Lines, from: Option<&str>) -> Taken {
    let unit = file.drawing.unit.unwrap_or(Unit::Mm);
    let (value, off) = (lines.mm / unit.factor(), lines.off / unit.factor());
    let n = number(value, off, unit);
    // One place more than the lines can tell shows how near the neat number is.
    let digits = places(off) + usize::from(n.neat);
    let sign = unit.sign();
    let taken = tidy(n.value, 6);
    let place = from.map_or(lines.way, |from| format!("from {from}"));
    let what = match kind {
        Kind::Diameter => "diameter",
        Kind::Radius => "radius",
        _ => "length",
    };
    let whole = format!(
        "{NO_SIZE} {what}, {place}. The lines measure {} \u{b1} {} {sign}, and {taken} {sign} was taken.{}",
        tidy(value, digits),
        tidy(off, digits),
        lines.more,
    );
    let d = add(file, kind, &taken.to_string());
    d.points = lines.points;
    (d.read_by.name, d.doubtful) = (Some(MEASURED.into()), true);
    d.read_by.who = crate::file::Who::Reader;
    Taken {
        size: file.dimensions.len() - 1,
        ask: format!("measured {place}"),
        whole,
        before: Before::Nothing,
    }
}

/// It is of the hole of this note about a thread (tap_drill.rs).
fn of_note(file: &mut File, one: &Taken, note: usize, change: impl Fn(&mut Dimension)) {
    let id = file.dimensions[note].id.clone();
    let d = &mut file.dimensions[one.size];
    (d.belongs_to, d.of_thread) = (New::says(id), true);
    change(d);
}

/// The radius of a round end, as half of the size across it.
fn half_of(file: &mut File, lines: Lines, width: f64) -> Taken {
    let unit = file.drawing.unit.unwrap_or(Unit::Mm);
    let [width, radius] = [width, lines.mm].map(|mm| tidy(mm / unit.factor(), 6));
    let sign = unit.sign();
    let whole = format!(
        "{NO_SIZE} radius, {}. Its two sides are {width} {sign} apart on the drawing and run into it, so half of that was taken: {radius} {sign}.{}",
        lines.way, lines.more,
    );
    let d = add(file, Kind::Radius, &radius.to_string());
    d.points = lines.points;
    (d.read_by.name, d.doubtful) = (Some(HALF.into()), true);
    d.read_by.who = crate::file::Who::Reader;
    Taken {
        size: file.dimensions.len() - 1,
        ask: "is it half of the width?".into(),
        whole,
        before: Before::Nothing,
    }
}

fn take_one(file: &mut File, lack: Lack, from: Option<&str>) -> Option<Taken> {
    let counted = |file: &mut File, size: usize, many: usize| {
        let count = &mut file.dimensions[size].count;
        Before::Count(std::mem::replace(count, many as f64))
    };
    Some(match lack {
        Lack::Not(_) => return None,
        Lack::Lines(lines) => measured(file, Kind::Length, lines, from),
        Lack::Round(kind, lines) => match lines.width {
            Some(width) => half_of(file, lines, width),
            None => measured(file, kind, lines, None),
        },
        Lack::Drill(note, lines) => {
            let mut one = measured(file, Kind::Length, lines, None);
            of_note(file, &one, note, |d| {
                (d.kind, d.about) = (Kind::Note, Some(About::Depth));
                d.text = d.text.take().map(|t| format!("{t} DEEP"));
            });
            one.ask = "does the drill go this deep behind its thread?".into();
            one.whole = format!(
                "The note says how deep the thread goes, and not the drill. {}",
                one.whole
            );
            one
        }
        Lack::Point(note, lines) => {
            let (off, way) = (tidy(lines.off, 1), lines.way);
            let degrees = lines.mm.round();
            let d = add(file, Kind::Angle, &degrees.to_string());
            (d.read_by.name, d.doubtful) = (Some(MEASURED.into()), true);
            (d.read_by.who, d.unit) = (crate::file::Who::Reader, Some(Unit::Degree));
            let one = Taken {
                size: file.dimensions.len() - 1,
                ask: "is this the angle of the drill's point?".into(),
                whole: format!(
                    "No size was read for the point of this drill, {way}. The lines measure {} \u{b1} {off} degrees, and {degrees} was taken.",
                    tidy(lines.mm, 1)
                ),
                before: Before::Nothing,
            };
            of_note(file, &one, note, |_| {});
            one
        }
        Lack::Middle(size) => {
            file.dimensions[size].in_the_middle = true;
            Taken {
                size,
                ask: "is it in the middle?".into(),
                whole: "No text says where this hole is. It is drawn in the middle of its view, and was put there.".into(),
                before: Before::Elsewhere,
            }
        }
        Lack::Diagonal(size) => {
            file.dimensions[size].in_the_middle = true;
            Taken {
                size,
                ask: "is it at 45 degrees?".into(),
                whole: "No text says at which angle the two holes of this size lie. It is drawn at 45 degrees and was taken so. When a round is drawn in the middle between them, they were put evenly about it.".into(),
                before: Before::Elsewhere,
            }
        }
        Lack::Equal(size, many) => Taken {
            size,
            ask: format!("is it for all {many} equal rounds?"),
            whole: format!(
                "It stands at one of {many} equal rounds, and no size was read at the others. It was taken for all of them."
            ),
            before: counted(file, size, many),
        },
        Lack::Chamfers(size, many) => Taken {
            size,
            ask: format!("is it for all {many} chamfers that are drawn this large?"),
            whole: format!(
                "The views show {many} edges of this chamfer, and the note does not say for how many it is. It was taken for all of them."
            ),
            before: counted(file, size, many),
        },
    })
}

/// The reason, and why nothing was taken there. `first`: where the first size was measured, which is the question when what was
/// measured is of no use, because nobody can look it up on the drawing. `most`: so many could be taken.
fn told(given: usize, most: usize, first: Option<Stop>, last: Stop) -> Stop {
    let of_measured = sizes_in(&last.about).any(|i| i >= given);
    let (mut stop, why) = match (first, last.lack.as_deref().cloned()) {
        (Some(first), _) if of_measured => {
            (first, "what they measure does not fit together".into())
        }
        (_, Some(Lack::Not(why))) => (last, why),
        // Only the person says yes to it (measured.rs).
        (_, Some(Lack::Round(..))) => return last,
        (Some(first), Some(_)) => (first, format!("more than {most} sizes are missing")),
        _ => return last,
    };
    stop.about += &format!("; it was not taken from the lines, because {why}");
    stop
}

/// Takes all that can be taken, and leaves it in the file also when there is still no part. `middle`: what is drawn in the
/// middle may be put there; not when the person has said that it is not meant so.
pub fn take_all(file: &mut File, middle: bool) -> (Vec<Taken>, Option<Stop>) {
    take(file, middle, false)
}

/// The same with the rounds that have no size, and with as many sizes as a file may have: the person has said yes to all of them, or
/// is asked for it.
pub fn take_everything(file: &mut File, middle: bool) -> (Vec<Taken>, Option<Stop>) {
    take(file, middle, true)
}

fn take(file: &mut File, middle: bool, all: bool) -> (Vec<Taken>, Option<Stop>) {
    let given = file.dimensions.len();
    let most = if all {
        crate::MAX_ROWS.saturating_sub(given)
    } else {
        MOST
    };
    let (mut taken, mut first) = (Vec::new(), None);
    loop {
        let Err(stop) = plan_with(file, Which::None) else {
            return (taken, None);
        };
        let may = |lack: &Lack| {
            let allowed = match lack {
                Lack::Middle(_) | Lack::Diagonal(_) => middle,
                Lack::Round(..) => all,
                _ => true,
            };
            allowed && taken.len() < most
        };
        let lack = stop.lack.as_deref().cloned().filter(may);
        let from = stop.gap.as_ref().map(|gap| gap.end.as_str());
        match lack.and_then(|lack| take_one(file, lack, from)) {
            Some(one) => {
                if one.size >= given {
                    first.get_or_insert(stop);
                }
                taken.push(one);
            }
            None => return (taken, Some(told(given, most, first, stop))),
        }
    }
}

pub fn undo(file: &mut File, taken: Vec<Taken>) {
    for t in taken.into_iter().rev() {
        match t.before {
            Before::Nothing => file.dimensions.truncate(t.size),
            Before::Count(count) => file.dimensions[t.size].count = count,
            Before::Elsewhere => file.dimensions[t.size].in_the_middle = false,
        }
    }
}

/// What was taken for the part, or why there is none; then the file is as it was.
pub fn assume(file: &mut File, middle: bool) -> Result<Vec<Taken>, Stop> {
    let (taken, stop) = take_all(file, middle);
    let Some(stop) = stop else {
        return Ok(taken);
    };
    undo(file, taken);
    Err(stop)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::build::stop;

    #[test]
    fn a_question_never_names_a_size_that_nobody_finds_on_the_drawing() {
        let first = || Some(stop("first", "{1}"));
        // The file has five sizes, and the one with the number 5 was measured.
        let of_measured = told(5, MOST, first(), stop("last", "{1}, {5} differ"));
        assert_eq!(of_measured.rule, "first");
        assert!(of_measured.about.contains("does not fit together"));
        let of_given = told(5, MOST, first(), stop("last", "{1}, {4} differ"));
        assert_eq!(of_given, stop("last", "{1}, {4} differ"));
    }
}
