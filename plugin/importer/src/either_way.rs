//! A sheet that does not name its projection (#375). Where the views alone do not tell it (`plugin/src/build/which_end.rs`), both parts are
//! made and each is compared with all lines of the sheet. When only one has them, seen and hidden, it is the one, and the report says
//! so. The same part either way is no question, two parts are one. When neither can be, the reason is what does not fit. A part whose
//! hidden lines the sheet leaves out is not told by its lines: then it stays the question that it was. So does a sheet with a section,
//! which cuts away what would hide an edge, and often does not show what lies behind it (docs/decisions/201-always-a-file.md). That holds
//! also when the section is none of the views: in another scale, or elsewhere on the sheet.
//! Provenance: original code; the meaning of full and dashed lines, as every book of drawing has it.

use crate::compare::are_one;
use crate::part::{UNLIKE, Why};
use crate::sizes::Read;
use crate::tried::{Tried, Way, Went};
use pdf2sc_plugin::build::explain::UNEXPLAINED;
use pdf2sc_plugin::build::hatched::has_hatching;
use pdf2sc_plugin::build::views::NO_PROJECTION;
use pdf2sc_plugin::file::Projection;

/// Whether this says that the lines of the part and those of the sheet differ. Any other reason says nothing about the projection.
fn is_of_lines(why: &Why) -> bool {
    why.rule == UNEXPLAINED || why.rule == UNLIKE && why.about.contains(" line")
}

/// A part with one line that does not fit does not have all lines of the sheet.
fn fits((rows, made): Went) -> Went {
    let made = made.and_then(|made| match &made.built.odd {
        Some(odd) => Err(Why {
            about: format!("One line does not fit the others: {odd}."),
            cut: made.built.cut,
            ..Why::new(UNLIKE)
        }),
        None => Ok(made),
    });
    (rows, made)
}

/// The part in the only projection that fits, with the row that says so. `against`: what does not fit in the other one.
fn only(mut made: Tried, name: &str, against: &Why) -> Tried {
    let why = if against.rule == UNEXPLAINED {
        "dashed lines would show nothing"
    } else {
        "its full and dashed lines would be others"
    };
    made.built.assumed.push(format!(
        "the views are in {name}-angle projection, which the sheet does not say: in the other one {why}"
    ));
    made
}

/// Why neither makes a part: what stops it anyway goes before what the lines say.
fn neither(third: Why, first: Why) -> Why {
    let other = is_of_lines(&third) && !is_of_lines(&first);
    if other { first } else { third }
}

/// A view of it is a section, also when no part came of it.
fn is_cut(made: &Result<Tried, Why>) -> bool {
    match made {
        Ok(made) => made.built.cut,
        Err(why) => why.cut,
    }
}

/// `go`: from the sizes to a part. The flat plate has no projection.
pub fn either_way(read: Read, way: Way, go: &dyn Fn(Read) -> Went) -> Went {
    if way == Way::Plate || read.file.drawing.projection.is_some() {
        return go(read);
    }
    let as_it_is = go(read.clone());
    let is_open = |why: &Why| why.rule == NO_PROJECTION || is_of_lines(why);
    if !as_it_is.1.as_ref().is_err_and(is_open) {
        return as_it_is;
    }
    if has_hatching(&read.file) {
        return as_it_is;
    }
    let is_asked = as_it_is
        .1
        .as_ref()
        .is_err_and(|why| why.rule == NO_PROJECTION);
    let with = |projection: Projection| {
        let mut read = read.clone();
        *read.file.drawing.projection = Some(projection);
        fits(go(read))
    };
    // It fits all lines, and none that it needs is missing.
    let is_shown = |made: &Tried| !made.built.left_out;
    let ((rows, third), (other_rows, first)) = (with(Projection::Third), with(Projection::First));
    if is_cut(&third) || is_cut(&first) {
        return as_it_is;
    }
    match (third, first) {
        (Ok(third), Ok(first)) if are_one(&third.built.solid, &first.built.solid) => {
            if first.guesses.steps < third.guesses.steps {
                (other_rows, Ok(first))
            } else {
                (rows, Ok(third))
            }
        }
        (Ok(made), Err(why)) if is_of_lines(&why) && is_shown(&made) => {
            (rows, Ok(only(made, "third", &why)))
        }
        (Err(why), Ok(made)) if is_of_lines(&why) && is_shown(&made) => {
            (other_rows, Ok(only(made, "first", &why)))
        }
        // Which lines differ is said for the projection that the views show, when they show one.
        (Err(third), Err(first)) if is_asked || !(is_of_lines(&third) && is_of_lines(&first)) => {
            (rows, Err(neither(third, first)))
        }
        _ => as_it_is,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::answers_tests::common::sheet::pin;

    fn why(rule: &str, about: &str) -> Why {
        Why {
            about: about.into(),
            ..Why::new(rule)
        }
    }

    #[test]
    fn only_a_line_speaks_against_a_projection() {
        assert!(is_of_lines(&why(
            UNLIKE,
            "the view from the right lacks a hidden line of the part."
        )));
        assert!(is_of_lines(&why(UNEXPLAINED, "the front view.")));
        assert!(!is_of_lines(&why(
            UNLIKE,
            "the size 12 mm does not fit the place where it is marked."
        )));
        assert!(!is_of_lines(&why(
            "a circle without a size",
            "the front view."
        )));
    }

    /// What comes of a sheet that does not name its projection, when each projection gives such a reason. `cut`: the builder found a section.
    fn asked(thin: &[[f64; 4]], cut: bool) -> String {
        let mut sheet = pin(None);
        sheet.thin.extend(thin);
        let bytes = sheet.file().to_string().into_bytes();
        let mut file = pdf2sc_plugin::file::read(&bytes).expect("a file");
        *file.drawing.projection = None;
        let read = Read {
            file,
            doubts: Default::default(),
            unused: Vec::new(),
            unit: None,
            about: Vec::new(),
            guesses: Default::default(),
        };
        let go = |read: Read| {
            let rule = match *read.file.drawing.projection {
                None => NO_PROJECTION,
                Some(_) => "a circle without a size",
            };
            let is_cut = cut && *read.file.drawing.projection == Some(Projection::First);
            (
                Vec::new(),
                Err(Why {
                    cut: is_cut,
                    ..why(rule, "")
                }),
            )
        };
        let made = either_way(read, Way::Views, &go).1;
        made.err().expect("no part").rule
    }

    #[test]
    fn a_section_keeps_the_question_as_a_view_and_as_a_shape_that_is_none() {
        assert_eq!(asked(&[], false), "a circle without a size");
        assert_eq!(asked(&[], true), NO_PROJECTION);
        let hatch: Vec<[f64; 4]> = [0.0, 8.0, 16.0, 24.0]
            .map(|x| [600.0 + x, 90.0, 620.0 + x, 70.0])
            .to_vec();
        assert_eq!(asked(&hatch, false), NO_PROJECTION);
        assert_eq!(asked(&hatch[..3], false), "a circle without a size");
    }

    #[test]
    fn what_stops_the_part_anyway_comes_first() {
        let line = || why(UNLIKE, "the view from the left lacks a line of the part.");
        let size = || why("a circle without a size", "the front view.");
        assert_eq!(neither(line(), size()).rule, "a circle without a size");
        assert_eq!(neither(size(), line()).rule, "a circle without a size");
        assert_eq!(neither(line(), line()).rule, UNLIKE);
    }
}
