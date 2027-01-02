//! What a person opens: a PDF, of which the first page is read, or a picture. After that both are the same to the importer.
//! Provenance: original code.

use pdf2sc_reader::picture::Painted;
use pdf2sc_reader::scan::{Format, Shot, format_of};
use pdf2sc_reader::{Drawing, Page, Refusal, Turn};
use std::rc::Rc;

pub struct Seen {
    pub page: Page,
    pub painted: Option<Rc<Painted>>,
    pub pages: usize,
    /// As docs/format.md names it.
    pub kind: &'static str,
}

/// Which drawing it is.
pub struct Source<'a> {
    pub name: &'a str,
    pub sha256: &'a str,
    /// How many pages the file has. The first one is read.
    pub pages: usize,
    /// "pdf", or what kind of picture it is.
    pub kind: &'static str,
}

/// The ends of names of picture files that SolidCraft hands over (plugin.json).
const PICTURES: [&str; 4] = [".png", ".jpg", ".jpeg", ".webp"];

fn is_named_as_picture(name: &str) -> bool {
    let name = name.to_lowercase();
    PICTURES.iter().any(|end| name.ends_with(end))
}

fn kind_of(format: Format) -> &'static str {
    match format {
        Format::Png => "png",
        Format::Jpeg => "jpeg",
        Format::Webp => "webp",
    }
}

/// What a file is stands in its first bytes. Only when they say nothing its name tells which sentence helps. A PDF comes with its
/// drawing, which can be read once more.
pub fn seen(bytes: Vec<u8>, name: &str) -> Result<(Seen, Option<Drawing>), Refusal> {
    if let Some(format) = format_of(&bytes) {
        let shot = Shot::open(&bytes)?;
        drop(bytes);
        let page = shot.read()?;
        let seen = Seen {
            painted: shot.paint().map(Rc::new),
            page,
            pages: 1,
            kind: kind_of(format),
        };
        return Ok((seen, None));
    }
    if is_named_as_picture(name) {
        return Err(Refusal::BadPicture);
    }
    let drawing = Drawing::open(bytes)?;
    let seen = of_pdf(&drawing, drawing.read_upright(0)?)?;
    Ok((seen, Some(drawing)))
}

fn of_pdf(drawing: &Drawing, (page, turn): (Page, Option<Turn>)) -> Result<Seen, Refusal> {
    Ok(Seen {
        painted: drawing.paint_turned(0, turn)?.map(Rc::new),
        page,
        pages: drawing.pages(),
        kind: "pdf",
    })
}

/// A picture once more, as it was read. Its file is not kept for that: it can be large, and the reader needs the room.
pub struct Again(Seen);

impl Again {
    pub fn of(seen: &Seen) -> Option<Self> {
        Some(Again(Seen {
            page: seen.page.copy_of_picture()?,
            painted: seen.painted.clone(),
            ..*seen
        }))
    }

    /// Without the colors (by_color.rs in the reader). None when it has none.
    pub fn without_colors(&self) -> Option<Seen> {
        Some(Seen {
            page: self.0.page.colorless()?,
            painted: self.0.painted.clone(),
            ..self.0
        })
    }

    /// With all but its views in the pen of the sizes, and how many lines that were (reader/src/views_alone.rs). None when there are none.
    pub fn alone(mut self) -> Option<(Seen, usize)> {
        let taken = self.0.page.views_alone();
        (taken > 0).then_some((self.0, taken))
    }
}

/// The same page once more, each stroke of its dashed lines as the line that it is in the file.
pub fn strokes_apart(drawing: &Drawing) -> Result<Seen, Refusal> {
    let (mut page, turn) = drawing.read_upright(0)?;
    page.strokes_apart = true;
    of_pdf(drawing, (page, turn))
}

/// The same page once more, with the lines of its sizes told from the edges by their arrows, and how many they are (one_pen.rs).
/// None when there are none. `apart`: the strokes too, as above.
pub fn by_one_pen(drawing: &Drawing, apart: bool) -> Result<Option<(Seen, usize)>, Refusal> {
    let (mut page, turn) = drawing.read_upright(0)?;
    page.strokes_apart = apart;
    let taken = page.thin_by_one_pen();
    if taken == 0 {
        return Ok(None);
    }
    Ok(Some((of_pdf(drawing, (page, turn))?, taken)))
}
