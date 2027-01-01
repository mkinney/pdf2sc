//! Reads a file of dimensions, version 1 or 2, and refuses everything else with a plain message.
//! Provenance: original code after docs/format.md and the schemas in format/ of this repository.

pub use crate::fields::{New, given};
use crate::fields::{maybe, nothing};
pub use crate::file_views::{Along, LinesUp, Projection, View, ViewKind};
use crate::unusable::Unusable;
use crate::whole_sheet::Assumed;
use crate::with_picture::{WITH_PICTURE, has_picture, too_large};
use crate::{rules, short};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// As format/check.js: a larger file is refused before it is read.
pub const MAX_BYTES: usize = 2 * 1024 * 1024;

#[derive(Deserialize, Serialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Length,
    Diameter,
    Radius,
    Angle,
    Note,
}

#[derive(Deserialize, Serialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Unit {
    Mm,
    Inch,
    Degree,
}

impl Unit {
    /// The unit as SolidCraft's expressions write it.
    pub fn sign(self) -> &'static str {
        match self {
            Unit::Mm => "mm",
            Unit::Inch => "in",
            Unit::Degree => "deg",
        }
    }

    /// How many mm or degrees one of it is: SolidCraft replies in these.
    pub fn factor(self) -> f64 {
        if self == Unit::Inch { 25.4 } else { 1.0 }
    }
}

/// Who said the unit of the drawing.
#[derive(Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum UnitFrom {
    Person,
    Drawing,
    LastTime,
    Default,
}

#[derive(Deserialize, Serialize, Clone, Copy, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct Tolerance {
    pub upper: f64,
    pub lower: f64,
}

#[derive(Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct File {
    #[serde(rename = "format")]
    pub _format: String,
    pub version: f64,
    pub drawing: Drawing,
    pub dimensions: Vec<Dimension>,
    /// The numbers of the views that the person chose in the plugin (views.rs); none: all. Never in a file.
    #[serde(skip)]
    pub picked: Vec<usize>,
    /// The middle of the view that is one flat plate, cut right through, as the person said (plate.rs). Never in a file.
    #[serde(skip)]
    pub plate: Option<[f64; 2]>,
    /// The person has said no to "Is this one round part?" (turned_reading.rs). Never in a file.
    #[serde(skip)]
    pub not_round: bool,
    /// The person has said to build the part all the same, though one line does not fit the others (look_odd.rs). Never in a file.
    #[serde(skip)]
    pub despite: Option<crate::build::look_odd::Yes>,
    /// A view that says no scale may be measured by the scale of another one that lines up with it (build/lack.rs). Never in a file.
    #[serde(skip)]
    pub other_scale: bool,
    /// What else stands on the sheet and is in no size, as the importer or the page has read it. Never in a file.
    #[serde(skip)]
    pub texts: Vec<String>,
    /// The ends of dimension lines whose number nobody could read. None: the sheet is not there, as with a saved file.
    #[serde(skip)]
    pub unread: Option<Vec<[[f64; 2]; 2]>>,
    /// The person wants each guess marked, so what such a line is for may be measured (build/lack.rs). A yes to one odd line is not that,
    /// and never where a table has the numbers of sizes that the sheet names by letters. Never in a file.
    #[serde(skip)]
    pub past_unread: bool,
    /// The tip of each arrow on the sheet, and a place one point before it, out of the arrow (build/inside.rs). Never in a file.
    #[serde(skip)]
    pub arrows: Vec<[[f64; 2]; 2]>,
    /// The corners of each drawn sign that belongs to the sheet or to a text for sure (build/signs.rs). Never in a file.
    #[serde(skip)]
    pub signs: Vec<[[f64; 2]; 4]>,
    /// The middles of the texts in the title block, in tables and at the edge of the sheet, and of the sign of the projection
    /// (build/title_block.rs). None: the sheet is not there, as with a saved file. Never in a file.
    #[serde(skip)]
    pub in_cells: Option<Vec<[f64; 2]>>,
    /// The sizes beside which the sheet says how often they are there, also once, by their numbers. Never in a file.
    #[serde(skip)]
    pub counted: BTreeSet<usize>,
    /// The sizes that the sheet calls not to scale by a line or a text at them (build/not_to_scale.rs). Never in a file.
    #[serde(skip)]
    pub not_to_scale: BTreeSet<usize>,
    /// The sizes that were seen on the sheet and left out, because no number or no line was found. Never in a file.
    #[serde(skip)]
    pub unusable: Vec<Unusable>,
    /// All whole lines are equally wide on the sheet, and the importer has made some thinner for their color alone. Never in a file.
    #[serde(skip)]
    pub by_color: bool,
    /// What the sheet says about how many parts it shows (build/together.rs). Never in a file.
    #[serde(skip)]
    pub how_many: crate::build::together::Signs,
    /// Which part of those with places of different height is asked for, from 0 (build/levels/). Never in a file.
    #[serde(skip)]
    pub levels: Option<usize>,
}

#[derive(Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Drawing {
    pub sha256: String,
    #[serde(deserialize_with = "given")]
    pub file_name: Option<String>,
    #[serde(rename = "kind")]
    pub _kind: DrawingKind,
    pub page: Page,
    pub turn: f64,
    /// So many times as large as the sheet all places are, when it is looked at larger (build/small_sides.rs). Never in a file.
    #[serde(skip)]
    pub larger: Option<f64>,
    /// How many points of the page a pixel of the picture is that was read. None for a PDF. Never in a file.
    #[serde(skip)]
    pub pixel: Option<f64>,
    #[serde(deserialize_with = "given")]
    pub unit: Option<Unit>,
    /// None in a file from before it was added.
    #[serde(default, deserialize_with = "maybe")]
    pub unit_from: Option<UnitFrom>,
    #[serde(default, deserialize_with = "maybe")]
    pub general_tolerance: Option<crate::general::General>,
    /// Why the sheet's general tolerance is not clear, so that no size has it: each size says so. Never in a file.
    #[serde(skip)]
    pub general_open: Option<String>,
    /// A note calls each size without a tolerance basic: also one that stands in a note, which has no role in a file. Never in a file.
    #[serde(skip)]
    pub all_basic: bool,
    #[serde(deserialize_with = "given")]
    pub scale: Option<Scale>,
    #[serde(default = "nothing")]
    pub projection: New<Projection>,
    #[serde(default = "nothing")]
    pub lines: New<Vec<LineKind>>,
    /// What the reader assumed about the whole sheet. Empty in a file from before it was added.
    #[serde(default)]
    pub assumed: Vec<Assumed>,
    pub title_block: TitleBlock,
    pub views: Vec<View>,
}

impl Drawing {
    /// A photo or a screenshot, and no page of a PDF.
    pub fn is_picture(&self) -> bool {
        self.page.unit == PageUnit::Px
    }
}

#[derive(Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Dash {
    None,
    Dash,
    Chain,
}

/// The lines of one kind.
#[derive(Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct LineKind {
    pub width: f64,
    pub dash: Dash,
    pub lines: Vec<[f64; 4]>,
    pub arcs: Vec<[f64; 5]>,
}

#[derive(Clone, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum DrawingKind {
    Pdf,
    Png,
    Jpeg,
    Webp,
    Gif,
    Bmp,
    Avif,
    Heic,
}

#[derive(Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum PageUnit {
    Pt,
    Px,
}

#[derive(Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Page {
    pub number: f64,
    pub of: f64,
    pub width: f64,
    pub height: f64,
    pub unit: PageUnit,
}

#[derive(Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Scale {
    pub from: [f64; 2],
    pub to: [f64; 2],
    pub distance: f64,
    pub text: String,
}

#[derive(Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct TitleBlock {
    #[serde(deserialize_with = "given")]
    pub part_name: Option<String>,
    #[serde(deserialize_with = "given")]
    pub drawing_number: Option<String>,
    #[serde(deserialize_with = "given")]
    pub revision: Option<String>,
    #[serde(deserialize_with = "given")]
    pub material: Option<String>,
    #[serde(deserialize_with = "given")]
    pub scale: Option<String>,
}

#[derive(Deserialize, Serialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum About {
    Thread,
    Material,
    Depth,
    Surface,
    Other,
}

#[derive(Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Who {
    Person,
    Reader,
}

#[derive(Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ReadBy {
    pub who: Who,
    #[serde(deserialize_with = "given")]
    pub name: Option<String>,
}

#[derive(Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct First {
    #[serde(deserialize_with = "given")]
    pub text: Option<String>,
    #[serde(deserialize_with = "given")]
    pub value: Option<f64>,
}

#[derive(Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Dimension {
    pub id: String,
    /// Random, for this one mark; none in a file from before it was added.
    #[serde(default, deserialize_with = "maybe")]
    pub key: Option<String>,
    pub kind: Kind,
    #[serde(deserialize_with = "given")]
    pub about: Option<About>,
    #[serde(deserialize_with = "given")]
    pub name: Option<String>,
    #[serde(deserialize_with = "given")]
    pub text: Option<String>,
    /// What stands beside the number.
    #[serde(default = "nothing")]
    pub words: New<String>,
    /// Whose depth a note says.
    #[serde(default = "nothing")]
    pub belongs_to: New<String>,
    #[serde(deserialize_with = "given")]
    pub value: Option<f64>,
    #[serde(deserialize_with = "given")]
    pub unit: Option<Unit>,
    #[serde(deserialize_with = "given")]
    pub tolerance: Option<Tolerance>,
    #[serde(default, deserialize_with = "maybe")]
    pub role: Option<crate::general::Role>,
    pub count: f64,
    pub points: Vec<[f64; 2]>,
    #[serde(deserialize_with = "given")]
    pub view: Option<String>,
    pub read_by: ReadBy,
    #[serde(deserialize_with = "given")]
    pub confidence: Option<f64>,
    pub doubtful: bool,
    pub other_readings: Vec<String>,
    #[serde(deserialize_with = "given")]
    pub corrected_from: Option<First>,
    pub confirmed: bool,
    #[serde(skip)] // Never in a file: drawn in the middle, and put there (assume.rs).
    pub in_the_middle: bool,
    #[serde(skip)] // Nor this: it is from the text of another one (bolt_circle.rs).
    pub of_thread: bool,
}

/// Why a file is not taken.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refused {
    /// It is broken, or it is something else.
    Broken(String),
    /// It is right, but not for this plugin.
    NotForUs(String),
}

#[derive(Clone, Deserialize)]
struct Head {
    format: String,
    version: f64,
}

const OTHER: &str = "This is not a file of pdf2sc. Choose the file that the web page saved: its name ends in .pdf2sc.json.";

/// The file, checked against the format.
pub fn read(bytes: &[u8]) -> Result<File, Refused> {
    let broken = |text: String| Refused::Broken(text);
    if has_picture(bytes) {
        return Err(Refused::NotForUs(WITH_PICTURE.into()));
    }
    if bytes.len() > MAX_BYTES {
        return Err(broken(too_large(bytes).into()));
    }
    let bytes = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes);
    let head: Head = serde_json::from_slice(bytes).map_err(|e| {
        broken(if e.is_data() {
            OTHER.into()
        } else {
            format!("The file is damaged, or it is another kind of file. {OTHER}")
        })
    })?;
    if head.format != "pdf2sc-dimensions" {
        return Err(broken(OTHER.into()));
    }
    if head.version > 2.0 && head.version.fract() == 0.0 {
        return Err(Refused::NotForUs(format!(
            "The file has version {} of the format, and this plugin knows only versions 1 and 2. Install a newer pdf2sc plugin.",
            head.version
        )));
    }
    if head.version != 1.0 && head.version != 2.0 {
        return Err(broken(
            "The file does not say which version of the format it has.".into(),
        ));
    }
    let changed = |detail: &str| {
        broken(format!(
            "The file is damaged or was changed by hand. Save it again on the web page. What is wrong: {}",
            short(detail, 160)
        ))
    };
    let mut file: File = serde_json::from_slice(bytes).map_err(|e| changed(&e.to_string()))?;
    rules::check(&file).map_err(|e| changed(&e))?;
    let (many, most) = (file.dimensions.len(), crate::MAX_ROWS);
    if many > most {
        return Err(Refused::NotForUs(format!(
            "The file has {many} dimensions, and this plugin takes at most {most}. Split them into two files on the web page."
        )));
    }
    crate::build::thread_depth::own_sizes(&mut file);
    Ok(file)
}
