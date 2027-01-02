//! What may be missing or wrong because of the file itself, whatever it shows: one row for the person, and what stands behind it.
//! Provenance: original code.

use pdf2sc_reader::Page;

/// The code of the row that says that the sizes were read from drawn letters.
pub const FROM_DRAWN: &str = "from_drawn";

/// The code, the row and the rest of each doubt.
pub fn about(page: &Page) -> Vec<[&'static str; 3]> {
    let mut out = Vec::new();
    if page.font_missing {
        out.push([
            "font",
            "Some signs may be missing: compare the numbers with the PDF",
            "A font of this PDF could not be read.",
        ]);
    }
    if page.scanned {
        out.push([
            "scanned",
            "Check each size: they were read from a picture",
            "A picture has no texts and no lines that a program can take over. The letters, lines and arrows were recognized, and one of them can be wrong or missing. A small hole, step, notch or cut corner can look like a part of a line, an arrow or dust there, and then it can be lost without a row, mostly on a picture all in black. Compare each small shape with the part. A PDF from the CAD program is read more surely.",
        ]);
    }
    if page.drawn_letters.is_some() {
        out.push([
            FROM_DRAWN,
            "Check each size: they were read from drawn letters",
            "The numbers in this PDF are shapes, not text. Each one was recognized by its form, and one of them can be wrong or missing. The lines, arrows and circles are those of the file. A PDF whose texts stayed text is read more surely.",
        ]);
    }
    if page.damaged {
        out.push([
            "damaged",
            "Lines or numbers may be missing: compare with the PDF",
            "The PDF is damaged at one place, or a piece of it is missing, and what is drawn there or after it could not be read.",
        ]);
    }
    if page.unsure > 0 {
        out.push([
            "unsure",
            "Some lines may not be on the drawing: compare with the picture",
            "The PDF may hide them, or gives them no place on the sheet.",
        ]);
    }
    out
}
