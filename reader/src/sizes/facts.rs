//! What the texts of a sheet say about the whole sheet: its unit, its scale and the scale of single views, how its views stand,
//! the general tolerance, how many sheets and parts there are. Each fact says how sure it is and which texts say it. A clear
//! statement beats the look of the numbers; what is said twice in two ways is a question and never a silent choice.
//! Provenance: original code (#311). The rules that it asks stand in the files that it names; docs/sheet-facts.md has the list.

mod parts;
mod scale;
mod sheets;
mod tolerance;
mod unit;

pub use unit::unit_that_fits;

use super::{Rule, Sizes, Unit};
use crate::Page;

/// How sure the sheet is of a thing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sure {
    /// The sheet says it, and nothing on it says something else.
    Sure,
    /// It is the likely answer, and a person has to look at it.
    Marked,
    /// The sheet speaks of it, and nobody can take an answer from what it says.
    Asked,
    /// The sheet says nothing about it.
    Unsaid,
}

/// One thing that is known about a sheet.
#[derive(Clone, Debug, PartialEq)]
pub struct Fact<T> {
    /// None: there is no answer to take.
    pub value: Option<T>,
    pub sure: Sure,
    /// The texts that say it, as they stand on the sheet. For a unit that only signs say, the signs in words.
    pub by: Vec<String>,
    /// In one sentence: why it is so sure, or what is asked.
    pub why: String,
}

impl<T> Fact<T> {
    pub(super) fn unsaid(why: &str) -> Self {
        Self::new(None, Sure::Unsaid, Vec::new(), why)
    }

    pub(super) fn new(
        value: Option<T>,
        sure: Sure,
        by: Vec<String>,
        why: impl Into<String>,
    ) -> Self {
        Self {
            value,
            sure,
            by,
            why: why.into(),
        }
    }
}

/// What kind of sheet it is by its units (docs/decisions/301-unit-kinds.md).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnitKind {
    Inch,
    Mm,
    /// The same size in both units, at most sizes.
    Both,
    /// Each size once, some in mm and some in inches.
    Mixed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnitSaid {
    /// The unit of the sizes that name none.
    pub unit: Unit,
    pub kind: UnitKind,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ScaleSaid {
    /// So much on the paper for so much of the part.
    Ratio([f64; 2]),
    /// The sheet says that it is not drawn to scale: its lines are no witness for a size.
    NotToScale,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Projection {
    First,
    Third,
}

impl Projection {
    /// As `Page::projection` names it.
    pub fn name(self) -> &'static str {
        match self {
            Self::First => "first",
            Self::Third => "third",
        }
    }
}

/// The general tolerance, as far as it was read.
#[derive(Clone, Debug, PartialEq)]
pub struct GeneralSaid {
    pub rules: Vec<Rule>,
    pub standard: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SheetsSaid {
    /// Which one this is.
    pub this: Option<u32>,
    /// How many belong together.
    pub of: u32,
    /// The sheet only points to another one: there are so many at least.
    pub at_least: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PartsSaid {
    pub several: bool,
    /// How many, when a list or their names say it.
    pub count: Option<usize>,
}

/// What a fact is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum About {
    Unit,
    Scale,
    Projection,
    Tolerance,
    Sheets,
    Parts,
}

/// A question that the sheet leaves open.
#[derive(Clone, Debug, PartialEq)]
pub struct Asked {
    pub about: About,
    pub why: String,
    pub by: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SheetFacts {
    pub unit: Fact<UnitSaid>,
    /// The scale of the sheet.
    pub scale: Fact<ScaleSaid>,
    /// The scales that stand at a single view, each with its text. They never change a size.
    pub views: Vec<Fact<[f64; 2]>>,
    pub projection: Fact<Projection>,
    pub tolerance: Fact<GeneralSaid>,
    pub sheets: Fact<SheetsSaid>,
    pub parts: Fact<PartsSaid>,
}

impl SheetFacts {
    /// What is asked: each fact that the sheet speaks of and that nobody can take from it.
    pub fn asked(&self) -> Vec<Asked> {
        fn one<T>(about: About, fact: &Fact<T>) -> Option<Asked> {
            (fact.sure == Sure::Asked).then(|| Asked {
                about,
                why: fact.why.clone(),
                by: fact.by.clone(),
            })
        }
        let all = [
            one(About::Unit, &self.unit),
            one(About::Scale, &self.scale),
            one(About::Projection, &self.projection),
            one(About::Tolerance, &self.tolerance),
            one(About::Sheets, &self.sheets),
            one(About::Parts, &self.parts),
        ];
        all.into_iter().flatten().collect()
    }
}

/// From the texts of a sheet to what is known about it. `page`: its texts with their places; when it has lines too, the drawn
/// symbol of the projection and the lengths of the lines count as signs. `sizes`: what the reader read on this page when nobody
/// had chosen a unit.
pub fn sheet_facts(page: &Page, sizes: &Sizes) -> SheetFacts {
    let (scale, views) = scale::scale(sizes);
    SheetFacts {
        unit: unit::unit(page, sizes),
        scale,
        views,
        projection: projection(page),
        tolerance: tolerance::tolerance(sizes),
        sheets: sheets::sheets(sizes, page.scanned),
        parts: parts::parts(sizes),
    }
}

/// A word wins over a drawn symbol, and the symbol is only assumed (docs/decisions/303-assumed-about-the-sheet.md).
fn projection(page: &Page) -> Fact<Projection> {
    let [third, first] = page.projections();
    let drawn = match page.projection() {
        Some("third") => Some(Projection::Third),
        Some("first") => Some(Projection::First),
        _ => None,
    };
    match (third.is_empty(), first.is_empty(), drawn) {
        (false, false, _) => Fact::new(
            None,
            Sure::Asked,
            [first, third].concat(),
            "the sheet names both the first and the third angle",
        ),
        (false, true, _) => Fact::new(Some(Projection::Third), Sure::Sure, third, "named in words"),
        (true, false, _) => Fact::new(Some(Projection::First), Sure::Sure, first, "named in words"),
        (true, true, Some(way)) => Fact::new(
            Some(way),
            Sure::Marked,
            Vec::new(),
            "only the drawn symbol says it, and no word",
        ),
        (true, true, None) => {
            Fact::unsaid("no word and no symbol names it: both ways have to be tried")
        }
    }
}
