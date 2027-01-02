//! The way of today from a page to a part, for the scoreboard of the slices (#301, tools/score): the same steps as `one_way` and
//! `looks::open`, with places between them at which the true answer of one slice can be put in, and without SolidCraft. What comes out is
//! counted from the part as this crate reckons it. Only with the feature `score`: no release has it, and nothing else uses it.
//! Provenance: original code. That it ends as `open` ends is tested in tools/score.

use crate::ask::Question;
use crate::choice::Choice;
use crate::guesses::Guesses;
use crate::opened::{Seen, Source, by_one_pen, seen, strokes_apart};
use crate::part::{ODD, UNLIKE, Why, compared};
use crate::report::{Report, Said};
use crate::second::Look;
use crate::sizes::{Read, read};
use crate::tried::{Answers, DIFFERS, Tried, tried};
use crate::{Want, one_pen, several};
use pdf2sc_plugin::file::{File, Projection, Unit};
use pdf2sc_reader::sizes::{Doubt, Sizes, State};
use pdf2sc_reader::{Drawing, Page, Refusal};
use serde_json::Value;

mod part;
use part::made;
pub use part::{Hole, Made};

/// What is known for sure. Each of these changes nothing by itself.
pub trait Truth {
    /// Before anything is read from the page.
    fn page(&self, _: &mut Page) {}
    /// Between the reader (slices 2 to 8) and the builder.
    fn sizes(&self, _: &Page, _: &mut Sizes) {}
    /// What the builder starts from (slices 5, 8, 9, 10 and 10b).
    fn file(&self, _: &mut File) {}
    /// Whether a part that the check refused is the right one (slice 11).
    fn is_part(&self, _: &Made) -> bool {
        false
    }
}

/// Nothing is known but what the sheet says.
pub struct Nothing;
impl Truth for Nothing {}

/// Why there is none: the reason as the builder has it, and where.
#[derive(Clone, Debug)]
pub struct Stopped {
    pub rule: String,
    pub about: String,
}

pub type End = Result<Made, Stopped>;

impl From<Why> for Stopped {
    fn from(why: Why) -> Self {
        let (rule, about) = (why.rule, why.about);
        Stopped { rule, about }
    }
}

fn refused(why: Refusal) -> Stopped {
    let (rule, about) = (why.to_string(), String::new());
    Stopped { rule, about }
}

/// The reasons by which the check of today (slice 11) refuses a part that was built.
pub const REFUSED: [&str; 3] = [UNLIKE, ODD, DIFFERS];

/// The part that the check refused, when `truth` knows that it is the right one.
fn despite(read: &Read, truth: &dyn Truth) -> Option<Made> {
    let ways = match *read.file.drawing.projection {
        Some(said) => vec![said],
        None => vec![Projection::Third, Projection::First],
    };
    ways.into_iter().find_map(|way| {
        let mut read = read.clone();
        *read.file.drawing.projection = Some(way);
        let (said, unit, guesses) = (Said::new(&read), read.unit_named(), read.guesses.clone());
        let tried = Tried {
            said,
            unit,
            built: compared(read, true).ok()?,
            guesses,
            picked: Vec::new(),
            measures: String::new(),
        };
        Some(made(&tried, &Value::Null)).filter(|made| truth.is_part(made))
    })
}

/// From the sizes at their places to the part: slices 5 and 8 to 11, as the program goes through them.
pub fn from_file(file: File) -> End {
    let doubtful = file.dimensions.iter().enumerate();
    let doubtful = doubtful.filter(|(_, size)| size.doubtful);
    let asks = doubtful.map(|(i, _)| (i, vec![Question::from(&Doubt::Strange)]));
    let read = Read {
        doubts: asks.collect(),
        file,
        unused: Vec::new(),
        unit: None,
        about: Vec::new(),
        guesses: Guesses {
            unit_is_said: true,
            ..Guesses::default()
        },
    };
    let tried = tried(read, Answers::default(), &[]).1?;
    let mut report = Report::of_a_file();
    report.part(&tried);
    Ok(made(&tried, &report.json()))
}

/// What slice 8 settles before anything is built.
pub struct Settled {
    pub unit: Option<Unit>,
    /// The sheet says the unit. Else it is a guess, and the part has a mark.
    pub is_said: bool,
    pub projection: Option<Projection>,
    /// How many points of the page one unit is, by the sizes or else by the title block.
    pub scale: Option<f64>,
    /// The scale of the sizes and that of the title block differ, or too few sizes say it.
    pub scale_is_open: bool,
}

pub fn settled(mut page: Page) -> Result<Settled, Stopped> {
    let want = Want::default();
    let source = Source {
        name: "x.pdf",
        sha256: &"0".repeat(64),
        pages: 1,
        kind: "pdf",
    };
    let sizes = page.sizes_settled(None).map_err(refused)?;
    let its = read(&page, &sizes, &source, None, want.answers.doubt)?;
    let scale = sizes.scale.per_point.or(sizes.scale.per_words);
    Ok(Settled {
        unit: its.file.drawing.unit,
        is_said: its.guesses.unit_is_said,
        projection: *its.file.drawing.projection,
        scale: scale.filter(|p| *p > 0.0).map(|p| 1.0 / p),
        scale_is_open: sizes.scale.state == State::Differ,
    })
}

/// How one look ended, and whether strokes of the page were put together to dashed lines in it.
struct Way {
    end: End,
    joined: bool,
}

fn one_way(seen: Seen, look: Look<'_>, want: Want, truth: &dyn Truth) -> Way {
    let (mut page, pages, kind) = (seen.page, seen.pages, seen.kind);
    truth.page(&mut page);
    let end = through(&mut page, (pages, kind), look, want, truth);
    Way {
        joined: end.is_err() && page.joins_strokes(),
        end,
    }
}

fn through(
    page: &mut Page,
    (pages, kind): (usize, &'static str),
    look: Look<'_>,
    want: Want,
    truth: &dyn Truth,
) -> End {
    let source = Source {
        name: "x.pdf",
        sha256: &"0".repeat(64),
        pages,
        kind,
    };
    let mut sizes = page.sizes_settled(want.unit).map_err(refused)?;
    truth.sizes(page, &mut sizes);
    page.without_numbers(&sizes.numbered);
    page.thin_by_color(&sizes);
    page.without_pictures(&sizes);
    let mut report = Report::new(page, pages, false);
    report.asides = page.asides(&sizes);
    let choice = want.unit.map(|unit| Choice::new(page, unit));
    let choice = choice.transpose().map_err(refused)?;
    let mut read = read(page, &sizes, &source, choice.as_ref(), want.answers.doubt)?;
    if look.taken > 0 {
        one_pen::mark(&mut read, look.taken, false);
    }
    if page.without_colors {
        one_pen::mark_without_colors(&mut read);
    }
    if let Some(why) = several::why(&sizes, false) {
        return Err(why.into());
    }
    truth.file(&mut read.file);
    let before = read.clone();
    let (typed, tried) = tried(read, want.answers, &report.asides);
    report.typed = typed;
    match tried {
        Ok(tried) if look.apart && tried.guesses.plate.is_some() => {
            Err(Why::new(crate::second::OTHER_VIEWS).into())
        }
        Ok(tried) => {
            report.part(&tried);
            Ok(made(&tried, &report.json()))
        }
        Err(why) if REFUSED.contains(&why.rule.as_str()) => {
            despite(&before, truth).ok_or_else(|| why.into())
        }
        Err(why) => Err(why.into()),
    }
}

/// A page of lines and texts that no file holds: one look, for the small cases.
pub fn from_page(page: Page, want: Want) -> End {
    let seen = Seen {
        page,
        painted: None,
        pages: 1,
        kind: "pdf",
    };
    one_way(seen, Look::default(), want, &Nothing).end
}

/// A drawing, as `looks::open` looks at it, up to where SolidCraft would build the part. `truth`: what is known of it.
pub fn from_pdf(bytes: Vec<u8>, want: Want, truth: &dyn Truth) -> End {
    let _known = pdf2sc_plugin::build::known::Open::new();
    let (first, drawing) = seen(bytes, "x.pdf").map_err(refused)?;
    let first = one_way(first, Look::default(), want, truth);
    let Some(drawing) = drawing.filter(|_| first.end.is_err()) else {
        return first.end;
    };
    later(&drawing, first.joined, want, truth).unwrap_or(first.end)
}

/// The looks after the first one, which count only when they give a part.
fn later(drawing: &Drawing, joined: bool, want: Want, truth: &dyn Truth) -> Option<End> {
    if let Some(seen) = joined.then(|| strokes_apart(drawing).ok()).flatten() {
        let look = Look {
            apart: true,
            ..Look::default()
        };
        let second = one_way(seen, look, want, truth).end;
        if second.is_ok() {
            return Some(second);
        }
    }
    for apart in [false, true] {
        let (seen, taken) = by_one_pen(drawing, apart).ok()??;
        let look = Look {
            taken,
            before: None,
            apart,
        };
        let second = one_way(seen, look, want, truth);
        if second.end.is_ok() {
            return Some(second.end);
        }
        if !second.joined {
            return None;
        }
    }
    None
}
