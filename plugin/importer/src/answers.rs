//! The thickness that the person typed into the form that SolidCraft shows before it opens the drawing (#188), put to the sizes that
//! were read, and one way to go on with what is missing (tried.rs). What nobody says and nobody may guess is why there is no part.
//! Provenance: original code; what is missing, `plugin/src/answers.rs` says.

use crate::also_said::also_said;
use crate::ask::Question;
use crate::brief::brief;
use crate::measured::measured;
use crate::no_sign;
use crate::one_plate::{one_plate, says_thickness};
use crate::part::{Why, refusal};
use crate::sizes::Read;
use crate::small_hole::{self, edge_or_middle};
use crate::thick::in_order;
use crate::thick_note::{noted, speaks};
use crate::tried::Way;
use pdf2sc_plugin::answers::{ONE_VIEW, centered, has_thickness, missing, thick};
use pdf2sc_plugin::assume::assume;
use pdf2sc_plugin::build::alike::ONE_MIDDLE;
use pdf2sc_plugin::build::all_through::HAS_FLOOR;
use pdf2sc_plugin::build::bites::AS_THE_EDGE;
use pdf2sc_plugin::build::bolt_circle::AS_IT_IS_DRAWN;
use pdf2sc_plugin::build::chamfer_note::note;
use pdf2sc_plugin::build::far_wall::{ONE_OR_BOTH, ONE_WALL};
use pdf2sc_plugin::build::flat::says_thickness as is_thickness;
use pdf2sc_plugin::build::floors::{AS_DEEP, DEEPER, NOT_SHOWN, TOO_DEEP};
use pdf2sc_plugin::build::look_odd::Yes;
use pdf2sc_plugin::build::num::sizes_in;
use pdf2sc_plugin::build::over_round::OVER_ROUND;
use pdf2sc_plugin::build::places::AGREE;
use pdf2sc_plugin::build::plan::{Which, plan_with};
use pdf2sc_plugin::build::round_sizes::BARE;
use pdf2sc_plugin::build::stop;
use pdf2sc_plugin::build::tap_words::FLOOR_DRAWN;
use pdf2sc_plugin::build::thread_depth::CAN_BE_DEEPER;
use pdf2sc_plugin::build::turned_reading::{NO_SIGN, Round};
use pdf2sc_plugin::build::unseen::ONLY_END;
use pdf2sc_plugin::file::{File, Kind, Unit};
use pdf2sc_plugin::measure::tidy;
use pdf2sc_plugin::short;
use pdf2sc_reader::sizes::{Aside, Topic};

/// The reasons of the importer itself (reasons.txt).
const SIGNS: &str = "lengths across a round part, and no sign for a diameter";
const END: &str = "circles out of line with the side of a round part";
const MIDDLE: &str = "places that are only drawn in the middle";
pub const BELOW: &str = "a thickness below zero";
pub const NOTHING: &str = "a thickness of next to nothing";
pub const BEYOND: &str = "a thickness beyond any size";
/// No size of a file is larger, in the unit of the drawing (plugin/src/rules.rs).
const LARGEST: f64 = 1e6;
const BOTH: &str = "only one view, and places that are only drawn in the middle";
/// Letters of a text of the sheet in a row.
const TEXT: usize = 24;
/// Texts about the thickness that have a row of their own. The notes stand among the others in the report too.
const NOTES: usize = 5;

/// `10 mm`, or `0.375 in` on a sheet in inches. One that no part has is written short: `1.000e300 mm`.
pub fn long(mm: f64, file: &File) -> String {
    let unit = file.drawing.unit.unwrap_or(Unit::Mm);
    let long = mm / unit.factor();
    let number = if (1e-3..1e6).contains(&long.abs()) {
        tidy(long, 4)
    } else {
        format!("{long:.3e}")
    };
    format!("{number} {}", unit.sign())
}

/// The row for a typed thickness that changes nothing. `enough`: the sizes give a part without it.
fn not_used(mm: f64, file: &File, enough: bool) -> [String; 2] {
    let why = if has_thickness(file) {
        "The sizes have a thickness already, and that one counts. When it is wrong, correct it on the web page."
    } else if enough {
        "The part does not need it: the drawing shows its shape without it. Compare the two."
    } else {
        "There is another reason why there is no part."
    };
    let its = long(mm, file);
    [
        format!("The thickness that you typed, {its}, was not used"),
        why.into(),
    ]
}

/// The row for a typed thickness when the report asks for something else first: the form is empty the next time.
fn again(mm: f64, file: &File) -> [String; 2] {
    if has_thickness(file) {
        return not_used(mm, file, false);
    }
    let its = long(mm, file);
    [
        format!("The thickness that you typed, {its}: type it again then"),
        "No part was built, so it was not used yet.".into(),
    ]
}

/// The question about each of these sizes.
fn called(file: &File, sizes: &[usize]) -> String {
    let one = |i: &usize| {
        let d = file.dimensions.get(*i)?;
        let what = match d.kind {
            Kind::Diameter => "The hole",
            Kind::Radius => "The round",
            _ => "The distance",
        };
        let size = short(d.text.as_deref()?, TEXT);
        Some(format!("{what} {size}: is it meant to be in the middle?"))
    };
    let all: Vec<String> = sizes.iter().filter_map(one).collect();
    all.join(" ")
}

/// The question about a round that has only a length across it (over_round.rs): with "Stop and tell me" that length is not its size
/// before the person has said so.
fn round_by_length(file: &File) -> Option<Why> {
    let plan = plan_with(file, Which::None).ok()?;
    let text = plan.assumed.iter().find(|t| t.ends_with(OVER_ROUND))?;
    let length = sizes_in(text).next()?;
    let about = format!(
        "{{{length}}} ends at the outermost points of a round that has no size. Is it the size of this round?"
    );
    Some(refusal(file.clone(), &stop(BARE, &about)))
}

/// Why there is no part when only a guess makes it a round one, and nobody may guess.
fn is_it_round(file: &File, its: &Round) -> Why {
    // The reader puts the sign before what it reads as a diameter, and the sheet has none there.
    let text = |i: &usize| {
        let text = file.dimensions.get(*i)?.text.as_deref()?;
        Some(short(text.trim_start_matches('\u{d8}'), TEXT))
    };
    let signs: Vec<String> = its.signs.iter().filter_map(text).collect();
    let mut about = Vec::new();
    if !signs.is_empty() {
        about.push(format!("No sign for a diameter at {}.", signs.join(", ")));
    }
    if its.end {
        about.push("The circles do not stand in line with the side of the part.".into());
    }
    Why {
        about: about.join(" "),
        ..Why::new(if its.signs.is_empty() { END } else { SIGNS })
    }
}

/// How thick the plate is, in words. That it is one was taken by the importer, and its thickness is the one size that says so.
fn as_thick(read: &mut Read) -> Option<String> {
    let i = read.file.dimensions.iter().position(is_thickness)?;
    let factor = read.file.drawing.unit.unwrap_or(Unit::Mm).factor();
    let mm = read.file.dimensions[i].value? * factor;
    let why = "The part was made as one flat plate, cut right through, because that takes the fewest guesses.";
    let asked = read.doubts.entry(i).or_default();
    match asked.last_mut() {
        Some(ask) => ask.whole = format!("{} {why}", ask.whole),
        None => asked.push(Question::new("is it one flat plate?", why)),
    }
    Some(long(mm, &read.file))
}

/// One view cannot show how deep a hole is. The part has it through, and the person is asked. So also when its depth is just
/// the thickness: a drawing hardly says a depth then. And when only the view of its end shows it (#201).
/// Comes back with what was taken for a round part.
fn through(read: &mut Read) -> Option<Round> {
    let plan = plan_with(&read.file, Which::None).ok()?;
    let round = no_sign::taken(read, &plan.assumed);
    if let Some(its) = &round {
        read.guesses.steps += 1;
        (read.guesses.signs, read.guesses.end) = (its.signs.len(), its.end);
    }
    for text in &plan.assumed {
        if text.ends_with(CAN_BE_DEEPER) {
            // The hole and its depth, which is a size of its own.
            for i in sizes_in(text) {
                let whole = "The note of the thread gives one depth. The drill often goes deeper than the thread.";
                let ask = Question::new("is the hole deeper?", whole);
                read.doubts.entry(i).or_default().push(ask);
            }
            continue;
        }
        if let Some(whole) = small_hole::whole(text) {
            let ask = Question::new(small_hole::WHICH, whole);
            for i in sizes_in(text).take(1) {
                read.doubts.entry(i).or_default().push(ask.clone());
            }
            continue;
        }
        let mut ask = "does it go through?";
        let whole = if text.ends_with(NOT_SHOWN) {
            "Nothing beside its size says how deep it is, and one view cannot show it."
        } else if text.ends_with(ONLY_END) {
            "Nothing beside its size says how deep it is, and only the view of its end shows it for sure."
        } else if text.ends_with(AS_DEEP) {
            "Its depth is the thickness of the part. Compare both with the drawing."
        } else if text.contains(HAS_FLOOR) {
            "The drawing shows its floor, and the note ALL HOLES THROUGH says that it goes through."
        } else if text.ends_with(FLOOR_DRAWN) {
            "The note says that it goes through, and the lines of the drawing show a floor in it. The note counts."
        } else if text.ends_with(NO_SIGN) {
            ask = no_sign::DIAMETER;
            "No sign for a diameter was read beside it. It goes across the middle of the part from edge to edge."
        } else if text.ends_with(ONE_OR_BOTH) {
            ask = "one wall or both?";
            "One wall or both? The part is hollow there, and the hole was cut through both walls. No view shows for sure that it goes so far."
        } else if text.contains(ONE_WALL) {
            ask = "one wall or both?";
            "One wall or both? The part is hollow there. Another view shows the hole in one wall only, and it was cut so."
        } else if text.ends_with(AS_THE_EDGE) {
            ask = "is it as deep as its edge?";
            "No text says how deep this round is. It was cut as deep as the edge that it lies in."
        } else if text.contains(ONE_MIDDLE) {
            ask = "is it for both arcs?";
            "The file draws two arcs of one circle with two radii or two middles, and only one has a size. It was taken for both."
        } else if text.ends_with(OVER_ROUND) {
            ask = "is it the size of this round?";
            "No diameter or radius stands at this round. This length ends at its outermost points, and was taken as its size."
        } else if text.ends_with(AS_IT_IS_DRAWN) {
            ask = "do they stand evenly?";
            "No text says at which angles these holes stand. They are drawn evenly around the axis, and were put so."
        } else {
            continue;
        };
        if let Some(i) = sizes_in(text).next() {
            if text.ends_with(NO_SIGN) || text.ends_with(OVER_ROUND) {
                no_sign::answered(read, i);
            }
            let ask = Question::new(ask, whole);
            read.doubts.entry(i).or_default().push(ask);
        }
    }
    round
}

/// What is only drawn in the middle was put there without a word of the drawing or the person.
fn in_the_middle(read: &mut Read, sizes: &[usize]) {
    centered(&mut read.file, sizes);
    for i in sizes {
        let ask = Question::new(
            "is it in the middle?",
            "No text says where this is. It is drawn in the middle, and was put there.",
        );
        read.doubts.entry(*i).or_default().push(ask);
    }
    read.guesses.middle += sizes.len();
    read.guesses.steps += usize::from(!sizes.is_empty());
}

/// Puts the thickness to the sizes, and goes this way with what is missing, or says what a person has to say. `asides`: what stands
/// on the sheet and is in no size. First the rows of the report about the thickness that was typed: it has them with a part and
/// without.
pub fn answered(
    read: Read,
    thickness: Option<f64>,
    way: Way,
    asides: &[Aside],
) -> (Vec<[String; 2]>, Result<Read, Why>) {
    let mut read = read;
    read.file.despite = (way != Way::Ask).then_some(Yes::Any);
    // What the person typed or any words of the sheet say wins over a thickness that only another view gives the scale for (#469).
    let is_said = thickness.is_some() || speaks(&read.file, asides);
    // The numbers of a table are for several parts, and the lines are true for one of them at most.
    let lettered = asides.iter().any(|a| a.topic == Topic::Tables);
    read.file.past_unread = way != Way::Ask && !lettered;
    read.file.other_scale = way == Way::Views && !is_said && !lettered;
    let mut rows = Vec::new();
    let again = thickness.map(|mm| again(mm, &read.file));
    let has = has_thickness(&read.file);
    let both = one_plate(read, thickness, way).and_then(|put| {
        let read = measured(put.read, thickness, way, put.no_lines)?;
        Ok((read, put.edge))
    });
    let (mut read, edge) = match both {
        Ok(both) => both,
        Err(why) => {
            rows.extend(again.filter(|_| has || !says_thickness(&why)));
            return (rows, Err(why));
        }
    };
    let mut lacks = match missing(&mut read.file) {
        Ok(lacks) => lacks,
        Err(mut stop) => {
            rows.extend(thickness.map(|mm| not_used(mm, &read.file, false)));
            // Nothing that was typed is in the sizes yet: the thickness is one of them, and the form cannot change it.
            if stop.rule == TOO_DEEP {
                stop.rule = DEEPER.into();
            }
            return (rows, Err(refusal(read.file, &stop)));
        }
    };
    let mut used = None;
    if let Some(mm) = thickness {
        if lacks.thickness && mm < 0.0 {
            return (rows, Err(Why::new(BELOW)));
        }
        // To the builder two places that are so close are one, so nothing could be compared with the drawing.
        if lacks.thickness && mm <= AGREE {
            return (rows, Err(Why::new(NOTHING)));
        }
        if lacks.thickness && mm / read.file.drawing.unit.unwrap_or(Unit::Mm).factor() > LARGEST {
            return (rows, Err(Why::new(BEYOND)));
        }
        if lacks.thickness {
            thick(&mut read.file, mm);
            lacks.thickness = false;
            let its = long(mm, &read.file);
            // It can be left over from another drawing, and the sheet is hidden: so the report always has it.
            let (row, ask) = edge.beside(mm, &read.file);
            rows.push(row);
            let last = read.file.dimensions.len() - 1;
            read.doubts.entry(last).or_default().extend(ask);
            let material = read.file.drawing.title_block.material.as_ref();
            for text in in_order(material, asides).into_iter().take(NOTES) {
                let text = brief(&text, TEXT);
                rows.push([
                    format!("Check the thickness: you typed {its}, the sheet says \"{text}\""),
                    "The part gets what you typed.".into(),
                ]);
            }
        } else {
            rows.push(not_used(mm, &read.file, true));
        }
    } else if let Some(note) =
        noted(&read.file, asides).filter(|_| lacks.thickness && way != Way::Ask)
    {
        // One note says it in words, and no view shows it (#301).
        thick(&mut read.file, note.mm);
        lacks.thickness = false;
        let (its, text) = (long(note.mm, &read.file), brief(&note.text, TEXT));
        let in_inch = match note.as_inch {
            true => " The drawing is in mm, and a fraction is inch stock: it was taken in inch.",
            false => "",
        };
        let whole = format!(
            "The note \"{text}\" says it, and no view shows it.{in_inch} Compare it with the drawing."
        );
        rows.push([
            format!("Check the thickness: {its}, by the note \"{text}\""),
            whole.clone(),
        ]);
        let last = read.file.dimensions.len() - 1;
        let ask = Question::new("is it so thick?", whole);
        read.doubts.entry(last).or_default().push(ask);
        used = Some(note.text);
    }
    if way != Way::Ask {
        in_the_middle(&mut read, &std::mem::take(&mut lacks.middle));
    }
    let rule = match (lacks.thickness, lacks.middle.is_empty()) {
        (false, true) => {
            match assume(&mut read.file, true) {
                Err(stop) => return (rows, Err(refusal(read.file, &stop))),
                Ok(all) => {
                    for t in all {
                        let count = if t.is_new() {
                            &mut read.guesses.measured
                        } else if read.file.dimensions[t.size].in_the_middle {
                            &mut read.guesses.middle
                        } else if note(&read.file.dimensions[t.size]).is_some() {
                            &mut read.guesses.chamfers
                        } else {
                            &mut read.guesses.equal
                        };
                        *count += 1;
                        let ask = Question::new(t.ask, t.whole);
                        read.doubts.entry(t.size).or_default().push(ask);
                    }
                }
            }
            if way == Way::Ask
                && let Some(why) =
                    round_by_length(&read.file).or_else(|| edge_or_middle(&read.file))
            {
                return (rows, Err(why));
            }
            let round = through(&mut read).map(|its| is_it_round(&read.file, &its));
            if way == Way::Ask
                && let Some(why) = round.or_else(|| no_sign::undecided(&read))
            {
                return (rows, Err(why));
            }
            if read.guesses.plate.is_some() {
                read.guesses.plate = as_thick(&mut read);
            }
            rows.extend(also_said(&mut read, asides, used.as_deref()));
            return (rows, Ok(read));
        }
        (true, true) => ONE_VIEW,
        (true, false) => BOTH,
        (false, false) => MIDDLE,
    };
    let about = match lacks.middle.as_slice() {
        [] => edge.asks(&read.file),
        all => called(&read.file, all),
    };
    let why = Why {
        about,
        ..Why::new(rule)
    };
    (rows, Err(why))
}
