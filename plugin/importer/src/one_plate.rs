//! One flat plate (#201): with "Stop and tell me" the report asks whether it is one; else one is tried when the views make no part
//! (tried.rs), and the part says so.
//! Provenance: original code; which view it is about, `plugin/src/plate.rs` says, and when it is asked, `plugin/src/first.rs`.

use crate::answers::long;
use crate::ask::Question;
use crate::part::{Why, refusal};
use crate::sizes::Read;
use crate::thoughts::large;
use crate::tried::Way;
use crate::words::plain;
use pdf2sc_plugin::answers::{has_thickness, missing, thick};
use pdf2sc_plugin::assume::{take_all, undo};
use pdf2sc_plugin::build::Stop;
use pdf2sc_plugin::build::places::AGREE;
use pdf2sc_plugin::file::File;
use pdf2sc_plugin::first::{First, Open, first, hides_a_question, largest};
use pdf2sc_plugin::plate::{Plate, is_plate, plate_or_view};

/// The reasons of the importer itself (reasons.txt). What to do with the thickness is another thing in each of them.
const PLATE: &str = "views that make no part, and one of them could be a flat plate";
const AND_THICK: &str =
    "views that make no part, and one of them could be a flat plate that says how thick it is";
const AND_OTHER: &str = "views that make no part, and one of them could be a flat plate with another thickness than the typed one";
const AND_TWO: &str =
    "views that make no part, and one of them could be a flat plate with more than one thickness";

/// Never shown: the reason of the other way is (tried.rs).
const NONE: &str = "no plate is needed";

/// What the views of the plate's edge say of its thickness, in mm.
#[derive(Default)]
pub struct Edge(Vec<f64>);

/// `10 mm`, or `10 mm and 12 mm`.
fn listed(all: &[f64], file: &File) -> String {
    let all: Vec<String> = all.iter().map(|mm| long(*mm, file)).collect();
    all.join(" and ")
}

impl Edge {
    /// What to say about the thickness when nobody knows which one it is. Empty when no edge says anything.
    pub fn asks(&self, file: &File) -> String {
        match self.0.len() {
            0 => String::new(),
            _ => format!(
                "The edge of the plate says {}: type the right one.",
                listed(&self.0, file)
            ),
        }
    }

    /// The row for the thickness that the person typed, and a question when the edge says something else: the typed one counts.
    pub fn beside(&self, mm: f64, file: &File) -> ([String; 2], Option<Question>) {
        let its = long(mm, file);
        let all = "The part gets what you typed.";
        if self.0.is_empty() {
            let row = format!("Thickness {its}: you typed it, no size says it");
            let more = format!("{all} Compare it with the drawing.");
            return ([row, more], None);
        }
        let other: Vec<f64> = self
            .0
            .iter()
            .copied()
            .filter(|v| (v - mm).abs() > AGREE)
            .collect();
        if other.is_empty() {
            let row =
                format!("Thickness {its}: you typed it, and the edge of the plate says it too");
            return ([row, all.into()], None);
        }
        let says = format!("the edge of the plate says {}", listed(&other, file));
        let row = format!("Thickness {its}: you typed it, and {says}");
        let ask = Question::new(
            format!("is it so thick? {}{}", says[..1].to_uppercase(), &says[1..]),
            format!("You typed {its} for the thickness, and {says}. {all}"),
        );
        (
            [row, format!("{all} Compare both with the drawing.")],
            Some(ask),
        )
    }
}

/// Whether this reason already says what to do with the thickness that stands at the edge of the plate. Then no other row does.
pub fn says_thickness(why: &Why) -> bool {
    [AND_THICK, AND_OTHER, AND_TWO].contains(&why.rule.as_str())
}

/// The question instead of this reason, when a yes would make a part. The reason itself stands below it. Each sheet has one word
/// about the thickness, in the first lines and in the row: leave it empty, or type it. `typed`: the thickness in the form.
fn asks(read: Read, stop: &Stop, plate: &Plate, typed: Option<f64>) -> Why {
    let says = listed(&plate.beside, &read.file);
    let other =
        typed.filter(|mm| *mm > AGREE && plate.beside.iter().all(|v| (v - mm).abs() > AGREE));
    let (rule, edge) = match plate.beside.len() {
        _ if has_thickness(&read.file) => (AND_THICK, String::new()),
        0 => (PLATE, " No size says how thick it is: type it.".into()),
        1 if let Some(mm) = other => {
            let its = long(mm, &read.file);
            let edge = format!(" The edge of the plate says {says}, and you typed {its}.");
            let what = format!("Thickness: leave it empty for {says}, or type {its} again.");
            (AND_OTHER, format!("{edge} {what}"))
        }
        1 => {
            let edge = " The edge of the plate says";
            (
                AND_THICK,
                format!("{edge} {says}: leave the thickness empty."),
            )
        }
        _ => {
            let edge = " The edge of the plate says";
            (AND_TWO, format!("{edge} {says}: type the right one."))
        }
    };
    let why = refusal(read.file, stop);
    let about = [plain(&why.rule).0, why.about].map(|t| large(t.trim_end_matches('.')));
    let about: Vec<String> = about.into_iter().filter(|t| !t.is_empty()).collect();
    Why {
        about: format!("{}.{edge}", about.join(". ")),
        ..Why::new(rule)
    }
}

/// What the page would ask first. The page asks for the thickness before all else. The form takes it together
/// with the choice, so what comes behind it is said at once.
fn proposed(file: &mut File, thickness: Option<f64>) -> Option<First> {
    let open = Open {
        plate: true,
        lines: true,
        length: false,
        middle: true,
    };
    let next = |file: &mut File| {
        let (taken, stop) = take_all(file, true);
        undo(file, taken);
        stop.map(|stop| first(file, &stop, &open))
    };
    let mut its = next(file)?;
    if matches!(its, First::Thickness) {
        let any = largest(file);
        thick(file, thickness.filter(|mm| *mm > AGREE).unwrap_or(any));
        let then = next(file);
        file.dimensions.pop();
        its = then?;
    }
    Some(its)
}

/// The sizes after this answer.
pub struct Put {
    pub read: Read,
    pub edge: Edge,
    /// The lines do not show what is missing: that was tried already, and on a full sheet it takes seconds.
    pub no_lines: bool,
}

/// Makes the plate of this view, as thick as its edge says when the person typed nothing.
fn as_a_plate(read: &mut Read, plate: &Plate, thickness: Option<f64>) -> Edge {
    is_plate(&mut read.file, plate);
    read.guesses.plate = Some(String::new());
    read.guesses.steps += 1;
    read.guesses.edges_only = plate.edges_only;
    let mut edge = Edge::default();
    if !has_thickness(&read.file) {
        if let Some(mm) = plate.thick.filter(|_| thickness.is_none()) {
            thick(&mut read.file, mm);
            let ask = Question::new(
                "is it how thick the plate is?",
                "It stands at the view of its edge, and the plate was made so thick.",
            );
            let last = read.file.dimensions.len() - 1;
            read.doubts.entry(last).or_default().push(ask);
            return edge;
        }
        edge = Edge(plate.beside.clone());
    }
    edge
}

/// Why the views make no part, and which of them says that it is no flat plate either.
pub fn nor_a_plate(views: Why, plate: &Why) -> Why {
    if plate.rule != NONE || plate.more.is_empty() {
        return views;
    }
    let more = format!("{} {}", views.more, plate.more);
    Why {
        more: more.trim().into(),
        ..views
    }
}

/// Makes the plate, or asks whether it is one.
pub fn one_plate(mut read: Read, thickness: Option<f64>, way: Way) -> Result<Put, Why> {
    let (mut edge, mut no_lines) = (Edge::default(), false);
    match way {
        Way::Views => {}
        Way::Ask => {
            if let Err(stop) = missing(&mut read.file) {
                match proposed(&mut read.file, thickness) {
                    Some(First::Plate(plate)) => return Err(asks(read, &stop, &plate, thickness)),
                    its => no_lines = matches!(its, Some(First::Nothing)),
                }
            }
        }
        Way::Plate => {
            let stop = missing(&mut read.file);
            // Its views make a part.
            if stop.as_ref().is_ok_and(|lacks| !lacks.thickness) {
                return Err(Why::new(NONE));
            }
            let hides = |file: &File, p: &Plate| {
                let why = stop.as_ref().err();
                why.is_some_and(|why| hides_a_question(file, why, p.edges_only))
            };
            let mut against = None;
            let plate = plate_or_view(&mut read.file, true, &mut against);
            let Some(plate) = plate.filter(|p| !hides(&read.file, p)) else {
                return Err(Why {
                    more: against.unwrap_or_default(),
                    ..Why::new(NONE)
                });
            };
            edge = as_a_plate(&mut read, &plate, thickness);
        }
    }
    Ok(Put {
        read,
        edge,
        no_lines,
    })
}
