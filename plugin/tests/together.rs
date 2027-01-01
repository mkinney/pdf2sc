//! One part with several views, or several parts (#360)? All sheets are made up, 4 points for a mm. Original code.

mod common;

use common::sheet::{Drawing, L, across, box_of, down};
use pdf2sc_plugin::build::together::{Answer, Signs, Together};
use pdf2sc_plugin::file::{File, read};
use std::f64::consts::TAU;

fn file(sheet: &Drawing) -> File {
    read(sheet.file().to_string().as_bytes()).ok().unwrap()
}

fn seen(sheet: &Drawing) -> Together {
    Together::of(&file(sheet)).unwrap()
}

fn with_signs(sheet: &Drawing, pictures: usize, several: Option<&str>) -> Together {
    let mut file = file(sheet);
    file.how_many = Signs {
        pictures,
        several: several.map(String::from),
        one_sign: None,
    };
    Together::of(&file).unwrap()
}

fn hole(x: f64, y: f64) -> [f64; 5] {
    [x, y, 20.0, 0.0, TAU]
}

/// The two hidden walls of a hole with its middle at `x`, in a view between these heights.
fn walls(x: f64, y0: f64, y1: f64) -> [L; 2] {
    [[x - 20.0, y0, x - 20.0, y1], [x + 20.0, y0, x + 20.0, y1]]
}

/// A plate of 100 x 60 x 20 with a hole off its middle. `below`: the view from above stands below the front view.
fn plate(below: bool) -> Drawing {
    let edge = if below { 380.0 } else { 0.0 };
    let views = [
        box_of(100.0, 100.0, 500.0, 340.0),
        box_of(100.0, edge, 500.0, edge + 80.0),
        box_of(560.0, 100.0, 640.0, 340.0),
    ];
    let across_the_side = [[560.0, 140.0, 640.0, 140.0], [560.0, 180.0, 640.0, 180.0]];
    Drawing {
        solid: views.concat(),
        arcs: vec![hole(180.0, 160.0)],
        dashed: [&walls(180.0, edge, edge + 80.0)[..], &across_the_side].concat(),
        sizes: vec![
            across(100.0, 100.0, 500.0, 360.0),
            down(60.0, 100.0, 340.0, 60.0),
            across(20.0, 560.0, 640.0, 360.0),
        ],
        ..Drawing::new()
    }
}

/// Two different plates of one width, one above the other: the trap for "they are in line".
fn two_plates(width_at_both: bool) -> Drawing {
    let views = [
        box_of(100.0, 100.0, 500.0, 340.0),
        box_of(100.0, 460.0, 500.0, 620.0),
    ];
    let mut sizes = vec![
        across(100.0, 100.0, 500.0, 80.0),
        down(60.0, 100.0, 340.0, 60.0),
        down(40.0, 460.0, 620.0, 60.0),
    ];
    if width_at_both {
        sizes.push(across(100.0, 100.0, 500.0, 640.0));
    }
    Drawing {
        solid: views.concat(),
        arcs: vec![hole(180.0, 160.0), hole(360.0, 540.0)],
        sizes,
        ..Drawing::new()
    }
}

#[test]
fn three_views_are_one_part_in_both_projections() {
    for below in [false, true] {
        let all = seen(&plate(below));
        assert_eq!(all.answer, Answer::One, "{}", all.told());
        assert_eq!(all.parts, [vec![0, 1, 2]]);
        assert_eq!(all.links.len(), 2);
        assert!(all.against().is_none());
        let told = all.told();
        assert!(told.contains("go on between"), "{told}");
        assert!(told.contains("is as deep as view"), "{told}");
        assert!(told.contains("shows (+2)"), "{told}");
    }
}

#[test]
fn two_different_plates_of_one_width_are_two_parts() {
    let all = seen(&two_plates(true));
    assert_eq!(
        all.answer,
        Answer::Several,
        "{}: {}",
        all.reason,
        all.told()
    );
    assert_eq!(all.parts, [vec![0], vec![1]]);
    assert!(all.against().is_some(), "a part from both is marked");
    let told = all.told();
    assert!(
        told.contains("begin and end at the same places (+3)"),
        "{told}"
    );
    assert!(
        told.contains("goes on from one into the other (-3)"),
        "{told}"
    );
}

/// The height of the second plate stands between the two, nearer to the first, and their holes are equally high by chance.
#[test]
fn a_height_between_two_plates_is_not_a_second_one_of_the_first() {
    let sheet = Drawing {
        solid: [
            box_of(100.0, 100.0, 380.0, 260.0),
            box_of(520.0, 100.0, 700.0, 260.0),
        ]
        .concat(),
        arcs: vec![hole(180.0, 204.0), hole(640.0, 204.0)],
        sizes: vec![
            across(70.0, 100.0, 380.0, 300.0),
            across(45.0, 520.0, 700.0, 300.0),
            down(40.0, 100.0, 260.0, 60.0),
            down(40.0, 100.0, 260.0, 440.0),
        ],
        ..Drawing::new()
    };
    let all = seen(&sheet);
    assert_eq!(all.answer, Answer::NotSure, "{}", all.told());
    assert!(
        all.told().contains("each have the length"),
        "{}",
        all.told()
    );
    assert!(all.against().is_some(), "a part from them is marked");
}

#[test]
fn when_as_much_speaks_for_one_part_as_against_it_nobody_is_sure() {
    let all = seen(&two_plates(false));
    assert_eq!(all.answer, Answer::NotSure, "{}", all.told());
    assert!(all.reason.contains("views 1 and 2"), "{}", all.reason);
    assert!(all.against().is_some());
}

/// Two blocks of one height, each from the front and from the side. The side of the first has no height of its own and joins both.
#[test]
fn two_blocks_in_one_row_are_not_one_part_by_the_view_between_them() {
    let wide = [
        (100.0, 340.0, 60.0),
        (440.0, 520.0, 20.0),
        (660.0, 840.0, 45.0),
        (940.0, 1060.0, 30.0),
    ];
    let mut sheet = Drawing {
        sizes: vec![
            down(40.0, 100.0, 260.0, 60.0),
            down(40.0, 100.0, 260.0, 620.0),
        ],
        ..Drawing::new()
    };
    for (from, to, mm) in wide {
        sheet.solid.extend(box_of(from, 100.0, to, 260.0));
        sheet.sizes.push(across(mm, from, to, 280.0));
    }
    let all = seen(&sheet);
    assert_eq!(all.answer, Answer::NotSure, "{}", all.told());
    assert!(all.reason.contains("views 1 and 3"), "{}", all.reason);
    assert!(all.against().is_some(), "a part from them is marked");
}

/// The same with a step that is equally high in both blocks by chance: an edge goes on through all four views, and both fronts still
/// have the whole height as a size of their own.
#[test]
fn a_step_of_one_height_does_not_make_two_blocks_one_part() {
    let mut sheet = Drawing {
        sizes: vec![
            down(40.0, 100.0, 260.0, 60.0),
            down(40.0, 100.0, 260.0, 620.0),
        ],
        ..Drawing::new()
    };
    for (from, to) in [
        (100.0, 340.0),
        (440.0, 520.0),
        (660.0, 840.0),
        (940.0, 1020.0),
    ] {
        sheet.solid.extend(box_of(from, 100.0, to, 260.0));
        sheet.solid.push([from, 212.0, to, 212.0]);
        sheet.sizes.push(across((to - from) / 4.0, from, to, 280.0));
    }
    let all = seen(&sheet);
    assert_eq!(all.answer, Answer::NotSure, "{}", all.told());
    assert!(all.reason.contains("views 1 and 3"), "{}", all.reason);
    assert!(all.against().is_some(), "a part from them is marked");
}

/// The rest of a size is a piece of the view for the lines, and makes it wider than it is.
#[test]
fn a_loose_end_does_not_put_a_view_out_of_line() {
    let mut sheet = plate(false);
    sheet.solid.push([500.0, 200.0, 512.0, 200.0]);
    let all = seen(&sheet);
    assert_eq!(all.answer, Answer::One, "{}: {}", all.reason, all.told());
}

#[test]
fn views_of_one_length_out_of_line_are_a_question() {
    let mut sheet = two_plates(true);
    for l in &mut sheet.solid[4..] {
        (l[0], l[2]) = (l[0] + 90.0, l[2] + 90.0);
    }
    sheet.arcs[1][0] += 90.0;
    sheet.sizes[2] = down(40.0, 460.0, 620.0, 150.0);
    sheet.sizes[3] = across(100.0, 190.0, 590.0, 640.0);
    let all = seen(&sheet);
    assert_eq!(all.answer, Answer::NotSure);
    assert!(all.reason.contains("may be of one part"), "{}", all.reason);
    // Nobody builds one part of them because they are in line.
    assert!(all.against().is_none());
}

/// Two plates that have nothing in common, each with its own sizes.
fn apart() -> Drawing {
    let views = [
        box_of(100.0, 100.0, 500.0, 340.0),
        box_of(560.0, 400.0, 760.0, 520.0),
    ];
    Drawing {
        solid: views.concat(),
        sizes: vec![
            across(100.0, 100.0, 500.0, 80.0),
            down(60.0, 100.0, 340.0, 60.0),
            across(50.0, 560.0, 760.0, 540.0),
            down(30.0, 400.0, 520.0, 780.0),
        ],
        ..Drawing::new()
    }
}

#[test]
fn one_picture_speaks_for_one_part_and_two_do_not() {
    assert_eq!(seen(&apart()).answer, Answer::Several);
    let one = with_signs(&apart(), 1, None);
    assert_eq!(one.answer, Answer::NotSure);
    assert!(one.told().contains("one shaded picture"), "{}", one.told());
    assert_eq!(with_signs(&apart(), 2, None).answer, Answer::Several);
}

/// Two parts of one height with two steps that are equally high by chance, each with its own height.
fn equal_steps() -> Drawing {
    let mut sheet = Drawing::new();
    for (from, to) in [(100.0, 340.0), (440.0, 580.0)] {
        let long = to - from;
        sheet.solid.extend(box_of(from, 100.0, to, 260.0));
        sheet
            .solid
            .extend([[from, 212.0, to, 212.0], [from, 156.0, to, 156.0]]);
        sheet.sizes.push(across(long / 4.0, from, to, 280.0));
        sheet.sizes.push(down(40.0, 100.0, 260.0, from - 40.0));
    }
    sheet
}

/// What is there twice is one strong sign against one part. Neither the edges that go on nor a picture outvote it.
#[test]
fn a_picture_does_not_outvote_a_strong_sign() {
    for pictures in [0, 1] {
        let all = with_signs(&equal_steps(), pictures, None);
        assert_eq!(all.answer, Answer::NotSure, "{pictures}: {}", all.told());
        assert!(all.links.is_empty(), "nothing is folded: {}", all.told());
        assert!(all.against().is_some(), "a part from them is marked");
    }
}

/// Three views in line that have nothing else in common, and the one above is not as deep as the one beside.
#[test]
fn a_depth_that_differs_speaks_against_one_part_and_a_picture_for_it() {
    let boxes = [
        box_of(100.0, 100.0, 500.0, 340.0),
        box_of(100.0, 380.0, 500.0, 460.0),
        box_of(560.0, 100.0, 700.0, 340.0),
    ];
    let sheet = Drawing {
        solid: boxes.concat(),
        sizes: vec![across(35.0, 560.0, 700.0, 360.0)],
        ..Drawing::new()
    };
    let alone = with_signs(&sheet, 0, None);
    assert!(alone.told().contains("is not as deep as view"));
    assert!(alone.told().contains("shows (-1)"), "{}", alone.told());
    assert_eq!(alone.answer, Answer::NotSure, "{}", alone.told());
    let pictured = with_signs(&sheet, 1, None);
    assert_eq!(pictured.answer, Answer::One, "{}", pictured.told());
}

#[test]
fn a_view_without_sizes_of_its_own_is_a_question() {
    let mut sheet = apart();
    sheet.sizes.truncate(3);
    let all = seen(&sheet);
    assert_eq!(all.answer, Answer::NotSure);
    assert!(all.reason.contains("view 2"), "{}", all.reason);
}

#[test]
fn a_list_of_parts_says_several() {
    let all = with_signs(&plate(false), 0, Some("a list of parts"));
    assert_eq!(all.answer, Answer::Several);
    assert_eq!(all.reason, "a list of parts");
}

/// Such as ITEM 1 and ITEM 2 without a count: the views fit, and the sign can mean something else.
#[test]
fn one_sign_alone_is_a_doubt() {
    let mut file = file(&plate(false));
    file.how_many.one_sign = Some("parts by name: ITEM 1, ITEM 2".into());
    let together = Together::of(&file).unwrap();
    assert_eq!(together.parts.len(), 1);
    assert_eq!(together.answer, Answer::NotSure);
    assert!(together.reason.contains("ITEM 2"), "{}", together.reason);
}

#[test]
fn what_the_person_chose_is_not_judged() {
    let mut file = file(&plate(false));
    file.picked = vec![1, 2];
    assert!(Together::of(&file).is_none());
}
