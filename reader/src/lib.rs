//! Reads one page of a PDF drawing: its texts with their places, its lines, arcs and filled shapes, in points of the
//! page as it is shown, y down, as `web/page/content.js` gives them. `sizes` finds the sizes in these
//! (#167). This library knows nothing of SolidCraft, so that the web page and a command line tool can use it.
//! Provenance: original code on the public interface of hayro-interpret (MIT or Apache-2.0).

mod blots;
mod by_color;
mod clip;
mod closed_views;
mod comments;
mod drawn_sheet;
mod enlarge;
mod flat_rounds;
mod in_rows;
mod line_colors;
mod linework;
mod loose;
mod net_of_lines;
mod numbered;
mod on_picture;
mod one_pen;
mod one_pen_heads;
mod one_pen_rows;
mod opaque;
mod own_letters;
mod packed;
mod page;
mod page_sizes;
mod pen;
#[cfg(feature = "picture")]
pub mod picture;
mod runs_on;
pub mod scan;
mod shape;
mod shape_parts;
pub mod shapes;
mod sight;
mod sign_shape;
mod size_lines;
#[cfg(test)]
mod size_lines_tests;
pub mod sizes;
mod stairs;
mod strokes;
mod thin;
mod thin_forms;
mod thin_ink;
mod thin_letters;
mod thin_rows;
mod thin_ways;
mod thin_windows;
mod unpack;
mod upright;
mod views_alone;
#[cfg(test)]
mod views_alone_tests;
mod work;

pub use comments::Comment;
pub use linework::LineKind;
pub use opaque::Opaque;
pub use page::Page;
pub use pen::OfSizes;
pub use pen::Pen;
pub use sight::{Part, Text};
pub use upright::Turn;

use hayro_interpret::hayro_syntax::object::dict::keys::{OCMD, TYPE, USER_UNIT, VE};
use hayro_interpret::hayro_syntax::object::{Dict, Name, Object};
use hayro_interpret::hayro_syntax::page::Page as PdfPage;
use hayro_interpret::hayro_syntax::{LoadPdfError, Pdf};
use hayro_interpret::kurbo::Rect;
use hayro_interpret::{
    Context, InterpreterCache, InterpreterSettings, InterpreterWarning, RenderContent,
    TransformExt, interpret_page,
};
use std::fmt;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

pub const MOST_BYTES: u64 = 64 << 20;
/// Points, about 35 m: no sheet of paper is longer.
const LONGEST: f32 = 100_000.0;

/// Why a file cannot be read. Its text is the end of a sentence that names the file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    TooLarge,
    NoPdf,
    Password,
    NoPage,
    PageSize,
    /// One that is drawn beside the lines.
    PictureOnPage,
    TooMuch,
    TooLong,
    /// Nobody can say before how long a part of it becomes.
    Unclear,
    /// To find its parts takes too long.
    Damaged,
    Picture,
    Empty,
    /// The lines and texts are there, but no size is looked for.
    Crowded,
    /// A picture file that is damaged, or of a kind that is not read.
    BadPicture,
    /// With more pixels than are read.
    LargePicture,
    /// More lines, letters or specks than are read on a picture.
    FullPicture,
    /// It is no drawing: no paper with lines on it.
    Photo,
    /// Its words stand on their side or on their head.
    Turned,
    /// No piece of ink on it can be a letter or a digit.
    NoNumbers,
    /// Only a shaded picture of a part is on it.
    Shaded,
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::TooLarge => "the file is larger than 64 MB",
            Self::NoPdf => "it is damaged, or it is no PDF file",
            Self::Password => {
                "it is protected with a password. Save a copy without one, and open that"
            }
            Self::NoPage => "it has no page",
            Self::PageSize => "its page has no size that can be used",
            Self::PictureOnPage => {
                "a picture on the page has too many pixels. Save the PDF again with a smaller one, and open that"
            }
            Self::TooMuch => "the page has more lines or texts than a drawing of one part",
            Self::TooLong => {
                "a part of it is too long when it is unpacked, or its parts together take too long"
            }
            Self::Unclear => {
                "it does not say plainly how a part of it is packed. Save it again with another program, and open that"
            }
            Self::Damaged => {
                "it is damaged, and finding its parts takes too long. Save it again with another program, and open that"
            }
            Self::Picture => {
                "the page is a scan or a photo. Save the page as a picture, best as PNG, and open that"
            }
            Self::Empty => "there are no lines on the page",
            Self::Crowded => "the page has so many lines on one place, or so much text, that its sizes cannot be found",
            Self::BadPicture => "the picture is damaged, or a piece of it is missing. Save it again as PNG, and open that",
            Self::LargePicture => "the picture has too many pixels. Make it smaller, to 4000 x 3000 at most, and open that",
            Self::Shaded => {
                "it is a shaded picture of a part, and has no sizes to build from. Open the drawing of the part, with its views and sizes"
            }
            Self::Turned => "the drawing lies on its side or stands on its head. Turn the picture until its words can be read, and open that",
            Self::NoNumbers => "it has no numbers that can be read. Open a larger picture of the drawing, with its views and sizes",
            Self::FullPicture => "it has more lines, letters or specks than a drawing of one part. Scan it again from a clean sheet, or cut out the views of one part with their sizes",
            Self::Photo => "it is a photo or a shaded picture, and no drawing with lines on plain paper. Open a picture of the drawing, with its views and sizes",
        })
    }
}

impl std::error::Error for Refusal {}

impl From<unpack::Unmeasured> for Refusal {
    fn from(why: unpack::Unmeasured) -> Self {
        match why {
            unpack::Unmeasured::TooLong => Self::TooLong,
            unpack::Unmeasured::Unclear => Self::Unclear,
            unpack::Unmeasured::Damaged => Self::Damaged,
        }
    }
}

/// How many points of 1/72 inch one unit of the page is; `None` when what the page says is no such number.
fn unit(page: &PdfPage<'_>) -> Option<f32> {
    if page.raw().contains_key(USER_UNIT) {
        page.raw().get::<f32>(USER_UNIT).filter(|n| *n > 0.0)
    } else {
        Some(1.0)
    }
}

/// A PDF file that is open.
pub struct Drawing {
    pdf: Pdf,
    /// A group of objects is damaged, and nobody can say which pages the lost ones belong to.
    damaged: bool,
}

impl Drawing {
    pub fn open(bytes: Vec<u8>) -> Result<Self, Refusal> {
        if bytes.len() as u64 > MOST_BYTES {
            return Err(Refusal::TooLarge);
        }
        packed::check(&bytes)?;
        let pdf = Pdf::new(bytes).map_err(|why| match why {
            LoadPdfError::Decryption(_) => Refusal::Password,
            LoadPdfError::Invalid => Refusal::NoPdf,
        })?;
        let (mut work, mut damaged) = (unpack::MOST_WORK, false);
        let mut grouped = unpack::MOST_GROUPED;
        for object in pdf.objects() {
            if let Object::Stream(part) = object {
                let found = packed::measure(&part, unpack::MOST_UNPACKED)?;
                work = work.checked_sub(found.work).ok_or(Refusal::TooLong)?;
                if packed::is_group(part.dict()) {
                    grouped = grouped.checked_sub(found.long).ok_or(Refusal::TooLong)?;
                    damaged |= !found.whole || part.decoded_data().is_err();
                }
            }
        }
        Ok(Self { pdf, damaged })
    }

    pub fn pages(&self) -> usize {
        self.pdf.pages().len()
    }

    /// A page that can be painted.
    #[cfg(feature = "picture")]
    fn page(&self, number: usize) -> Result<(&PdfPage<'_>, work::Found), Refusal> {
        let (page, found) = self.checked(number)?;
        if found.large_picture {
            return Err(Refusal::PictureOnPage);
        }
        Ok((page, found))
    }

    /// Also what is wrong with it.
    fn checked(&self, number: usize) -> Result<(&PdfPage<'_>, work::Found), Refusal> {
        let page = self.pdf.pages().get(number).ok_or(Refusal::NoPage)?;
        let (width, height) = page.render_dimensions();
        let unit = unit(page).ok_or(Refusal::PageSize)?;
        let fits = |n: f32| [n, n * unit].iter().all(|n| (1.0..=LONGEST).contains(n));
        if !fits(width) || !fits(height) {
            return Err(Refusal::PageSize);
        }
        let mut found = work::check(page).map_err(|_| Refusal::TooMuch)?;
        found.damaged |= self.damaged;
        Ok((page, found))
    }

    /// All that a person sees on page `number` (from 0), or why it is no drawing that can be read.
    pub fn read(&self, number: usize) -> Result<Page, Refusal> {
        let (mut out, found) = self.interpret(number, false)?;
        if out.lines.is_empty() && out.arcs.is_empty() {
            return Err(if out.images > 0 {
                Refusal::Picture
            } else {
                Refusal::Empty
            });
        }
        // Not before: of a page that is only a scan, that is what has to be said.
        if found.large_picture {
            return Err(Refusal::PictureOnPage);
        }
        out.read_drawn();
        Ok(out)
    }

    /// The same, also when there are no lines on the page: a picture can have texts beside it, and who shows the page shows these.
    /// Here lines and rounds that are drawn as a staircase are smooth (`stairs.rs`), and a line that is drawn as a thin box has its
    /// width. `read` does not do this yet (#303). A picture with too many pixels is no reason to refuse here: it is not unpacked.
    pub fn look(&self, number: usize) -> Result<Page, Refusal> {
        Ok(self.interpret(number, true)?.0)
    }

    fn interpret(&self, number: usize, fine: bool) -> Result<(Page, work::Found), Refusal> {
        let (page, found) = self.checked(number)?;
        let (width, height) = page.render_dimensions();
        let (width, height) = (f64::from(width), f64::from(height));
        let font_missing = Arc::new(AtomicBool::new(false));
        let seen = Arc::clone(&font_missing);
        let mut out = Page::new(width, height, self.has_expressions());
        out.fine = fine;
        let substitutes = out.own_letters.substitutes.clone();
        let usual = InterpreterSettings::default();
        let resolver = Arc::clone(&usual.font_resolver);
        let settings = InterpreterSettings {
            render_content: RenderContent::PAGE,
            warning_sink: Arc::new(move |warning| {
                if matches!(warning, InterpreterWarning::UnsupportedFont) {
                    seen.store(true, Ordering::Relaxed);
                }
            }),
            font_resolver: Arc::new(move |asked| {
                let found = resolver(asked)?;
                substitutes.add(&found.0);
                Some(found)
            }),
            ..usual
        };
        let start = page.initial_transform(true).to_kurbo();
        let area = Rect::new(0.0, 0.0, width, height);
        let cache = InterpreterCache::new();
        let mut context = Context::new(start, area, &cache, self.pdf.xref(), settings);
        interpret_page(page, &mut context, &mut out);
        out.finish();
        (out.comments, out.comments_left) = comments::comments_of(page.raw(), start);
        // Not before: the rules for lines and letters are for the units that the page was drawn in.
        out.enlarge(unit(page).map_or(1.0, f64::from));
        out.font_missing = font_missing.load(Ordering::Relaxed);
        out.damaged = found.damaged;
        if out.too_much {
            return Err(Refusal::TooMuch);
        }
        Ok((out, found))
    }

    /// The same, turned upright when it lies on its side or a little askew, and how it was turned. Views only line up on a
    /// sheet that stands upright, and a sentence is only read from left to right.
    pub fn read_upright(&self, number: usize) -> Result<(Page, Option<Turn>), Refusal> {
        let mut page = self.read(number)?;
        let turn = page.turn();
        if let Some(turn) = turn {
            page.turned(turn);
        }
        Ok((page, turn))
    }

    /// Does a layer of this file go by an expression (`VE`)? hayro 0.10 does not look at it, so
    /// nobody can say then which texts are seen.
    fn has_expressions(&self) -> bool {
        let is_one = |d: &Dict<'_>| {
            d.contains_key(VE) && d.get::<Name<'_>>(TYPE).is_some_and(|t| t.as_ref() == OCMD)
        };
        self.pdf
            .objects()
            .into_iter()
            .any(|o| matches!(o, Object::Dict(d) if is_one(&d)))
    }
}
