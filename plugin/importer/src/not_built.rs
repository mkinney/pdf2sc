//! The rows about what stands on the sheet and is not in the part (#358): each is one plain sentence that says what to compare. What is
//! known for a sign of the sheet, its frame or a line that is no edge has none.
//! Provenance: original code; the texts are those of `plugin/src/build`.

use crate::points::ROW;
use crate::some_views::LEFT_OUT;
use crate::thoughts::large;
use pdf2sc_plugin::build::left_lines::{AT_VIEW, TURNS, of_the_sheet};

/// What the other views show and a flat plate does not have: a row for each view, and one for their sizes.
fn other_views(text: &str) -> Option<Vec<String>> {
    let (what, all) = text.split_once(": ")?;
    if !what.ends_with("because it was made as one flat plate") {
        return None;
    }
    let row = |one: &str| match one.strip_prefix("the sizes ") {
        Some(size) if !size.contains(", ") => {
            format!("Compare the size {size}: it is not at the plate")
        }
        Some(sizes) => {
            let row = format!("Compare the sizes {sizes}: they are not at the plate");
            let many = sizes.split(", ").count();
            let short = format!("Compare {many} sizes: they are not at the plate");
            if row.chars().count() <= ROW {
                row
            } else {
                short
            }
        }
        None => or_whole(format!("Compare {one}"), one),
    };
    Some(all.split("; ").map(row).collect())
}

/// What the builder did not use, a row for each thing. None for the frame of the sheet and small marks: they are never a part of the
/// shape.
pub fn left(text: &str) -> Vec<String> {
    if of_the_sheet(text) {
        return Vec::new();
    }
    other_views(text).unwrap_or_else(|| vec![one_left(text)])
}

/// "Compare", what stands there and what is asked about it, in one row.
fn compare(what: &str, ask: &str) -> String {
    let short = format!("Compare {what}: {ask}?");
    let whole = format!("Compare {what}: {ask} of the part?");
    if whole.chars().count() <= ROW {
        whole
    } else {
        short
    }
}

/// This row, when a person can read it whole. Else the text as it is.
fn or_whole(row: String, text: &str) -> String {
    if row.chars().count() <= ROW {
        row
    } else {
        large(text)
    }
}

fn one_left(text: &str) -> String {
    let (before, _) = text.split_once(" (").unwrap_or((text, ""));
    let many = |text: &str| !text.starts_with("1 ");
    let ask = |lines: &str| {
        if many(lines) {
            "are they edges"
        } else {
            "is it an edge"
        }
    };
    if let Some((lines, _)) = before.split_once(" in other kinds of lines beside the views") {
        return compare(&format!("{lines} beside the views"), ask(lines));
    }
    // The second one is that of a sheet with one width for everything.
    let words = [
        ", in another width than its edges",
        ", apart from its closed outlines",
    ];
    if let Some((lines, _)) = words.iter().find_map(|w| before.split_once(w)) {
        return format!("Compare {lines}: {}?", ask(lines));
    }
    if let Some((lines, _)) = text.split_once(AT_VIEW) {
        return compare(&format!("{lines}at the edge of a view"), ask(lines));
    }
    // Without a note about such a thread they can be a shape of the part. With "Compare" three digits would have no room.
    if let Some(lines) = before.strip_suffix(TURNS).filter(|_| before != text) {
        return format!("{lines}like turns of a thread: are they edges of the part?");
    }
    if let Some((shapes, _)) = before.split_once(", in line with no view") {
        let shapes = shapes.split(" in ").next().unwrap_or(shapes);
        let ask = if many(shapes) {
            "is one a view"
        } else {
            "is it a view"
        };
        return compare(&format!("{shapes} beside the views"), ask);
    }
    if let Some(view) = text.strip_prefix(LEFT_OUT)
        && let Some((place, _)) = view.split_once(", about ")
    {
        return or_whole(format!("Compare {place}: it was taken for no view"), text);
    }
    if text.starts_with("the note \"") || text.starts_with('"') && text.contains("\" beside ") {
        return or_whole(format!("Compare {text}: it is not used"), text);
    }
    large(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The text is that of the builder (one_plate.rs).
    #[test]
    fn each_view_that_a_plate_does_not_have_is_a_row() {
        let what = "what the other views show, because it was made as one flat plate";
        let view = "view 3 at the right, about 10 mm wide and about 60 mm high";
        let rows = left(&format!("{what}: {view}; the sizes 4 mm"));
        let is = [
            "Compare view 3 at the right, about 10 mm wide and about 60 mm high",
            "Compare the size 4 mm: it is not at the plate",
        ];
        assert_eq!(rows, is);
        let many = ["12.25 mm"; 9].join(", ");
        let rows = left(&format!("{what}: the sizes {many}"));
        assert_eq!(rows, ["Compare 9 sizes: they are not at the plate"]);
    }

    /// The texts are those that the builder makes (over.rs, beside.rs, frame.rs).
    #[test]
    fn lines_that_can_be_edges_are_asked_about() {
        let says = |text: &str| left(text).join(" ");
        let if_so = "if they are edges of a view, this is not the whole part)";
        let beside = format!(
            "7 lines in other kinds of lines beside the views that close nothing and belong to no size ({if_so}"
        );
        assert_eq!(
            says(&beside),
            "Compare 7 lines beside the views: are they edges of the part?"
        );
        let inside = "1 line inside of the front view, in another width than its edges (if it is an edge, this is not the whole part)";
        assert_eq!(
            says(inside),
            "Compare 1 line inside of the front view: is it an edge?"
        );
        let one_width = "2 lines inside of the front view, apart from its closed outlines (if they are edges, this is not the whole part)";
        assert_eq!(
            says(one_width),
            "Compare 2 lines inside of the front view: are they edges?"
        );
        let shape = "1 closed shape in another kind of line, in line with no view, such as the frame of the sheet (if one is a view of the part, this is not the whole part)";
        assert_eq!(
            says(shape),
            "Compare 1 closed shape beside the views: is it a view of the part?"
        );
        assert_eq!(
            says("the note \"2 X 45°\""),
            "Compare the note \"2 X 45°\": it is not used"
        );
    }

    /// What is known for something else has no row, and each row can be read whole.
    #[test]
    fn a_known_line_has_no_row_and_a_long_question_is_short() {
        let known = "2 lines inside of the front view, that are no edges, such as a leader, a middle line or the hatching of a section";
        assert!(left(known).is_empty());
        let at_view = format!("3 lines {AT_VIEW}");
        let is = "Compare 3 lines at the edge of a view: are they edges of the part?";
        assert_eq!(left(&at_view), [is]);
        let long = "40 lines inside of the view from the right, in another width than its edges (if they are edges, this is not the whole part)";
        let is = "Compare 40 lines inside of the view from the right: are they edges?";
        assert_eq!(left(long), [is]);
        let gone =
            format!("{LEFT_OUT}view 2 in the lower left, about 10 mm wide and about 5 mm high");
        let is = "Compare view 2 in the lower left: it was taken for no view";
        assert_eq!(left(&gone), [is]);
    }
}
