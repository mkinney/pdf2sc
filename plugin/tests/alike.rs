//! Round corners in a file that rounds its places: their radii are drawn a little apart (#106).
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, Said, across, box_of, down, round};
use common::{asked, built, told};
use serde_json::{Value, json};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

const ALIKE: &str = "rounds that the file draws almost alike";

/// A plate of 80 x 40 x 10, `by` points for a mm, with four round corners. `mm`: their radii on the part, `drawn`: those
/// on the page; `more`: the sizes beside those of the plate.
fn plate(by: f64, mm: [f64; 4], drawn: [f64; 4], more: &[Said]) -> Value {
    let (x0, y0, x1, y1, r) = (X, Y, X + 80.0 * by, Y + 40.0 * by, mm.map(|r| r * by));
    let mut solid = vec![
        [x0 + r[2], y0, x1 - r[3], y0],
        [x1, y0 + r[3], x1, y1 - r[0]],
        [x1 - r[0], y1, x0 + r[1], y1],
        [x0, y1 - r[1], x0, y0 + r[2]],
    ];
    let side = [440.0, 440.0 + 10.0 * by];
    solid.extend(box_of(side[0], y0, side[1], y1));
    let arcs = drawn.iter().enumerate().map(|(i, r)| {
        let c = middle(by, mm[i], i);
        [c[0], c[1], *r, i as f64 * FRAC_PI_2, FRAC_PI_2]
    });
    let mut sizes = vec![
        across(80.0, x0, x1, 300.0),
        down(40.0, y0, y1, 80.0),
        across(10.0, side[0], side[1], 300.0),
    ];
    sizes.extend(more.iter().cloned());
    Drawing {
        solid,
        arcs: arcs.collect(),
        sizes,
        ..Drawing::new()
    }
    .file()
}

/// The lower left corner of the plate on the page.
const X: f64 = 100.0;
const Y: f64 = 150.0;

/// The middle of a corner of this radius, in the order of the arcs.
fn middle(by: f64, mm: f64, corner: usize) -> [f64; 2] {
    let x = if matches!(corner, 0 | 3) {
        80.0 - mm
    } else {
        mm
    };
    let y = if corner < 2 { 40.0 - mm } else { mm };
    [X + x * by, Y + y * by]
}

/// A radius at a corner.
fn radius_at(by: f64, mm: f64, corner: usize) -> Said {
    let from = corner as f64 * FRAC_PI_2;
    let at = [0.3, 0.8, 1.4].map(|a| from + a);
    round("radius", mm, middle(by, mm, corner), by * mm, at)
}

/// Four corners of R5, three points for a mm.
fn corners(drawn: [f64; 4], more: &[Said]) -> Value {
    plate(3.0, [5.0; 4], drawn, more)
}

fn radius(mm: f64, corner: usize) -> Said {
    radius_at(3.0, mm, corner)
}

#[test]
fn corners_that_are_drawn_a_little_apart_are_equal_by_typ_or_a_count() {
    let typ = radius(5.0, 0).words("TYP");
    let exact = corners([15.0; 4], std::slice::from_ref(&typ));
    built(&exact, "a plate of");
    assert!(!told(&exact).contains(ALIKE));
    // Places on a grid of 0.12 points give a quarter of a circle such radii.
    let rough = [15.0, 14.8, 15.15, 15.0];
    for size in [typ.clone(), radius(5.0, 0).times(4), typ.times(4)] {
        built(&corners(rough, &[size]), &format!("holds for 4 {ALIKE}"));
    }
}

#[test]
fn without_a_word_or_with_another_count_they_are_a_question() {
    let rough = [15.0, 14.8, 15.15, 15.0];
    // One question for all of them (#127).
    asked(&corners(rough, &[radius(5.0, 0)]), "4 equal rounds");
    asked(&corners(rough, &[radius(5.0, 0).times(3)]), "round");
}

#[test]
fn two_radii_are_never_taken_for_one() {
    // R5 and R5.2 are 0.6 points apart here.
    let other = [15.0, 15.6, 15.0, 15.0];
    for size in [radius(5.0, 0).words("TYP"), radius(5.0, 0).times(4)] {
        asked(&plate(3.0, [5.0, 5.2, 5.0, 5.0], other, &[size]), "round");
    }
    // Each is like the next one, but the last is R5.2.
    let steps = [15.0, 15.2, 15.4, 15.6];
    for size in [radius(5.0, 0).words("TYP"), radius(5.0, 0).times(4)] {
        asked(&plate(3.0, [5.0, 5.0, 5.0, 5.2], steps, &[size]), "round");
    }
    // Nearer to each other, but the second one has its own size.
    let near = [15.0, 15.15, 15.0, 15.0];
    let own = radius(5.05, 1);
    let text = told(&corners(near, &[radius(5.0, 0).times(4), own.clone()]));
    assert!(text.starts_with("The part cannot be built: "), "{text}");
    let text = told(&corners(near, &[radius(5.0, 0).words("TYP"), own]));
    assert!(!text.contains(ALIKE), "{text}");
}

/// One point for a mm: R5 and R5.2 are 0.2 points apart.
#[test]
fn two_radii_stay_two_on_a_small_sheet() {
    let typ = radius_at(1.0, 5.0, 0).words("TYP");
    let same = [5.0; 4];
    built(
        &plate(1.0, same, same, std::slice::from_ref(&typ)),
        "a plate of",
    );
    let other = [5.0, 5.2, 5.0, 5.0];
    for size in [typ, radius_at(1.0, 5.0, 0).times(4)] {
        asked(&plate(1.0, other, other, &[size]), "round");
    }
}

#[test]
fn a_radius_for_reference_that_says_another_one_makes_it_a_question() {
    let file = |mm: f64| {
        let beside = Said {
            value: mm,
            ..radius(5.05, 1)
        };
        let sizes = [radius(5.0, 0).words("TYP"), beside];
        let mut file = corners([15.0, 15.15, 15.0, 15.0], &sizes);
        file["dimensions"][4]["role"] = json!("reference");
        file
    };
    built(&file(5.0), &format!("holds for 4 {ALIKE}"));
    asked(&file(5.2), "round");
}

/// It can be the one of a corner that is drawn a little apart.
#[test]
fn a_radius_without_a_place_makes_it_a_question() {
    let nowhere = Said {
        points: Vec::new(),
        ..radius(5.0, 0)
    };
    let sizes = [radius(5.0, 0).words("TYP"), nowhere];
    let file = corners([15.0, 14.8, 15.15, 15.0], &sizes);
    asked(
        &file,
        "a size that fits more than one group of equal rounds",
    );
}

/// The same slip of the ends changes the radius of a half circle less than that of a quarter.
#[test]
fn half_circles_have_to_be_nearer_to_each_other_than_quarters() {
    let ends = |right: f64, left: f64| {
        let mut file = Drawing::new();
        file.solid = vec![[160.0, 150.0, 280.0, 150.0], [160.0, 270.0, 280.0, 270.0]];
        file.solid.extend(box_of(440.0, 150.0, 470.0, 270.0));
        file.arcs = vec![
            [280.0, 210.0, right, -FRAC_PI_2, PI],
            [160.0, 210.0, left, FRAC_PI_2, PI],
        ];
        // The length goes from middle to middle: a round end has no straight edge for a mark.
        file.sizes = vec![
            across(40.0, 160.0, 280.0, 300.0),
            down(40.0, 150.0, 270.0, 80.0),
            across(10.0, 440.0, 470.0, 300.0),
            round("radius", 20.0, [280.0, 210.0], 60.0, [-1.0, 0.3, 1.0]).words("TYP"),
        ];
        file.file()
    };
    built(&ends(60.0, 60.14), &format!("holds for 2 {ALIKE}"));
    asked(&ends(60.0, 60.18), "round");
}

/// A whole circle has a good radius in any file, so nothing is taken for equal there.
#[test]
fn holes_that_are_drawn_apart_stay_apart() {
    let mut file = Drawing::new();
    file.solid = box_of(100.0, 150.0, 340.0, 270.0).to_vec();
    file.solid.extend(box_of(440.0, 150.0, 470.0, 270.0));
    file.arcs = vec![[160.0, 210.0, 9.0, 0.0, TAU], [280.0, 210.0, 9.2, 0.0, TAU]];
    file.sizes = vec![
        across(80.0, 100.0, 340.0, 300.0),
        down(40.0, 150.0, 270.0, 80.0),
        across(10.0, 440.0, 470.0, 300.0),
        across(20.0, 100.0, 160.0, 320.0),
        across(20.0, 280.0, 340.0, 320.0),
        down(20.0, 210.0, 270.0, 60.0),
        round("diameter", 6.0, [160.0, 210.0], 9.0, [0.3, 0.8, 1.4])
            .words("THRU")
            .times(2),
    ];
    asked(&file.file(), "a circle without a size");
}

/// A plate of 160 x 80 x 20 with two holes, in three views, `by` points for a mm. The left hole has its marks and is drawn as
/// wide as its Ø5, the right one `wide` mm.
fn two_holes(by: f64, wide: f64, size: impl Fn(Said) -> Said, more: &[Said]) -> Drawing {
    let (x0, y0, x1, y1) = (X, Y, X + 160.0 * by, Y + 80.0 * by);
    let [left, right] = [40.0, 120.0].map(|x| [X + x * by, Y + 40.0 * by]);
    let side = [x1 + 60.0, x1 + 60.0 + 20.0 * by];
    let mut d = Drawing::new();
    d.solid = box_of(x0, y0, x1, y1).to_vec();
    d.solid.extend(box_of(side[0], y0, side[1], y1));
    d.solid.extend(box_of(x0, 90.0 - 20.0 * by, x1, 90.0));
    d.arcs = [(left, 5.0), (right, wide)]
        .map(|(c, wide)| [c[0], c[1], wide / 2.0 * by, 0.0, TAU])
        .to_vec();
    d.sizes = vec![
        across(160.0, x0, x1, y1 + 30.0),
        down(80.0, y0, y1, 80.0),
        across(20.0, side[0], side[1], y1 + 30.0),
        across(40.0, x0, left[0], y1 + 50.0),
        across(40.0, right[0], x1, y1 + 50.0),
        down(40.0, left[1], y1, 60.0),
        size(round("diameter", 5.0, left, 2.5 * by, [0.3, 2.4, 4.5])),
    ];
    d.sizes.extend(more.iter().cloned());
    d
}

/// Points for a mm on a sheet of 1:5.
const FIFTH: f64 = 72.0 / 25.4 / 5.0;

/// On a small sheet a hole of Ø5.4 is less than `EQUAL` from one of Ø5. It is built with the number, and that is said (#84).
#[test]
fn a_hole_that_is_drawn_in_another_size_than_the_one_that_counts_for_it_is_told() {
    let typ = |s: Said| s.words("THRU TYP");
    let two = |s: Said| s.words("THRU").times(2);
    for size in [typ as fn(Said) -> Said, two] {
        for (by, wide, said) in [
            (3.0, 5.0, false),
            (FIFTH, 5.0, false),
            (FIFTH, 5.1, false),
            (FIFTH, 5.3, true),
            (FIFTH, 5.4, true),
            (FIFTH, 4.6, true),
        ] {
            let mut file = two_holes(by, wide, size, &[]).file();
            for scaled in [true, false] {
                let words = format!(
                    "one of the rounds of hole_1_diameter (Ø5 mm) is drawn {wide} mm wide, and its number counts"
                );
                built(&file, "hole 1 (2 times)");
                let text = told(&file);
                assert_eq!(text.contains(&words), said, "{by} {wide} {scaled}: {text}");
                assert_eq!(
                    text.contains("is drawn"),
                    said,
                    "{by} {wide} {scaled}: {text}"
                );
                file["drawing"]["scale"] = json!(null);
            }
        }
    }
}

/// Ø5 at one hole, and 2X Ø5 at the next one: the third is one of the two, in whichever order the sizes stand (#534).
#[test]
fn a_round_without_a_size_goes_to_the_equal_size_that_counts_for_it() {
    let [y, r] = [Y + 120.0, 7.5];
    let counted = round("diameter", 5.0, [X + 360.0, y], r, [0.3, 2.4, 4.5]).words("THRU");
    let mut d = two_holes(3.0, 5.0, |s| s.words("THRU"), &[counted.times(2)]);
    d.arcs.push([X + 240.0, y, r, 0.0, TAU]);
    d.sizes.push(across(80.0, X, X + 240.0, Y + 310.0));
    built(&d.file(), "(2 times)");
    d.sizes.swap(6, 7);
    built(&d.file(), "(2 times)");
}

/// The other hole has a size of its own, so TYP is not for it.
#[test]
fn a_hole_with_its_own_size_is_not_compared_with_another_one() {
    let own = round(
        "diameter",
        5.4,
        [X + 120.0 * FIFTH, Y + 40.0 * FIFTH],
        2.7 * FIFTH,
        [0.3, 2.4, 4.5],
    )
    .words("THRU");
    let text = told(&two_holes(FIFTH, 5.4, |s| s.words("THRU TYP"), &[own]).file());
    assert!(!text.contains("is drawn"), "{text}");
}

/// The holes of a thread are compared as well, each by its own round: M6 is drawn between its core and its outside, and one of the
/// two is as large as it may be (#84). The hole on the right stands for both when the note looks
/// for its holes, so the note asks when that one is too large.
#[test]
fn a_hole_of_a_thread_that_is_drawn_too_large_beside_another_one_is_never_built_without_a_word() {
    let how = |wide: [f64; 2]| {
        let mut d = two_holes(FIFTH, wide[1], |s| s, &[]);
        d.sizes.truncate(6);
        d.arcs[0][2] = wide[0] / 2.0 * FIFTH;
        let [x, y] = [d.arcs[0][0], d.arcs[0][1]];
        d.notes.push(("2X M6 THRU", "thread", [x, y]));
        let text = told(&d.file());
        let largest = wide[0].max(wide[1]);
        let words = format!(" is drawn {largest} mm wide, and its number counts");
        let all = text.contains("(2 times) for the thread M6x1");
        match (all, text.contains(&words), text.contains("is drawn")) {
            (true, false, false) => "built".to_string(),
            (true, true, true) => "told".to_string(),
            (false, false, false) if text.contains("fits no group of equal holes") => {
                "asked".into()
            }
            _ => text,
        }
    };
    let all = [[5.2, 5.0], [6.1, 6.1], [6.1, 6.45], [6.45, 6.1]].map(how);
    assert_eq!(all, ["built", "built", "asked", "told"]);
}

/// A plate of 60 x 60 with a round of 30 at two corners across from each other: both are arcs of one circle, and 2X means those two.
#[test]
fn a_radius_that_counts_the_two_arcs_of_one_circle_is_no_question() {
    let two = |count: u32| {
        let (c, r) = ([220.0, 220.0], 120.0);
        let mut d = Drawing::new();
        d.solid.extend([
            [100.0, 220.0, 100.0, 340.0],
            [100.0, 340.0, 220.0, 340.0],
            [340.0, 220.0, 340.0, 100.0],
            [340.0, 100.0, 220.0, 100.0],
        ]);
        d.arcs.push([c[0], c[1], r, 0.0, FRAC_PI_2]);
        d.arcs.push([c[0], c[1], r, PI, FRAC_PI_2]);
        d.sizes.push(across(60.0, 100.0, 340.0, 380.0));
        d.sizes.push(down(60.0, 100.0, 340.0, 60.0));
        d.sizes
            .push(round("radius", 30.0, c, r, [0.3, 0.8, 1.3]).times(count));
        d.solid.extend(box_of(440.0, 100.0, 472.0, 340.0));
        d.sizes.push(across(8.0, 440.0, 472.0, 380.0));
        d.file()
    };
    for count in [1, 2] {
        built(&two(count), "a plate of");
    }
    asked(&two(3), "counts more or fewer rounds");
}

/// A count is not right by the number of arcs when a round is missing: `4X R` with three middles, one of them in two arcs, and
/// `2X Ø` with one hole that is drawn in two halves.
#[test]
fn a_count_that_only_the_arcs_make_up_for_is_a_question() {
    let c = [220.0, 220.0];
    let sheet = |arcs: &[[f64; 5]], size: Said| {
        let mut d = Drawing::new();
        d.solid.extend(box_of(100.0, 100.0, 340.0, 340.0));
        d.arcs.extend(arcs.iter().copied());
        d.sizes.push(across(60.0, 100.0, 340.0, 380.0));
        d.sizes.push(down(60.0, 100.0, 340.0, 60.0));
        d.sizes.push(size);
        d.solid.extend(box_of(440.0, 100.0, 472.0, 340.0));
        d.sizes.push(across(8.0, 440.0, 472.0, 380.0));
        d.file()
    };
    let three = [
        [c[0], c[1], 40.0, 0.0, FRAC_PI_2],
        [c[0], c[1], 40.0, PI, FRAC_PI_2],
        [160.0, 160.0, 40.0, 0.0, FRAC_PI_2],
        [280.0, 280.0, 40.0, PI, FRAC_PI_2],
    ];
    let radius = round("radius", 10.0, c, 40.0, [0.3, 0.8, 1.3]).times(4);
    asked(&sheet(&three, radius), "counts more or fewer rounds");
    let halves = [[c[0], c[1], 40.0, 0.0, PI], [c[0], c[1], 40.0, PI, PI]];
    let diameter = round("diameter", 20.0, c, 40.0, [0.3, 0.8, 1.3]).times(2);
    asked(&sheet(&halves, diameter), "counts more or fewer rounds");
}
