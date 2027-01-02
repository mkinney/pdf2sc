//! The sizes that no text gives and the lines show (#201): with "Stop and tell me" the report has all of them in one list, with what the
//! lines say; else they are in the part, each with "?? check this:".
//! Provenance: original code; what is measured, `plugin/src/measured.rs` says.

use crate::answers::long;
use crate::ask::Question;
use crate::part::Why;
use crate::points::ROW;
use crate::sizes::Read;
use crate::thoughts::listed;
use crate::tried::Way;
use pdf2sc_plugin::answers::{ONE_VIEW, has_thickness, missing, thick};
use pdf2sc_plugin::assume::{Taken, is_half};
use pdf2sc_plugin::build::Stop;
use pdf2sc_plugin::file::{File, Kind};
use pdf2sc_plugin::first::largest;
use pdf2sc_plugin::measured::measure;

/// The reason of the importer itself (reasons.txt).
const LINES: &str = "sizes that no text gives, and the lines of the drawing show them";

/// `measure`, also when the thickness is still to come: it is another answer. Then the new sizes stand behind the others.
/// Also whether it is.
fn with_any_thickness(file: &mut File, mm: Option<f64>) -> Result<(Vec<Taken>, bool), Stop> {
    let why = match measure(file, true) {
        Ok(all) => return Ok((all, false)),
        Err(why) => why,
    };
    if why.rule != ONE_VIEW || has_thickness(file) {
        return Err(why);
    }
    let n = file.dimensions.len();
    thick(file, mm.filter(|mm| *mm > 0.0).unwrap_or(largest(file)));
    let mut done = measure(file, true);
    file.dimensions.remove(n);
    if let Ok(all) = &mut done {
        all.iter_mut().for_each(|t| t.size -= 1);
    }
    done.map(|all| (all, true))
}

/// `Ø11 mm`, `R3 mm`, `20 mm` or `118°`.
fn called(file: &File, i: usize) -> String {
    let d = &file.dimensions[i];
    if d.kind == Kind::Angle {
        return format!("{}\u{b0}", d.value.unwrap_or(0.0));
    }
    let factor = file.drawing.unit.map_or(1.0, |u| u.factor());
    let sign = match d.kind {
        Kind::Diameter => "\u{d8}",
        Kind::Radius => "R",
        _ => "",
    };
    format!("{sign}{}", long(d.value.unwrap_or(0.0) * factor, file))
}

/// What the lines make of the missing sizes, a sentence for each kind: all of them when they fit into a row, else how many there are
/// and from where to where they go. The list of all stands behind the rows then.
fn shown(file: &File, new: &[usize]) -> Vec<String> {
    let kinds = [
        (Kind::Length, "length", "lengths"),
        (Kind::Diameter, "diameter", "diameters"),
        (Kind::Radius, "radius", "radii"),
        // Only a drill has these here (assume.rs).
        (Kind::Note, "depth of a drill", "depths of drills"),
        (Kind::Angle, "point of a drill", "points of drills"),
    ];
    let mut out = Vec::new();
    for (kind, one, many) in kinds {
        let its = |i: &usize| file.dimensions[*i].kind == kind;
        let its: Vec<usize> = new.iter().copied().filter(its).collect();
        let value = |i: &usize| file.dimensions[*i].value.unwrap_or(0.0);
        let least = its.iter().min_by(|a, b| value(a).total_cmp(&value(b)));
        let most = its.iter().max_by(|a, b| value(a).total_cmp(&value(b)));
        let (Some(least), Some(most)) = (least, most) else {
            continue;
        };
        let all = listed(its.iter().map(|i| called(file, *i)));
        let named = format!("The lines show the {one} {all}.");
        let row = format!("The lines show the {many} {all}.");
        out.push(match its.len() {
            1 => named,
            _ if row.chars().count() <= ROW => row,
            n => format!(
                "The lines show {n} {many}, from {} to {}.",
                called(file, *least),
                called(file, *most)
            ),
        });
    }
    out
}

/// Puts the measured sizes to the others, or asks. `no_lines`: it is known that the lines do not show them.
pub fn measured(
    mut read: Read,
    thickness: Option<f64>,
    way: Way,
    no_lines: bool,
) -> Result<Read, Why> {
    let lacks = missing(&mut read.file).is_err();
    let all = (lacks && !no_lines).then(|| with_any_thickness(&mut read.file, thickness).ok());
    let Some((new, is_open)) = all.flatten() else {
        return Ok(read);
    };
    if way == Way::Ask {
        let sizes: Vec<usize> = new.iter().map(|t| t.size).collect();
        let all = listed(sizes.iter().map(|i| called(&read.file, *i)));
        let shown = shown(&read.file, &sizes).join(" ");
        let about = match new.len() {
            1 => format!("1 size was not found. {shown}"),
            many => format!("{many} sizes were not found. {shown}"),
        };
        let more = format!("What the lines show, one by one: {all}.");
        // All that is missing is said at once.
        let is_typed = thickness.is_some_and(|mm| mm > 0.0);
        let about = if is_open && !is_typed {
            format!("How thick it is was not found either: type it too. {about}")
        } else {
            about
        };
        return Err(Why {
            about,
            more,
            ..Why::new(LINES)
        });
    }
    read.guesses.steps += usize::from(!new.is_empty());
    let dims = &read.file.dimensions;
    let half = new.iter().filter(|t| is_half(&dims[t.size])).count();
    read.guesses.half += half;
    read.guesses.measured += new.len() - half;
    for t in new {
        let ask = Question::new(t.ask, t.whole);
        read.doubts.entry(t.size).or_default().push(ask);
    }
    Ok(read)
}

#[cfg(test)]
mod tests {
    use super::{called, shown};
    use pdf2sc_plugin::file::{Kind, read};

    #[test]
    fn a_drill_and_its_point_are_said_as_what_they_are() {
        let text = include_str!("../../../format/examples/plate-with-lines.pdf2sc.json");
        let mut file = read(text.as_bytes()).unwrap();
        for (i, kind, value) in [(0, Kind::Note, 20.0), (1, Kind::Angle, 118.0)] {
            (file.dimensions[i].kind, file.dimensions[i].value) = (kind, Some(value));
        }
        assert_eq!(called(&file, 1), "118\u{b0}");
        assert_eq!(
            shown(&file, &[0, 1]),
            [
                "The lines show the depth of a drill 20 mm.",
                "The lines show the point of a drill 118\u{b0}."
            ]
        );
    }
}
