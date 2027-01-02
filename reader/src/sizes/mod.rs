//! Finds the sizes of a page: lengths, diameters, radii and angles with their lines, their tolerance and their count, the threads
//! and depths, the unit and the scale. Each size says what is doubtful about it. All of it is a proposal: only a person confirms.
//! Provenance: port of `web/page/read.js` and what it uses, of this repository.

mod agree;
mod alone;
mod amounts;
mod angles;
mod apart;
mod areas;
mod arrows;
mod asides;
mod assembly;
mod assign;
mod at_ends;
mod balloons;
mod bare;
mod beside;
mod bits;
mod blocks;
mod bores;
mod boxes;
mod brackets;
mod budget;
mod called_basic;
mod callouts;
mod captions;
mod circled;
mod convert;
mod dates;
mod depth;
mod doubt;
mod doubt_plain;
mod drawn;
mod drawn_flat;
mod drawn_numbers;
mod drawn_words;
mod dual;
mod dual_text;
mod ends;
mod facts;
mod filled;
mod finish;
mod frame;
mod frame_signs;
mod frames;
mod further;
mod gather;
mod general;
mod geometry;
mod glued;
mod grids;
mod ground;
mod guard;
mod half_heads;
mod hole_cells;
mod hole_rows;
mod hole_table;
mod idle;
mod in_pictures;
mod inspected;
mod inspection;
mod join;
mod kinds;
mod languages;
mod leaders;
mod left_out;
mod letters;
mod level;
mod levels;
mod likelier;
mod limited;
mod limits;
mod lost;
mod main_unit;
mod marks;
mod meaning;
mod measure;
mod measured_at;
mod named;
mod near;
mod no_sizes;
mod none;
mod not_clear;
mod not_read;
mod notation;
mod note;
mod note_count;
mod note_places;
mod note_units;
mod notes;
mod odd;
mod of_sheet;
mod one_side;
mod order;
mod other_words;
mod own;
mod own_line;
mod pairs;
mod parted;
mod parts;
mod pattern;
mod phrases;
mod pictured;
mod pitches;
mod places;
mod projection;
mod read;
mod read_steps;
mod read_texts;
mod reading;
mod rings;
mod round_ends;
mod round_or_flat;
mod rows;
mod run;
mod said;
mod scale;
mod seams;
mod second;
mod sheet_signs;
mod sign;
mod sign_beside;
mod size_table;
mod slanted;
mod sound;
mod speaks;
mod square;
mod stack;
mod stated;
mod statement;
mod stepped;
mod steps;
mod strip;
mod sums;
mod swapped;
mod symbol;
mod symbol_alone;
mod symbol_pic;
mod synonyms;
mod threads;
mod times;
mod title;
mod title_values;
mod tried;
mod tries;
mod tubes;
mod turned;
mod twice;
mod twin;
mod two_lines;
mod unclear;
mod underline;
mod understood;
mod unit;
mod unit_lean;
mod unit_rule;
mod unit_scale;
mod unit_signs;
mod unit_word;
mod unowned;
mod unsaid;
mod untoleranced;
mod value;
mod whole;
mod word_behind;
mod words;
mod words_of;
mod works;
mod zero_edge;
mod zero_lines;
mod zero_meant;
mod zero_rows;
mod zones;

pub use agree::Common;
pub use areas::IN_TABLE;
pub use areas::Why;
pub use asides::{Aside, Topic};
pub use assembly::{Sign, are_several};
pub use doubt::{Doubt, Taken, Word};
pub use drawn_flat::FlatRound;
pub use facts::{
    About as FactAbout, Asked, Fact, GeneralSaid, PartsSaid, Projection, ScaleSaid, SheetFacts,
    SheetsSaid, Sure, UnitKind, UnitSaid, sheet_facts, unit_that_fits,
};
pub use frames::InFrame;
pub use general::{General, Open, Question};
pub use hole_table::{Holes, Off};
pub use inspected::Numbered;
pub use kinds::{Kinds, Other, Proof, SheetKind, Witness};
pub use main_unit::Sign as MainSign;
pub use meaning::{Meaning, meaning};
pub use no_sizes::NoSizes;
pub use odd::Odd;
pub use of_sheet::counts_sheets;
pub use read::{places_of, sizes_of, ties_of};
pub use read_texts::{statements_of, texts_of};
pub use reading::About;
pub use round_or_flat::AsDiameter;
pub use scale::{Scale, State};
pub use seams::{Places, Statements, Texts, Ties};
pub use speaks::{asks_for_shape, asks_in_title, speaks_of_shape};
pub use statement::{For, Rule};
pub use title::{Field, Title};
pub use tubes::{Tube, tube};
pub use unit::{By, Marks};
pub use unit_lean::lean;
pub use unit_signs::{Says, UnitSigns};
pub use unit_word::UnitWord;
pub use value::Tolerance;
pub use works::Work;

pub(crate) use asides::asides;
pub(crate) use called_basic::call_basic;
pub(crate) use hole_rows::read;

use crate::shapes::Point;
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    Mm,
    Inch,
}

impl Unit {
    /// As it stands behind a number.
    pub fn sign(self) -> &'static str {
        match self {
            Self::Mm => "mm",
            Self::Inch => "in",
        }
    }
}

impl fmt::Display for Unit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Mm => "mm",
            Self::Inch => "inch",
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Length,
    Diameter,
    Radius,
    /// Its value is in degrees.
    Angle,
}

/// A size with its place on the page. Its value and its tolerance are in the unit of the drawing.
#[derive(Clone, Debug, PartialEq)]
pub struct Size {
    pub kind: Kind,
    /// The number with its sign, as it stands on the drawing.
    pub text: String,
    /// None: nobody can say it for sure. A doubt says why.
    pub value: Option<f64>,
    /// Its own one. None: the general one of the drawing holds, when there is one.
    pub tolerance: Option<Tolerance>,
    /// How often it is there.
    pub count: u32,
    /// The drawing says so. Else it is 1, and nobody has said it.
    pub counted: bool,
    /// What else the number can be.
    pub others: Vec<String>,
    /// Words of the drawing that go into its name.
    pub words: Vec<String>,
    /// The two ends of a length, three points on a circle, the corner of an angle with a point on each side, or nothing when no
    /// line was found.
    pub points: Vec<Point>,
    /// Does the number fit the length of its line? None: the scale is not known.
    pub fits: Option<bool>,
    /// Only for reference, by brackets or by REF.
    pub reference: bool,
    /// In a box: its tolerance stands in a frame. Or a note calls each plain size so (`General::basic`).
    pub basic: bool,
    /// Measured from the place with the 0 of a row of numbers (zero_edge.rs). How many places a count such as 2X says stands in its words.
    pub from_zero: bool,
    pub doubts: Vec<Doubt>,
    /// What a person can want to know, and that asks nothing.
    pub told: Vec<String>,
    /// The middles of the other circles that this diameter counts.
    pub alike: Vec<Point>,
    /// Around its text, and the middle of it.
    pub corners: [Point; 4],
    pub at: Point,
}

impl Size {
    /// Joined to its line, as long as its line and without any doubt. A person confirms it all the same.
    pub fn sure(&self) -> bool {
        self.doubts.is_empty()
            && self.value.is_some()
            && !self.points.is_empty()
            && self.fits == Some(true)
            && !self.reference
    }
}

/// A thread, a depth or a chamfer. It has no line of its own, and what it says stays its text.
#[derive(Clone, Debug, PartialEq)]
pub struct Note {
    pub about: About,
    pub text: String,
    pub count: u32,
    pub doubts: Vec<Doubt>,
    pub corners: [Point; 4],
    pub at: Point,
}

/// A text that is no size, and why.
#[derive(Clone, Debug, PartialEq)]
pub struct Left {
    pub text: String,
    pub why: Why,
    pub corners: [Point; 4],
    /// This very text was taken, or is asked, as the general tolerance or as a field of the title block. Another text with the
    /// same letters is not.
    pub used: bool,
    /// The lines of the title block go around it.
    pub lined: bool,
}

/// One size of the sheet in both units, as it is written there.
#[derive(Clone, Debug, PartialEq)]
pub struct Both {
    pub mm: String,
    pub inch: String,
    /// How far the two numbers are apart, in mm.
    pub apart: f64,
    /// What says that the unit that was taken is the main one, and what says the other one.
    pub by: MainSign,
    pub against: Vec<MainSign>,
    /// Some sizes are round in mm only, and others in inches only.
    pub mixed: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sizes {
    /// The one unit that the drawing names, and what says so.
    pub unit: Option<Unit>,
    pub by: Option<By>,
    /// All that it names: more than one is a question, also beside a `unit`, which is taken then with a mark.
    pub units: Vec<Unit>,
    pub marks: Marks,
    /// A unit that is not read: centimeters, meters or feet.
    pub foreign: Option<&'static str>,
    /// Sizes stand there in both units, and the sheet does not say itself which one counts, or something is against it. The size with
    /// the largest difference.
    pub both: Option<Both>,
    /// The only word that names the unit, METRIC or MM alone. When the rest of the sheet speaks against it, it is no answer, and
    /// `unit` is none.
    pub word: Option<UnitWord>,
    /// Whether it is in mm, in inches, has both at each size, or mixes them, and what says so.
    pub kinds: Kinds,
    pub scale: Scale,
    /// First those with a doubt.
    pub sizes: Vec<Size>,
    /// Bare numbers on a picture that stand at no line. None is taken as a size, but each can be one whose line was not found.
    pub loose: Vec<Size>,
    pub notes: Vec<Note>,
    pub left: Vec<Left>,
    /// The numbers 1 to this one stand in circles of one size, each once, and no note has such a number. They are taken as those of
    /// an inspection plan, and no size asks because of them.
    pub plan: Option<usize>,
    /// All numbers in circles that were taken so by their form, each with the size beside it (inspection.rs). They were left out before
    /// the sizes were read, and are in no other list here.
    pub numbered: Vec<Numbered>,
    /// What says that the sheet shows several parts: each kind of sign once. `are_several` says whether they are enough.
    pub assembly: Vec<Sign>,
    /// What holds for the sizes without a tolerance of their own. It is written into none of them.
    pub general: General,
    pub title: Title,
    /// The ends of the dimension lines that have no number, or one that could not be read.
    pub bare: Vec<[Point; 2]>,
    /// The tip of each arrow, and a place one point before it, out of the arrow.
    pub arrows: Vec<[Point; 2]>,
    /// Around each word or number that is drawn as lines or shapes on a sheet with texts. Nobody has read them.
    pub drawn: Vec<[f64; 4]>,
    /// The corners of each drawn sign that belongs to the sheet or to a text for sure, and to no view (sheet_signs.rs).
    pub signs: Vec<[Point; 4]>,
    /// The middle of each sign of the projection.
    pub projections: Vec<Point>,
    /// How many texts nobody sees, or that stand far outside of the page.
    pub unseen: usize,
    /// For who shows the page: the way in which most letters run, in degrees clockwise, the tolerance frames in words, and where the
    /// texts stand that a size has taken.
    pub way: f64,
    pub frames: Vec<InFrame>,
    pub joined: Vec<[Point; 4]>,
    /// The rings a little flatter than round that were taken as circles and that no size proves, and the middles of those that are none.
    pub flat: Vec<FlatRound>,
    pub(crate) ovals: Vec<Point>,
    /// The table that some of the sizes are from.
    pub holes: Option<Holes>,
}
