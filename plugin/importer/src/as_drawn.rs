//! What the lines of the sheet show about its views before a size is used: enlarged details, broken views, gaps in the edges of a
//! view, and views a little out of line. The rows that say so.
//! Provenance: original code; moved out of sizes.rs.

use pdf2sc_plugin::build::broken::close_up;
use pdf2sc_plugin::build::enlarged::set_back;
use pdf2sc_plugin::build::gaps_closed;
use pdf2sc_plugin::file::File;

use crate::part::Why;
use crate::sheet::About;
use crate::sizes::Read;
use crate::tried::{BUILD, Doubt};

/// The row about views that were set in line.
pub const OUT_OF_LINE: &str = "Assumed: a view a little out of line belongs to the others";

/// The same with what stands behind it. It is said with a part and without one.
pub fn out_of_line(moved: &[String]) -> [String; 2] {
    let more = "Look whether it shows the same part: if not, the part is wrong, or the reason why there is none.";
    [OUT_OF_LINE.into(), format!("{}. {more}", moved.join(". "))]
}

/// The row about a view whose edges had a gap. That is a guess: they could be two views.
pub const GAP: &str = "Assumed: a view with a gap in its edges is one view";

/// The same when nothing may be guessed: the gap stays, and is a question.
pub const OPEN: &str = "A view has a gap in its edges. Is it one view?";
/// The reason of the importer itself (reasons.txt).
pub const GAP_ALONE: &str = "a view with a gap in its edges, and nothing may be guessed";

/// Where the gaps are, and the same file with each of them closed. None when there are none.
fn closed(file: &File) -> Option<(String, File)> {
    let mut file = file.clone();
    let told = gaps_closed(&mut file);
    (!told.is_empty()).then(|| (told.join(". "), file))
}

/// Why there is no part when nothing may be guessed: a closed gap is a guess. When the gap alone is what stops the part, that is the
/// reason. `is_part`: whether these sizes make one.
pub fn or_a_gap(read: &Read, why: Why, is_part: &dyn Fn(Read) -> bool) -> Why {
    let Some((told, file)) = closed(&read.file) else {
        return why;
    };
    let read = Read {
        file,
        ..read.clone()
    };
    if !is_part(read) {
        return why;
    }
    Why {
        more: format!("{told}. With \"{BUILD}\" you get the part, and a row says what to look at."),
        ..Why::new(GAP_ALONE)
    }
}

/// Puts enlarged details back to their place, and the pieces that are not drawn into broken views, and closes the gaps
/// in the edges of a view, when that may be guessed. The rows about it.
pub fn as_drawn(file: &mut File, doubt: Doubt) -> Vec<About> {
    let row = |row: &str, all: Vec<String>, more: &str| {
        (!all.is_empty()).then(|| [row.into(), format!("{}. {more}", all.join(". "))])
    };
    let details = row(
        "The view in a circle was taken as an enlarged detail",
        set_back(file),
        "Its sizes count at that place, and it is no view of its own.",
    );
    let broken = row(
        "A view with a break in it was taken as one view",
        close_up(file),
        "The length of the part is from the sizes that run across the break.",
    );
    let gaps = match (closed(file), doubt) {
        (Some((told, closed)), Doubt::Build) => {
            *file = closed;
            let more = "Compare it with the drawing: if they are two views, the part is wrong, or the reason why there is none.";
            Some(About::assumed([GAP.into(), format!("{told}. {more}")]))
        }
        (Some((told, _)), Doubt::Stop) => {
            let more = format!("It was left open. With \"{BUILD}\" it is closed.");
            Some(About::fact([OPEN.into(), format!("{told}. {more}")]))
        }
        (None, _) => None,
    };
    let rows = details.into_iter().chain(broken).map(About::assumed);
    rows.chain(gaps).collect()
}
