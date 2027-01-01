//! A sheet on which not each shape is a view of the part (#301): a detail, a picture, a table. When all shapes together make no part, the
//! ways to read some of them as its views are tried side by side. One part that comes out of them is built, and says "CHECK". Two
//! parts that differ are a question. When there is none, the report names the view that fits in no way.
//! Provenance: original code; which ways there are, `plugin/src/build/readings.rs` says.

use crate::ask::Question;
use crate::compare::are_alike;
use crate::part::Why;
use crate::sheet::About;
use crate::sizes::Read;
use crate::tried::{NO_THICKNESS, TWO, Tried, two as or_plate};
use pdf2sc_plugin::build::readings::{Misfit, Reading, readings};
use pdf2sc_plugin::build::views::{NO_LINE_UP, NOT_CHOSEN};

/// The rows of the report about a part that was read so. Each begins as those about what was assumed.
pub const SOME: &str = "Assumed: not every shape on the sheet is a view of the part";
pub const ENLARGED: &str = "Assumed: the sizes at an enlarged view are for the view beside it";
pub const BROKEN: &str = "Assumed: the part is drawn broken, and is as long as its size says";
/// How the text about what was left out begins. The person has chosen nothing.
pub const LEFT_OUT: &str = "what was taken for no view of this part: ";

const ONLY_SOME: &str = "Not every shape on the sheet lines up, so only those that do were taken as its views. If these are the wrong ones, open the file again and type the right numbers into \"Which views\".";

const JOINED: &str =
    "The part is drawn broken, and its two pieces were put together as long as its size says.";

type Made = (Vec<[String; 2]>, Tried);

/// What the ways say when none makes a part.
pub enum Against {
    /// Two parts that fit equally well.
    Two(Why),
    /// The only way there is, and what it lacks.
    Lacks(Why),
    /// What a part lacks whose pieces were put together: no other way can be right.
    Broken(Why),
    /// The views that fit in no way.
    Misfits(Vec<Misfit>),
}

impl Against {
    /// The reason that the person reads. `first`: why all shapes together make no part.
    pub fn or(self, first: Why) -> Why {
        match self {
            Against::Two(why) => why,
            Against::Broken(why) => Why {
                more: format!("{} {JOINED}", why.more).trim().into(),
                ..why
            },
            // Any other reason says more than where a view stands.
            Against::Lacks(why) if first.rule == NO_LINE_UP => Why {
                more: format!("{} {ONLY_SOME}", why.more).trim().into(),
                ..why
            },
            Against::Misfits(all) if first.rule == NO_LINE_UP && !all.is_empty() => Why {
                about: format!("{}; {}", in_a_row(&all), first.about),
                ..first
            },
            Against::Misfits(all) if first.rule == NO_THICKNESS && !all.is_empty() => Why {
                more: format!("{}; {}", in_a_row(&all), first.more),
                ..first
            },
            Against::Lacks(_) | Against::Misfits(_) => first,
        }
    }
}

fn in_a_row(all: &[Misfit]) -> String {
    let texts: Vec<&str> = all.iter().map(|m| m.text.as_str()).collect();
    texts.join("; ")
}

/// What comes of a sheet that made one flat plate, though its views do not line up. `why`: what they lack. When some of the views make the
/// same part, it is theirs: they show more than one outline does. When they make another one, or when a view has sizes that are not
/// those of the plate, two parts are on the sheet. None: the plate stands.
pub fn or_the_plate(
    plate: &Tried,
    why: Why,
    by_views: Option<Result<Made, Against>>,
) -> Option<Result<Made, Why>> {
    match by_views? {
        Ok(made) if are_alike(&made.1.built.solid, &plate.built.solid) => Some(Ok(made)),
        Ok((_, made)) => Some(Err(or_plate(&made, plate))),
        Err(Against::Two(two)) => Some(Err(two)),
        Err(Against::Misfits(all)) if all.iter().any(|m| m.of_another) => {
            Some(Err(Against::Misfits(all).or(why)))
        }
        Err(_) => None,
    }
}

/// The sizes and the sheet as this way has them, with what it took by itself.
fn read_so(read: &Read, way: Reading) -> Read {
    let mut out = read.clone();
    out.file = way.file;
    let more = format!(
        "{}. If this is not so, the part is wrong.",
        way.told.join(". ")
    );
    let row = match way.moved.as_slice() {
        _ if way.is_broken => BROKEN,
        [] => SOME,
        _ => ENLARGED,
    };
    out.about.push(About::assumed([row.into(), more]));
    out.guesses.of_the_sheet = true;
    out.guesses.steps += 1;
    for i in way.moved {
        let ask = Question::new(
            "is it for this place?",
            "It stands at an enlarged view, and was put to the same place of the view that this shows.",
        );
        out.doubts.entry(i).or_default().push(ask);
    }
    out
}

fn in_words(mut made: Tried) -> Tried {
    for text in &mut made.built.not {
        if let Some(rest) = text.strip_prefix(NOT_CHOSEN) {
            *text = format!("{LEFT_OUT}{rest}");
        }
    }
    made
}

/// The part that some of the shapes make. None when there is no other way to read the sheet. `go`: from the sizes to a part.
pub fn some_views(
    read: &Read,
    go: &dyn Fn(Read) -> (Vec<[String; 2]>, Result<Tried, Why>),
) -> Option<Result<Made, Against>> {
    let (ways, against) = readings(&read.file);
    if ways.is_empty() && against.is_empty() {
        return None;
    }
    let mut found: Option<Made> = None;
    let mut lacks = Vec::new();
    for way in ways {
        let (is_one_view, is_broken) = (way.file.picked.len() == 1, way.is_broken);
        let (rows, made) = go(read_so(read, way));
        let made = match made {
            Ok(made) => made,
            Err(why) if is_broken => return Some(Err(Against::Broken(why))),
            Err(why) => {
                lacks.push((why, is_one_view));
                continue;
            }
        };
        match &found {
            Some((_, first)) if !are_alike(&first.built.solid, &made.built.solid) => {
                return Some(Err(Against::Two(two(first, &made))));
            }
            Some(_) => {}
            None => found = Some((rows, in_words(made))),
        }
    }
    let is_only = against.is_empty() && lacks.len() == 1;
    // What a single view lacks says less than that the others do not line up with it.
    let only = lacks.pop().filter(|(_, one)| is_only && !one).map(|l| l.0);
    Some(found.ok_or_else(|| only.map_or(Against::Misfits(against), Against::Lacks)))
}

fn two(one: &Tried, other: &Tried) -> Why {
    Why {
        about: format!(
            "By some of the views it is {}. By others it is {}.",
            one.measures, other.measures
        ),
        ..Why::new(TWO)
    }
}
