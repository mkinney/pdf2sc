//! What a person has to know of the dimensions in the sketches of a sheet without a part (#359), and how to go on with them.
//! The importer says it in its report and the page before it saves, with the same words.
//! Provenance: original code; which size drives a sketch is decided in held.rs beside it.

use super::sized::Told;
use crate::measure::tidy;
use serde_json::Value;

/// So many sizes that do not fit get a row of their own.
const EACH: usize = 6;

/// A size as it stands in Parameters, with its unit. `names`: how each size of the file is called there.
pub fn as_written(names: &[Option<String>], params: &[Value], size: usize) -> String {
    let name = names.get(size).and_then(Option::as_deref);
    let its = |p: &&Value| name.is_some() && p["name"].as_str() == name;
    let its = params.iter().find(its).and_then(|p| p["expr"].as_str());
    its.unwrap_or_default().to_string()
}

fn views(all: &[usize]) -> String {
    let all: Vec<String> = all.iter().map(|n| format!("view {n}")).collect();
    all.join(", ")
}

/// One row for all places that stay because no size holds them, in views that move and in views without a dimension: the report is short,
/// and what stands behind the row has the list.
fn unsized_places(told: &Told) -> Option<[String; 2]> {
    let fixed = "When you change a size, the rest of the outline moves, and what no size holds does not. In the sketch such a point is fixed: give it a dimension, and take the fixing away.";
    let by_hand = |all: &str| {
        let more = match told.drives {
            0 => "",
            _ => {
                " When a change of a size moves another view, the two no longer agree: change this one by hand too."
            }
        };
        format!("No size of the drawing is a dimension in {all}.{more}")
    };
    let (row, more) = match (told.loose.as_slice(), told.bare.as_slice()) {
        ([], []) => return None,
        ([(view, 1)], []) => (
            format!("1 place of view {view} has no size: it stays as it is drawn"),
            fixed.into(),
        ),
        ([(view, n)], []) => (
            format!("{n} places of view {view} have no size: they stay as they are drawn"),
            fixed.into(),
        ),
        ([], [one]) => (
            format!("View {one} has no dimension: it stays when a size is changed"),
            by_hand(&views(&[*one])),
        ),
        ([], all) => (
            format!(
                "{} views have no dimension: they stay when a size is changed",
                all.len()
            ),
            by_hand(&views(all)),
        ),
        (loose, bare) => {
            let some = |(view, n): &(usize, usize)| match n {
                1 => format!("1 place of view {view}"),
                n => format!("{n} places of view {view}"),
            };
            let all = bare.iter().map(|view| format!("all of view {view}"));
            let list: Vec<String> = loose.iter().map(some).chain(all).collect();
            let mut more = format!("They are {}. {fixed}", list.join(", "));
            if !bare.is_empty() {
                more = format!("{more} {}", by_hand(&views(bare)));
            }
            let row = format!(
                "{} views have places without a size: they stay as they are drawn",
                list.len()
            );
            (row, more)
        }
    };
    Some([row, more])
}

/// What does not move or does not agree. `size`: how a size is written, by its number in the file. `inch`: the unit of the drawing.
/// Each row, and what stands behind it.
pub fn rows(told: &Told, size: &dyn Fn(usize) -> String, inch: bool) -> Vec<[String; 2]> {
    let mut out = Vec::new();
    let listed = |all: &[usize]| all.iter().map(|i| size(*i)).collect::<Vec<_>>().join(", ");
    let more = "The number does not agree with the lines of the drawing or with the other sizes. The sketch keeps its shape, and there this dimension only measures: correct the size that is wrong.";
    let by_others = "The other sizes of this view give another number, and the sketch stays as it is drawn: correct the size that is wrong.";
    for off in told.off.iter().take(EACH) {
        let now = match (off.is_angle, inch) {
            (true, _) => format!("{} deg", tidy(off.now, 2)),
            (false, true) => format!("{} in", tidy(off.now / 25.4, 3)),
            (false, false) => format!("{} mm", tidy(off.now, 2)),
        };
        let size = size(off.size);
        out.push(if off.by_others {
            let row = format!("Check {size}: the other sizes say {now}");
            [row, by_others.into()]
        } else {
            let row = format!("Check {size}: the sketch has {now} there");
            [row, more.into()]
        });
    }
    if let Some(rest) = told.off.get(EACH..).filter(|rest| !rest.is_empty()) {
        let rest: Vec<usize> = rest.iter().map(|o| o.size).collect();
        let row = format!("Check {} more sizes: they do not agree", rest.len());
        out.push([row, format!("They are {}. {more}", listed(&rest))]);
    }
    if !told.unknown.is_empty() {
        let row = match told.unknown.as_slice() {
            [one] => format!("Check {}: it was not compared with the others", size(*one)),
            all => format!("Check {} sizes: they were not compared", all.len()),
        };
        let more = format!(
            "It would take too much work to see whether the sizes of such a full drawing agree with each other. They only measure: {}.",
            listed(&told.unknown)
        );
        out.push([row, more]);
    }
    match told.follow.as_slice() {
        [] => {}
        [one] => out.push([
            format!("A change of {} moves nothing: the others say it", size(*one)),
            "It follows from the other sizes and the lines of its view, so in the sketch it only measures.".into(),
        ]),
        all => out.push([
            format!("A change of {} sizes moves nothing: the others say them", all.len()),
            format!("They follow from the other sizes and the lines of their view, so in the sketch they only measure: {}.", listed(all)),
        ]),
    }
    if !told.still.is_empty() {
        let row = match told.still.as_slice() {
            [one] => {
                format!("View {one} stays as it is drawn: a change of a size does not move it")
            }
            all => format!(
                "{} views stay as they are drawn: a change of a size moves none",
                all.len()
            ),
        };
        let its = match told.idle.as_slice() {
            [] => String::new(),
            all => format!(" These sizes only measure there: {}.", listed(all)),
        };
        let more = format!(
            "In {} there are too many places and lines to work out what follows a size, or the sizes do not fit together, or they say nothing that the lines do not.{its} In the sketch each point is fixed.",
            views(&told.still)
        );
        out.push([row, more]);
    }
    out.extend(unsized_places(told));
    if !told.without.is_empty() {
        let row = match told.without.as_slice() {
            [one] => format!(
                "{} is only in Parameters: it has no place in a sketch",
                size(*one)
            ),
            all => format!(
                "{} sizes are only in Parameters, and in no sketch",
                all.len()
            ),
        };
        let more = format!(
            "It has no marks on the drawing, or the two places that it measures were not found, or it does not fit the scale of its view: {}.",
            listed(&told.without)
        );
        out.push([row, more]);
    }
    out
}

/// What the page says above the rows. That a size moves the outline is said only when one does.
pub fn above(told: &Told) -> &'static str {
    match told.drives {
        0 => "In the sketches, a change of a size moves nothing:",
        _ => "In the sketches, a size that you change moves the outline, but not everywhere:",
    }
}

/// How to go on in SolidCraft, when a sketch has a dimension. That the outline follows is said only when a size moves one.
pub fn go_on(told: &Told) -> Option<[String; 2]> {
    let all_move = rows(told, &|_| String::new(), false).is_empty();
    let more = match (told.drives, all_move) {
        (0, _) => {
            "To make a part, choose Extrude and the outline. Its dimensions only measure: a change of a size in Parameters does not move it."
        }
        (_, true) => {
            "Its dimensions are the sizes in Parameters. Change a size there, and the outline follows. To make a part, choose Extrude and the outline."
        }
        (_, false) => {
            "Its dimensions are the sizes in Parameters. Change a size there, and the outline follows, but for what the rows here say. To make a part, choose Extrude and the outline."
        }
    };
    let row = "Or extrude the sketch: it has the dimensions of the drawing";
    (told.there > 0).then(|| [row.into(), more.into()])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sketches::Off;

    /// So many signs of a row are seen in SolidCraft (plugin/importer/src/points.rs).
    const ROW: usize = 68;

    #[test]
    fn each_row_can_be_read_whole() {
        let size = |i: usize| ["1234.56 mm", "\u{d8}123.456 in"][i % 2].to_string();
        let off = |i| Off {
            size: i,
            is_angle: i == 3,
            now: 1234.5678,
            by_others: i == 1,
        };
        let told = Told {
            there: 20,
            drives: 5,
            off: (0..9).map(off).collect(),
            follow: vec![1],
            still: vec![12],
            unknown: vec![1],
            idle: vec![1, 2],
            bare: vec![14],
            without: vec![1],
            loose: vec![(12, 1), (13, 99)],
        };
        let all = rows(&told, &size, true);
        // However many views stay, they take one row: a report is short.
        assert_eq!(all.len(), 6 + 1 + 1 + 1 + 1 + 1 + 1);
        let stay = all.iter().find(|r| r[0].starts_with("3 views have places"));
        let list = "1 place of view 12, 99 places of view 13, all of view 14.";
        assert!(stay.is_some_and(|r| r[1].contains(list)), "{all:?}");
        assert!(all[0][0].contains("the sketch has 48.605 in there"));
        assert!(all[3][0].contains("1234.57 deg"), "{}", all[3][0]);
        assert!(all[1][0].ends_with(": the other sizes say 48.605 in"));
        let more = Told {
            unknown: (0..99).collect(),
            follow: (0..99).collect(),
            still: (0..99).collect(),
            bare: (0..99).collect(),
            without: (0..99).collect(),
            ..Told::default()
        };
        for [row, _] in all.iter().chain(&rows(&more, &size, true)) {
            assert!(row.chars().count() <= ROW, "{row}");
        }
        assert!(rows(&Told::default(), &size, false).is_empty());
        assert!(go_on(&Told::default()).is_none());
    }

    /// With every row that there is.
    #[test]
    fn where_no_size_drives_no_text_says_that_one_moves_something() {
        let told = Told {
            there: 9,
            off: vec![Off {
                size: 0,
                is_angle: false,
                now: 1.0,
                by_others: true,
            }],
            unknown: vec![1],
            still: vec![1],
            idle: vec![2, 3],
            bare: vec![2, 3],
            without: vec![4],
            ..Told::default()
        };
        let all = rows(&told, &|i| format!("{i} mm"), false);
        let all = all.into_iter().chain(go_on(&told)).flatten();
        let all: Vec<String> = all.chain([above(&told).to_string()]).collect();
        let wrong = [
            "outline follows",
            "moves the",
            "outline moves",
            "moves another",
            "Change one",
        ];
        for wrong in wrong {
            assert!(!all.iter().any(|t| t.contains(wrong)), "{wrong}: {all:?}");
        }
    }
}
