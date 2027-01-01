//! Holes that the sheet draws in another width of line than the outline, a corner and a hole of one radius, and the two axes
//! of a sheet (#201).
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, across, box_of, down, pin, round};
use common::{asked, built, draw, set, size, told};
use pdf2sc_plugin::assume::assume;
use pdf2sc_plugin::file::read;
use serde_json::{Value, json};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

type Circle = [f64; 5];

const AT: [f64; 3] = [0.3, 2.4, 4.5];
const HOLES: [[f64; 2]; 4] = [
    [160.0, 160.0],
    [440.0, 160.0],
    [440.0, 280.0],
    [160.0, 280.0],
];
const OTHER: &str = "in another width than its edges";

fn circle([x, y]: [f64; 2], r: f64) -> Circle {
    [x, y, r, 0.0, TAU]
}

/// A plate of 100 x 60, 4 points for a mm, with the places of four holes of 10.
fn plate() -> Drawing {
    let mut d = Drawing::new();
    d.solid.extend(box_of(100.0, 100.0, 500.0, 340.0));
    d.sizes.extend([
        across(100.0, 100.0, 500.0, 380.0),
        down(60.0, 100.0, 340.0, 60.0),
        across(15.0, 100.0, 160.0, 400.0),
        across(70.0, 160.0, 440.0, 400.0),
        down(15.0, 100.0, 160.0, 30.0),
        down(30.0, 160.0, 280.0, 30.0),
        round("diameter", 10.0, HOLES[0], 20.0, AT).times(4),
    ]);
    d
}

fn thick(d: &Drawing) -> Value {
    let mut file = d.file();
    let n = size(&mut file, "length", 8.0, &[], None);
    set(&mut file["dimensions"][n], json!({"name": "thickness"}));
    file
}

fn with(d: &Drawing, width: f64, circles: &[Circle]) -> Value {
    let mut file = thick(d);
    draw(&mut file, width, "none", &[], circles);
    file
}

#[test]
fn circles_in_a_somewhat_thinner_line_are_holes() {
    let holes = HOLES.map(|at| circle(at, 20.0));
    for width in [1.0, 2.0] {
        let file = with(&plate(), width, &holes);
        built(&file, "hole 1 (4 times)");
        assert!(!told(&file).contains(OTHER), "{}", told(&file));
        // The leader of a size is no reason to leave its hole out.
        let mut led = file.clone();
        draw(&mut led, 0.5, "none", &[[180.0, 160.0, 250.0, 200.0]], &[]);
        built(&led, "hole 1 (4 times)");
        // One more without a size is asked for, not left out.
        let more = [&holes[..], &[circle([300.0, 220.0], 12.0)]].concat();
        asked(&with(&plate(), width, &more), "a circle without a size");
    }
}

/// Their middles, the round of a thread and what is not in the part are no holes, and neither is what has a leader.
#[test]
fn other_circles_in_that_line_are_only_named() {
    let mut d = plate();
    d.arcs.extend(HOLES.map(|at| circle(at, 20.0)));
    let through = circle([300.0, 220.0], 140.0_f64.hypot(60.0));
    // The round through the middles of the four holes is known for no edge, and is told as that (#358). The others are not known.
    let text = told(&with(&d, 1.0, &[through]));
    assert!(
        text.contains("1 line inside of the front view, that are no edges"),
        "{text}"
    );
    assert!(!text.contains(OTHER), "{text}");
    for other in [circle(HOLES[1], 26.0), circle([300.0, 100.0], 9.0)] {
        built(&with(&d, 1.0, &[other]), OTHER);
    }
    // Thin, as the lines of the sizes are.
    built(&with(&d, 0.5, &[circle([300.0, 220.0], 12.0)]), OTHER);
    // Around a detail, here the corner of a pocket: the pocket is the question, and not the circle.
    let mut pocket = d.clone();
    pocket.solid.extend(box_of(250.0, 180.0, 350.0, 260.0));
    let text = told(&with(&pocket, 1.0, &[circle([250.0, 180.0], 12.0)]));
    assert!(text.starts_with("The part cannot be built: "), "{text}");
    assert!(!text.contains("a circle without a size"), "{text}");
    // The number of a piece in its circle, with a leader.
    let mut file = with(&d, 1.0, &[circle([300.0, 220.0], 12.0)]);
    let leader = [[312.0, 220.0, 380.0, 220.0]];
    draw(&mut file, 0.5, "none", &leader, &[]);
    built(&file, OTHER);
}

/// A file can draw its texts in lines: the sign for a diameter is a circle with one line through it.
#[test]
fn the_sign_for_a_diameter_is_no_hole() {
    let mut d = plate();
    d.arcs.extend(HOLES.map(|at| circle(at, 20.0)));
    let sign = |lines: &[[f64; 4]]| {
        let mut file = thick(&d);
        draw(
            &mut file,
            1.0,
            "none",
            lines,
            &[circle([300.0, 220.0], 4.0)],
        );
        file
    };
    let bar = [295.5, 224.5, 304.5, 215.5];
    built(&sign(&[bar]), "hole 1 (4 times)");
    // With its two middle lines, or with a line beside its middle, it is a hole without a size. So it is with one middle line,
    // and with a line through it that is longer than a bar.
    let cross = [[294.0, 220.0, 306.0, 220.0], [300.0, 214.0, 300.0, 226.0]];
    for lines in [
        &cross[..],
        &[[295.5, 222.0, 304.5, 222.0]],
        &[],
        &cross[..1],
        &cross[1..],
        &[bar, [220.0, 220.0, 380.0, 220.0]],
    ] {
        asked(&sign(lines), "a circle without a size");
    }
}

/// Middle lines in the width of the holes are no signs for a diameter: a long one through a row of holes and a short one across
/// each, or a round through all of them with a short line aslant at each.
#[test]
fn holes_in_a_row_or_on_a_round_are_no_signs() {
    let holes = HOLES.map(|at| circle(at, 20.0));
    let rows = [160.0, 280.0].map(|y| [120.0, y, 480.0, y]);
    let across = HOLES.map(|[x, y]| [x, y - 30.0, x, y + 30.0]);
    let row = [&rows[..], &across[..]].concat();
    let aslant = HOLES.map(|[x, y]| {
        let (u, v) = ((x - 300.0) / 5.0, (y - 220.0) / 5.0);
        [x - u, y - v, x + u, y + v]
    });
    let on_a_round = [&holes[..], &[circle([300.0, 220.0], 140.0_f64.hypot(60.0))]].concat();
    for (lines, circles) in [
        (&row[..], &holes[..]),
        (&aslant[..], &on_a_round[..]),
        // A size at one of the equal holes says that they are some, whatever is drawn in them.
        (&aslant[..], &holes[..]),
    ] {
        let sheet = |d: &Drawing| {
            let mut file = thick(d);
            draw(&mut file, 1.0, "none", lines, circles);
            file
        };
        let mut d = plate();
        built(&sheet(&d), "hole 1 (4 times)");
        d.sizes.pop();
        if circles.len() > 4 || lines.len() > 4 {
            asked(&sheet(&d), "a circle without a size");
        }
    }
}

/// The same plate with round corners as large as its holes. `sizes`: how many times the radius is said.
fn rounded(corners: u32) -> Drawing {
    let mut d = plate();
    d.solid = vec![
        [120.0, 100.0, 480.0, 100.0],
        [500.0, 120.0, 500.0, 320.0],
        [480.0, 340.0, 120.0, 340.0],
        [100.0, 320.0, 100.0, 120.0],
    ];
    d.arcs = vec![
        [120.0, 120.0, 20.0, PI, FRAC_PI_2],
        [480.0, 120.0, 20.0, -FRAC_PI_2, FRAC_PI_2],
        [480.0, 320.0, 20.0, 0.0, FRAC_PI_2],
        [120.0, 320.0, 20.0, FRAC_PI_2, FRAC_PI_2],
    ];
    d.arcs.extend(HOLES.map(|at| circle(at, 20.0)));
    let at = [PI + 0.2, PI + 0.7, PI + 1.2];
    d.thin = vec![[100.0, 380.0, 500.0, 380.0]];
    let radius = round("radius", 5.0, [120.0, 120.0], 20.0, at);
    d.sizes.push(radius.times(corners));
    d
}

#[test]
fn a_corner_and_a_hole_of_one_radius_are_counted_each_for_itself() {
    built(&thick(&rounded(4)), "hole 1 (4 times)");
    // Without a count the corners are the question, and not the holes.
    let why = told(&thick(&rounded(1)));
    assert!(
        why.contains("a size at one of several equal rounds"),
        "{why}"
    );
    assert!(why.contains("4 equal rounds"), "{why}");
    // Without a size of their own the corners do not take the one of the holes.
    let mut d = rounded(4);
    d.sizes.pop();
    let text = told(&thick(&d));
    assert!(text.starts_with("The part cannot be built: "), "{text}");
    assert!(!text.contains("counts more or fewer"), "{text}");
    // A count that is for both together is wrong for each of them.
    let mut d = rounded(4);
    d.sizes[6].count = 3;
    let text = told(&thick(&d));
    assert!(text.starts_with("The part cannot be built: "), "{text}");
}

#[test]
fn the_two_axes_of_a_sheet_are_passed_over_and_named() {
    let level = [80.0, 180.0, 520.0, 180.0];
    let upright = [260.0, 80.0, 260.0, 360.0];
    let mut d = plate();
    d.arcs.extend(HOLES.map(|at| circle(at, 20.0)));
    d.chain = vec![level, upright];
    built(
        &thick(&d),
        "the two middle lines across the whole of the front view",
    );
    // One alone can be that of a hole that the builder does not see, and so can one that ends inside.
    for chain in [
        vec![level],
        vec![upright],
        vec![level, [260.0, 80.0, 260.0, 240.0]],
        vec![level, upright, [350.0, 80.0, 350.0, 240.0]],
        vec![level, upright, [350.0, 80.0, 350.0, 360.0]],
        vec![upright, [350.0, 80.0, 350.0, 360.0]],
    ] {
        d.chain = chain;
        asked(&thick(&d), "a middle line where no round is");
    }
}

/// A line that has its reason is no axis of the sheet: beside it one line without a round is still alone.
#[test]
fn a_middle_line_beside_the_usual_ones_is_a_question() {
    let mut d = plate();
    d.arcs.extend(HOLES.map(|at| circle(at, 20.0)));
    let usual = [[80.0, 220.0, 520.0, 220.0], [300.0, 80.0, 300.0, 360.0]];
    d.chain = usual.to_vec();
    built(&thick(&d), "hole 1 (4 times)");
    for more in [[260.0, 80.0, 260.0, 360.0], [80.0, 180.0, 520.0, 180.0]] {
        d.chain = [&usual[..], &[more]].concat();
        asked(&thick(&d), "a middle line where no round is");
    }
    // A shaft with its axis, and the line of a hole across it.
    let mut d = pin(Some("2 X 45°"));
    d.chain = vec![[90.0, 210.0, 230.0, 210.0]];
    built(&d.file(), "");
    d.chain.push([150.0, 155.0, 150.0, 265.0]);
    asked(&d.file(), "a middle line where no round is");
}

/// A size at one of four equal rounds, of which the last ones are drawn in another width.
fn one_size(thin: usize, words: Option<&'static str>, placed: bool) -> Value {
    let holes = HOLES.map(|at| circle(at, 20.0));
    let mut d = plate();
    d.arcs.extend(&holes[..4 - thin]);
    let size = &mut d.sizes[6];
    (size.count, size.words) = (1, words);
    if !placed {
        size.points.clear();
    }
    with(&d, 1.0, &holes[4 - thin..])
}

#[test]
fn a_size_is_not_taken_for_an_equal_round_in_another_width() {
    let taken = |thin: usize| {
        let json = one_size(thin, None, true).to_string();
        let mut file = read(json.as_bytes()).ok().unwrap();
        file.unread = Some(Vec::new());
        assume(&mut file, true)
    };
    for thin in [1, 3] {
        let about = taken(thin).err().expect("a question").about;
        assert!(about.contains("in another width of line"), "{about}");
    }
    // All in one width, whichever it is.
    for thin in [0, 4] {
        assert_eq!(taken(thin).ok().unwrap().len(), 1);
    }
    // TYP does not say that a mark in another line is a hole.
    for placed in [true, false] {
        for thin in [0, 4] {
            built(&one_size(thin, Some("TYP"), placed), "hole 1 (4 times)");
        }
        let text = told(&one_size(1, Some("TYP"), placed));
        assert!(text.starts_with("The part cannot be built: "), "{text}");
    }
}
