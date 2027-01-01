//! What the sheet says beside its sizes and is only left out as text: notes, marks, the title block. One row of the report for all.
//! And whether one of them asks for a shape that the part does not have.
//! Provenance: original code; which words are about the shape, `reader/src/sizes/speaks.rs` says.

use crate::brief::brief;
use crate::thick::has_a_number;
use pdf2sc_plugin::short;
use pdf2sc_reader::sizes::{
    Aside, IN_TABLE, Topic, asks_for_shape, asks_in_title, speaks_of_shape,
};

/// Letters of that row: a small window shows them too.
const SHORT: usize = 60;
/// Letters of the texts behind their row: with the words around them they stay under those of one row (points.rs).
const TEXTS: usize = 700;
/// Letters of one of them there.
const ONE: usize = 120;

/// In a title block FORM and BLANK are labels.
fn asks(topic: Topic, text: &str) -> bool {
    match topic {
        Topic::TitleBlock => asks_in_title(text),
        _ => asks_for_shape(text),
    }
}

/// What is named first: a text about the shape, then one that can be.
fn turn(topic: Topic, text: &str) -> u8 {
    match text {
        t if speaks_of_shape(t) || asks(topic, t) => 0,
        t if has_a_number(t) => 1,
        _ => 2,
    }
}

/// Whether a text of the sheet asks for a hole or another shape, and the part does not have it. `left`: the texts at the sizes that the
/// builder left out, whole: the rows about them are cut, and in quotes that an inch sign would end.
/// `noted`: the note that it went by.
pub fn asks_for_more(asides: &[Aside], left: &[String], noted: Option<&str>) -> bool {
    let is_text = |a: &&Aside| matches!(a.topic, Topic::Notes | Topic::TitleBlock | Topic::Marks);
    let loose = asides.iter().filter(is_text).flat_map(|a| {
        let counts = |e: &&[String; 2]| a.topic != Topic::Marks || e[1] == IN_TABLE;
        let texts = a.each.iter().filter(counts);
        texts.map(|e| (a.topic, e[0].as_str()))
    });
    let mut loose = loose.filter(|(_, t)| noted != Some(t));
    // The note "M6", or "CSK" beside a hole.
    loose.any(|(topic, t)| asks(topic, t)) || left.iter().any(|t| asks_for_shape(t))
}

/// The notes, the marks and the texts of the title block that are in no size: one row for all, and all of them behind it. The row says
/// how many can be about the shape, and these come first. When none has a word about it, those with a number do.
pub fn only_texts(asides: &[Aside]) -> Option<[String; 2]> {
    let of = |topic: Topic| asides.iter().filter(move |a| a.topic == topic);
    let mut all: Vec<(&str, String, u8)> = Vec::new();
    for (topic, place) in [
        (Topic::Notes, ""),
        (Topic::TitleBlock, " in the title block"),
        (Topic::Marks, ""),
        (Topic::Works, ""),
    ] {
        for [text, why] in of(topic).flat_map(|a| &a.each) {
            let why = match topic {
                Topic::Marks | Topic::Works => format!(" {why}"),
                _ => place.into(),
            };
            all.push((
                text,
                format!("\"{}\"{why}", brief(text, ONE)),
                turn(topic, text),
            ));
        }
    }
    all.sort_by_key(|its| its.2);
    let (one, ..) = all.first()?;
    let many = |its: u8| all.iter().filter(|t| t.2 == its).count();
    let (of_the_shape, numbers) = (many(0), many(1));
    let (row, bare) = match (all.len(), of_the_shape) {
        (1, _) => (
            format!("Not in the part: the text \"{one}\""),
            "Not in the part: 1 text of the sheet. See Details".into(),
        ),
        (n, 0) if numbers == 1 => {
            let others = if n == 2 { "text" } else { "texts" };
            (
                format!("Not in the part: \"{one}\" and {} other {others}", n - 1),
                format!("Not in the part: {n} texts, 1 with a number: look at it"),
            )
        }
        (n, 0) if numbers > 1 => {
            let row = format!("Not in the part: {n} texts, {numbers} with a number: look at them");
            (row.clone(), row)
        }
        (n, 0) => (
            format!("Not in the part: {n} texts, such as \"{one}\""),
            format!("Not in the part: {n} texts of the sheet. See Details"),
        ),
        (2, 1) => (
            format!("Not in the part: \"{one}\" and 1 other text"),
            "Not in the part: 2 texts, 1 can be about its shape".into(),
        ),
        (n, 1) => (
            format!("Not in the part: \"{one}\" and {} other texts", n - 1),
            format!("Not in the part: {n} texts, 1 can be about its shape"),
        ),
        (n, some) => {
            let row = format!("Not in the part: {n} texts, {some} can be about its shape");
            (row.clone(), row)
        }
    };
    let row = if row.chars().count() <= SHORT {
        row
    } else {
        bare
    };
    let more = match all.len() {
        1 => "Nothing was made from it. If it is about the shape, change the part.",
        _ => "Nothing was made from them. If one is about the shape, change the part.",
    };
    Some([row, format!("{}. {more}", listed(&all))])
}

/// The texts, as many as one row of the report has room for behind it, and how many more there are.
fn listed(all: &[(&str, String, u8)]) -> String {
    let mut out = String::new();
    for (i, (_, text, _)) in all.iter().enumerate() {
        let text = short(text, TEXTS);
        if out.chars().count() + text.chars().count() > TEXTS {
            return format!("{out}, and {} more on the sheet", all.len() - i);
        }
        if i > 0 {
            out += ", ";
        }
        out += &text;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texts_are_one_row_that_says_when_one_is_about_the_shape() {
        let row = |texts: &[&str]| {
            let each = texts.iter().map(|t| [t.to_string(), String::new()]);
            let aside = Aside {
                topic: Topic::Notes,
                text: String::new(),
                each: each.collect(),
            };
            only_texts(&[aside]).expect("a row")
        };
        let no_part = "EXAMPLE, NO REAL PART";
        let [one, behind] = row(&[no_part]);
        assert_eq!(one, format!("Not in the part: the text \"{no_part}\""));
        assert!(behind.contains("Nothing was made from it."), "{behind}");
        for (texts, is) in [
            (
                vec!["PAINT", "GRAY"],
                "Not in the part: 2 texts, such as \"PAINT\"",
            ),
            (
                vec!["PAINT", "DRILL 4X"],
                "Not in the part: \"DRILL 4X\" and 1 other text",
            ),
            (
                vec!["PAINT", "DRILL 4X", "2 HOLES"],
                "Not in the part: 3 texts, 2 can be about its shape",
            ),
            (
                vec!["PAINT", "DRILL 4 HOLES, EVENLY SPACED, BEFORE BENDING"],
                "Not in the part: 2 texts, 1 can be about its shape",
            ),
            // One that is about the shape is never behind a harmless one, and one with a number neither.
            (
                vec!["PAINT GRAY", "KEYWAY 5 WIDE"],
                "Not in the part: \"KEYWAY 5 WIDE\" and 1 other text",
            ),
            (
                vec!["PAINT GRAY", "M6"],
                "Not in the part: \"M6\" and 1 other text",
            ),
            (
                vec!["1. PAINT GRAY", "FLANGE 5 X 3"],
                "Not in the part: \"FLANGE 5 X 3\" and 1 other text",
            ),
            (
                vec!["1. PAINT GRAY", "FLANGE 5 X 3", "LIP 2"],
                "Not in the part: 3 texts, 2 with a number: look at them",
            ),
        ] {
            assert_eq!(row(&texts)[0], is);
        }
        assert!(only_texts(&[]).is_none());
    }
}
