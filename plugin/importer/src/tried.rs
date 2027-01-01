//! "When something is missing or does not fit" (#188): the one choice of the form, and what the importer tries by itself for "Build it".
//! The fewest guesses that give a part win: none, what is drawn in the middle, sizes from the lines when the scale is proven, one flat
//! plate, one line that does not fit. But a plate never wins over a part of the views when it would lose what they show: that is the
//! order of `plugin/src/first.rs`. Two different parts with equally many guesses are none.
//! Decision: docs/decisions/188-asked-in-solidcraft.md. Provenance: original code; what can be taken, only `plugin/src` says.

use crate::again_marks::{differs, unproved};
use crate::answers::{BELOW, BEYOND, NOTHING, answered};
use crate::as_drawn::or_a_gap;
use crate::circles::asked;
use crate::compare::are_alike;
use crate::either_way::either_way;
use crate::guesses::{Guesses, misfit};
use crate::hollow::lacks_its_bore;
use crate::levels::levels;
use crate::model::Extent;
use crate::not_to_scale::part;
use crate::one_plate::nor_a_plate;
use crate::part::{Built, Why};
use crate::report::Said;
use crate::sizes::Read;
use crate::some_views::{or_the_plate, some_views};
use crate::texts::asks_for_more;
use crate::thoughts::large;
use crate::words::plain;
use pdf2sc_plugin::answers::ONE_VIEW;
use pdf2sc_plugin::build::fine_sides::{LOOSE, STRAIGHT};
use pdf2sc_plugin::build::lost::TOO_SMALL;
use pdf2sc_plugin::build::small_sides::small as small_of;
use pdf2sc_plugin::build::views::NO_LINE_UP;
use pdf2sc_plugin::file::{File, Unit};
use pdf2sc_plugin::measure::tidy;
use pdf2sc_plugin::unit_named::Named;
use pdf2sc_reader::sizes::Aside;
use serde_json::Value;

/// What to do when something is missing on the drawing or does not fit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Doubt {
    Build,
    Stop,
}

/// **The one place** that says which of the two is chosen at first. plugin.json shows it, and a test compares the two.
pub const AT_FIRST: Doubt = Doubt::Build;
/// The words of plugin.json for them.
pub const BUILD: &str = "Build it, and mark each guess";
pub const STOP: &str = "Stop and tell me";

impl Default for Doubt {
    fn default() -> Self {
        AT_FIRST
    }
}

/// The answers, as the form has them. SolidCraft gives a length in mm, whatever unit the person typed.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Answers {
    /// None also for 0, which an empty field may give. One below zero is refused when the part needs it.
    pub thickness: Option<f64>,
    pub doubt: Doubt,
}

impl Answers {
    /// SolidCraft 0.76.0 sorts the fields by these names as soon as a file is chosen, whatever order plugin.json declares: so the
    /// names are such that the order is right.
    pub fn new(options: &Value) -> Self {
        let thickness = options.get("how_thick").and_then(Value::as_f64);
        Answers {
            thickness: thickness.filter(|mm| mm.is_finite() && *mm != 0.0),
            doubt: match options.get("if_missing").and_then(Value::as_str) {
                Some(BUILD) => Doubt::Build,
                Some(STOP) => Doubt::Stop,
                _ => AT_FIRST,
            },
        }
    }
}

/// One way from the sizes to a part.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// What goes beyond docs/decisions/201-assumed.md is a question, and there is no part.
    Ask,
    /// All views count, and what they lack is taken.
    Views,
    /// One view is the outline of a flat plate, and what that lacks is taken.
    Plate,
}

/// The reasons of the importer itself (reasons.txt). The first one is a question: a yes builds the part all the same.
pub const DIFFERS: &str = "a place where the part and the drawing differ";
pub const TWO: &str = "two different parts that fit equally well";
pub const NO_THICKNESS: &str = "views that make no part, and a flat plate without a thickness";

/// A part that looks like its drawing, before SolidCraft has built it.
pub struct Tried {
    pub said: Said,
    pub unit: Named,
    pub built: Built,
    pub guesses: Guesses,
    /// The numbers of the views that it is made of; none: all.
    pub picked: Vec<usize>,
    /// Its box: `100 x 10 x 60 mm`.
    pub measures: String,
}

/// What the builder says about small sides is a guess, whichever way the part was built. `begins`: how its text does.
fn taken_out(built: &mut Built, begins: &str) -> Option<String> {
    let at = built.assumed.iter().position(|t| t.starts_with(begins))?;
    let text = built.assumed.remove(at);
    text.strip_prefix(begins).map(Into::into)
}

fn made(read: Read, asides: &[Aside]) -> Result<Tried, Why> {
    let (said, unit) = (Said::new(&read), read.unit_named());
    let mut guesses = read.guesses.clone();
    let its = read.file.drawing.unit.unwrap_or(Unit::Mm);
    let material = read.file.drawing.title_block.material.clone();
    let texts = read.file.texts.clone();
    let picked = read.file.picked.clone();
    let mut built = part(read)?;
    guesses.steps += usize::from(built.odd.is_some());
    if let Some(again) = &built.again {
        (guesses.differs, guesses.unproved) = (differs(again), unproved(again));
    }
    guesses.lacks = asks_for_more(asides, &built.texts, built.noted.as_deref());
    let texts = [texts, built.texts.clone()].concat();
    guesses.straight = taken_out(&mut built, STRAIGHT);
    guesses.loose = taken_out(&mut built, LOOSE);
    let first = built.features.first();
    let is_turned = first.is_some_and(|f| matches!(f.extent, Extent::Around { .. }));
    guesses.tube = lacks_its_bore(material.as_ref(), &texts, &built.solid, is_turned);
    let [low, high] = built.solid.ends;
    let long = [0, 1, 2].map(|k| tidy((high[k] - low[k]) / its.factor(), 3).to_string());
    Ok(Tried {
        said,
        unit,
        built,
        guesses,
        picked,
        measures: format!("{} {}", long.join(" x "), its.sign()),
    })
}

/// No part: the person would get one of two by chance. Both can be equally large, so what sets them apart is said too.
pub fn two(views: &Tried, plate: &Tried) -> Why {
    let its = &views.guesses;
    let with = if views.built.odd.is_some() {
        ", but one line does not fit".into()
    } else {
        match (its.measured, its.middle) {
            (0, _) => ", with what is drawn in the middle".into(),
            (1, _) => ", with 1 size measured".into(),
            (n, _) => format!(", with {n} sizes measured"),
        }
    };
    Why {
        about: format!(
            "By its views it is {}{with}. As a flat plate it is {}, cut right through.",
            views.measures, plate.measures
        ),
        ..Why::new(TWO)
    }
}

/// Whether all that this way lacks is a thickness that can be used.
fn lacks_thickness(why: &Why) -> bool {
    [ONE_VIEW, BELOW, NOTHING, BEYOND].contains(&why.rule.as_str())
}

/// The plate lacks only its thickness, and the person can type that. But then they get a plate: so it is said why the views alone
/// make no part, and what a thickness makes of them. Which place of the views it is about stands under Details.
fn or_a_plate(views: &Why, plate: Why) -> Why {
    let reason = large(&plain(&views.rule).0);
    let rule = if plate.rule == ONE_VIEW {
        NO_THICKNESS
    } else {
        &plate.rule
    };
    let will = "With a thickness it is built as one flat plate, cut right through.";
    let about = format!(
        "Its views alone make no part. {reason}. {will} {}",
        plate.about
    );
    Why {
        about: about.trim_end().into(),
        more: views.about.clone(),
        ..Why::new(rule)
    }
}

/// The part that these sizes make, or why there is none. `asides`: what stands on the sheet and is in no size.
/// First the rows of the report about the thickness that was typed: it has them with a part and without.
/// When all shapes of the sheet together do not line up, only some of them may be its views (some_views.rs).
/// With "Stop and tell me" what the part says about itself is asked here, whichever way it came, and so is a gap that alone stops it.
pub fn tried(read: Read, typed: Answers, asides: &[Aside]) -> Went {
    if typed.doubt == Doubt::Build {
        return by_each_way(read, typed, asides);
    }
    let go = |read: Read| {
        let (rows, made) = by_each_way(read, typed, asides);
        (rows, made.and_then(agrees).and_then(has_all_circles))
    };
    let (rows, made) = go(read.clone());
    let is_part = |read| go(read).1.is_ok();
    (rows, made.map_err(|why| or_a_gap(&read, why, &is_part)))
}

/// By all shapes of the sheet, by places of different height, by some of the shapes.
fn by_each_way(read: Read, typed: Answers, asides: &[Aside]) -> Went {
    let (rows, first, views) = by_all_shapes(read.clone(), typed, asides);
    let some = || some_views(&read, &|read| by_one_way(read, typed, Way::Views, asides));
    let heights = |why: &Why| {
        let way = match typed.doubt {
            Doubt::Build => Way::Views,
            Doubt::Stop => Way::Ask,
        };
        levels(&read, why, typed.doubt, &|read| {
            let (rows, read) = answered(read, typed.thickness, way, asides);
            (rows, read.and_then(|read| made(read, asides)))
        })
    };
    // Places of different height, when nothing else explains the lines of all views. They are not made in both projections: more than
    // one part is tried, so that one of them fits in one projection says nothing against the other.
    let found = first.as_ref().err();
    let found = found.and_then(|why| heights(views.as_ref().unwrap_or(why)));
    let first = match found {
        Some(Ok((rows, made))) => return (rows, Ok(made)),
        Some(Err(why)) => Err(why),
        None => first,
    };
    match (first, views) {
        (Ok(plate), Some(why)) if why.rule == NO_LINE_UP => {
            match or_the_plate(&plate, why, some()) {
                Some(Ok((rows, made))) => (rows, Ok(made)),
                Some(Err(why)) => (rows, Err(why)),
                None => (rows, Ok(plate)),
            }
        }
        (Err(why), _) if typed.doubt == Doubt::Build => match some() {
            Some(Ok((rows, made))) => (rows, Ok(made)),
            Some(Err(more)) => (rows, Err(more.or(why))),
            None => (rows, Err(why)),
        },
        (first, _) => (rows, first),
    }
}

pub type Went = (Vec<[String; 2]>, Result<Tried, Why>);

/// Where the small sides are that were built straight: `its`, what `more` of them the builder names, and the texts that were not used
/// there. Each can be empty: when only a whole view is thin, the first one is.
pub fn one_text(its: &str, more: &str, gone: &[String]) -> Option<String> {
    let unused = format!("not used there: \"{}\"", gone.join("\", \""));
    let more = more.split("; ").filter(|one| !its.contains(one));
    let all = [its].into_iter().chain(more);
    let all = all.chain((!gone.is_empty()).then_some(unused.as_str()));
    let all: Vec<&str> = all.filter(|t| !t.is_empty()).collect();
    (!all.is_empty()).then(|| all.join("; "))
}

/// A sheet with sides that are drawn smaller than what the builder takes as one place (#78). Looked at larger, they are in the part;
/// when that gives none, they are built straight, and the part says so. None when there are no such sides.
fn with_small_sides(read: &Read, go: &dyn Fn(Read) -> Went) -> Option<Went> {
    let small = small_of(&read.file)?;
    let with = |file: File| Read {
        file,
        ..read.clone()
    };
    let larger = small.larger(&read.file).map(|file| go(with(file)));
    if let Some(made) = larger.filter(|made| made.1.is_ok()) {
        return Some(made);
    }
    let its = small.told(&read.file);
    let marked = |(rows, made): Went, gone: &[String]| {
        let made = made.map(|mut made| {
            let more = made.guesses.straight.take().unwrap_or_default();
            made.guesses.straight = one_text(&its, &more, gone);
            made
        });
        (rows, made)
    };
    let plain = go(read.clone());
    if plain.1.is_ok() {
        return Some(marked(plain, &[]));
    }
    let again = small.straight(&read.file).map(|(file, gone)| {
        // What is still thin then is the whole view.
        let thin = small_of(&file).and_then(|still| still.larger(&file));
        marked(go(with(thin.unwrap_or(file))), &gone)
    });
    Some(again.filter(|a| a.1.is_ok()).unwrap_or(plain))
}

/// Why there is no part with a small slanted side when nothing may be guessed.
fn small_side(its: &str) -> Why {
    Why {
        about: format!(
            "A slanted side is {its}. With \"{BUILD}\" you get the part, and a row says what to look at."
        ),
        ..Why::new(TOO_SMALL)
    }
}

/// With "Stop and tell me" a place where the part and the drawing differ is a question, and there is no part.
pub fn agrees(made: Tried) -> Result<Tried, Why> {
    match made.guesses.differs.as_slice() {
        [] => Ok(made),
        all => Err(Why {
            about: all
                .iter()
                .map(|[_, whole]| whole.as_str())
                .collect::<Vec<_>>()
                .join(" "),
            ..Why::new(DIFFERS)
        }),
    }
}

/// The same for circles in its views that were left out: each can be a hole.
fn has_all_circles(made: Tried) -> Result<Tried, Why> {
    match &made.guesses.circles {
        Some(circles) => Err(asked(circles)),
        None => Ok(made),
    }
}

/// From the sizes to a part, in the projection of the sheet or in the one that fits.
fn by_one_way(read: Read, typed: Answers, way: Way, asides: &[Aside]) -> Went {
    either_way(read, way, &|read| {
        let (rows, read) = answered(read, typed.thickness, way, asides);
        (rows, read.and_then(|read| made(read, asides)))
    })
}

/// The same from all shapes on the sheet. Last: why the views alone make no part, when it is a plate all the same.
fn by_all_shapes(
    read: Read,
    typed: Answers,
    asides: &[Aside],
) -> (Vec<[String; 2]>, Result<Tried, Why>, Option<Why>) {
    let go = |read: Read, way: Way| by_one_way(read, typed, way, asides);
    if typed.doubt == Doubt::Stop {
        // A side that would be lost is a question here, and no guess.
        let lost = small_of(&read.file).and_then(|small| small.asked(&read.file));
        let (rows, made) = go(read, Way::Ask);
        let made = made.and_then(|made| {
            let lost = lost.or_else(|| made.guesses.straight.clone());
            lost.map_or(Ok(made), |its| Err(small_side(&its)))
        });
        let made = made.and_then(|made| match &made.guesses.circles {
            Some(circles) => Err(asked(circles)),
            None => Ok(made),
        });
        return (rows, made, None);
    }
    let views = |read| go(read, Way::Views);
    let (rows, views) = with_small_sides(&read, &views).unwrap_or_else(|| views(read.clone()));
    if views.as_ref().is_ok_and(|v| v.guesses.steps == 0) {
        return (rows, views, None);
    }
    let (other_rows, plate) = go(read, Way::Plate);
    match (views, plate) {
        (Ok(views), Ok(mut plate)) => {
            let is_one = are_alike(&views.built.solid, &plate.built.solid);
            if !is_one && !plate.guesses.edges_only {
                return (rows, Ok(views), None);
            }
            match views.guesses.steps.cmp(&plate.guesses.steps) {
                std::cmp::Ordering::Equal if !is_one => (rows, Err(two(&views, &plate)), None),
                std::cmp::Ordering::Greater => {
                    let more = "With more guesses its views make another part.";
                    plate.guesses.misfit = (!is_one).then(|| more.into());
                    (other_rows, Ok(plate), None)
                }
                _ => (rows, Ok(views), None),
            }
        }
        (Ok(views), Err(_)) => (rows, Ok(views), None),
        (Err(why), Ok(mut plate)) => {
            plate.guesses.misfit = Some(misfit(&why));
            (other_rows, Ok(plate), Some(why))
        }
        // Only the thickness is missing in the plate: that is what the person can say.
        (Err(views), Err(plate)) if lacks_thickness(&plate) => {
            let is_one_view = lacks_thickness(&views);
            let views_why = views.clone();
            let why = if is_one_view {
                plate
            } else {
                or_a_plate(&views, plate)
            };
            (other_rows, Err(why), Some(views_why))
        }
        (Err(why), Err(plate)) => (rows, Err(nor_a_plate(why, &plate)), None),
    }
}
