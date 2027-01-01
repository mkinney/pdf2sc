//! One part or several (#360): what the importer knows of the sheet besides its lines, and the mark on a part whose views may be those of
//! two. Decision: docs/decisions/360-one-or-several.md.
//! Provenance: original code; the witnesses and their weights are those of `plugin/src/build/together.rs`.

use pdf2sc_plugin::build::together::{Signs, Together};
use pdf2sc_plugin::file::File;
use pdf2sc_reader::Page;
use pdf2sc_reader::sizes::{Sizes, are_several};

/// The row about a part that was built all the same.
pub const ROW: &str = "Assumed: all views are of one part";

/// Shares of the page: a smaller picture is a logo, and a larger one the ground of the sheet.
const PICTURE: [f64; 2] = [0.01, 0.5];

/// How many shaded pictures of a part are on the page.
fn pictures(page: &Page) -> usize {
    if page.scanned {
        return page.images;
    }
    let all = page.width * page.height;
    let share = |b: &&[f64; 4]| (b[2] - b[0]) * (b[3] - b[1]) / all;
    let boxes = page.picture_boxes.0.iter();
    boxes
        .filter(|b| (PICTURE[0]..PICTURE[1]).contains(&share(b)))
        .count()
}

/// Puts what the sheet says into the file. The row is there when views stand in line and as much speaks against one part.
pub fn look(file: &mut File, page: &Page, sizes: &Sizes) -> Option<[String; 2]> {
    let all: Vec<String> = sizes.assembly.iter().map(ToString::to_string).collect();
    let all = (!all.is_empty()).then(|| all.join("; "));
    let (several, one_sign) = if are_several(&sizes.assembly) {
        (all, None)
    } else {
        (None, all)
    };
    file.how_many = Signs {
        pictures: pictures(page),
        several,
        one_sign,
    };
    weighed(file)
}

/// The same for a file from the web page, which has only its lines and sizes to go by.
pub fn weighed(file: &File) -> Option<[String; 2]> {
    let together = Together::of(file)?;
    let why = together.against()?;
    let more = format!(
        "Why this is not sure: {why}. If they are of two parts, this part is wrong. What was weighed: {}.",
        together.told()
    );
    Some([ROW.into(), more])
}
