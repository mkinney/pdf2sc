//! A block whose view from the side shows a slope, a step or a channel is no flat plate (#382), wherever that view stands and however it
//! is turned, and the view is named. All drawings are made up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, L, across, box_of, down, round};
use pdf2sc_plugin::file::{File, read};
use pdf2sc_plugin::plate::plate_or_view;

const X: f64 = 100.0;
const Y: f64 = 200.0;
const WHOLE: f64 = std::f64::consts::TAU;

/// A face of 80 x 40 mm, 3 points for a mm, with a hole of 6 mm.
fn face() -> Drawing {
    let mut d = Drawing::new();
    d.solid.extend(box_of(X, Y, X + 240.0, Y + 120.0));
    let hole = [X + 60.0, Y + 60.0];
    d.arcs.push([hole[0], hole[1], 9.0, 0.0, WHOLE]);
    d.sizes.extend([
        across(80.0, X, X + 240.0, 350.0),
        down(40.0, Y, Y + 120.0, 60.0),
        round("diameter", 6.0, hole, 9.0, [0.3, 2.4, 4.5]),
        across(20.0, X, X + 60.0, 180.0),
        down(20.0, Y, Y + 60.0, 70.0),
    ]);
    d
}

/// The outline through these corners: how far along the block and how far down from its top, in points.
type Corners = &'static [[f64; 2]];

const PLAIN: Corners = &[[0.0, 0.0], [120.0, 0.0], [120.0, 30.0], [0.0, 30.0]];
const SLOPE: Corners = &[[0.0, 0.0], [120.0, 9.0], [120.0, 30.0], [0.0, 30.0]];
const SHORT: Corners = &[
    [0.0, 0.0],
    [114.0, 0.0],
    [120.0, 3.0],
    [120.0, 30.0],
    [0.0, 30.0],
];
const STEP: Corners = &[
    [0.0, 0.0],
    [90.0, 0.0],
    [90.0, 9.0],
    [120.0, 9.0],
    [120.0, 30.0],
    [0.0, 30.0],
];
const CHANNEL: Corners = &[
    [0.0, 0.0],
    [90.0, 0.0],
    [90.0, 9.0],
    [105.0, 9.0],
    [105.0, 0.0],
    [120.0, 0.0],
    [120.0, 30.0],
    [0.0, 30.0],
];

fn outline(corners: Corners, at: impl Fn([f64; 2]) -> [f64; 2]) -> Vec<L> {
    let next = corners.iter().cycle().skip(1);
    let side = |(a, b): (&[f64; 2], &[f64; 2])| {
        let (a, b) = (at(*a), at(*b));
        [a[0], a[1], b[0], b[1]]
    };
    corners.iter().zip(next).map(side).collect()
}

/// The view stands out of line with the face, as the one from the side does beside a front view.
fn lying([along, below]: [f64; 2]) -> [f64; 2] {
    [450.0 + along, 60.0 + below]
}

/// It stands in line with the face, at its right.
fn standing([along, below]: [f64; 2]) -> [f64; 2] {
    [450.0 + below, Y + along]
}

fn seen(d: &Drawing) -> File {
    let mut file = read(d.file().to_string().as_bytes()).ok().unwrap();
    file.unread = Some(Vec::new());
    file
}

/// Whether there is a plate, and what stands against it.
fn plate(d: &Drawing) -> (bool, String) {
    let mut against = None;
    let plate = plate_or_view(&mut seen(d), true, &mut against);
    (plate.is_some(), against.unwrap_or_default())
}

#[test]
fn a_plain_side_is_that_of_a_plate_wherever_it_stands() {
    for at in [lying, standing] {
        let mut d = face();
        d.solid.extend(outline(PLAIN, at));
        assert_eq!(plate(&d), (true, String::new()));
    }
}

#[test]
fn a_slope_a_step_or_a_channel_is_named_wherever_it_stands() {
    for at in [lying, standing] {
        for (corners, what) in [
            (SLOPE, "shows a slanted line"),
            (SHORT, "shows a slanted line"),
            (STEP, "shows a step or a channel"),
            (CHANNEL, "shows a step or a channel"),
        ] {
            let mut d = face();
            d.solid.extend(outline(corners, at));
            let (is_plate, against) = plate(&d);
            assert!(!is_plate, "{what}");
            let begin = "It is no flat plate: view 2 ";
            assert!(against.starts_with(begin), "{against}");
            assert!(against.contains(what), "{against}");
        }
    }
}

/// A block can be as high as it is deep. Then its view from the side is as large as the face, and is not its other face.
#[test]
fn a_view_as_large_as_the_face_is_judged_as_a_side() {
    let in_line = |[along, below]: [f64; 2]| [X + 2.0 * along, 400.0 + 4.0 * below];
    let beside = |[along, below]: [f64; 2]| [450.0 + 2.0 * along, 400.0 + 4.0 * below];
    for at in [&in_line as &dyn Fn([f64; 2]) -> [f64; 2], &beside] {
        for (corners, is_plain) in [
            (PLAIN, true),
            (SLOPE, false),
            (SHORT, false),
            (STEP, false),
            (CHANNEL, false),
        ] {
            let mut d = face();
            d.solid.extend(outline(corners, at));
            let (is_plate, against) = plate(&d);
            assert_eq!(is_plate, is_plain, "{against}");
            assert_eq!(against.is_empty(), is_plain, "{against}");
        }
    }
}

/// The face from behind: mirrored, or turned by a quarter too. Its cut corner is no slope.
#[test]
fn the_other_face_of_a_plate_stops_nothing() {
    let cut = |way: &dyn Fn(f64, f64) -> [f64; 2]| {
        let ends = [
            [0.0, 0.0],
            [210.0, 0.0],
            [240.0, 30.0],
            [240.0, 120.0],
            [0.0, 120.0],
        ];
        let ends = ends.map(|[a, b]| way(a, b));
        [0, 1, 2, 3, 4].map(|i| {
            let (p, q) = (ends[i], ends[(i + 1) % 5]);
            [p[0], p[1], q[0], q[1]]
        })
    };
    for is_turned in [false, true] {
        let behind = |along: f64, down: f64| {
            let along = 240.0 - along;
            let (x, y) = if is_turned {
                (down, along)
            } else {
                (along, down)
            };
            [450.0 + x, 400.0 + y]
        };
        let mut d = face();
        d.solid = cut(&|a, b| [X + a, Y + b]).to_vec();
        d.solid.extend(cut(&behind));
        let hole = behind(60.0, 60.0);
        d.arcs.push([hole[0], hole[1], 9.0, 0.0, WHOLE]);
        d.sizes.extend([
            across(70.0, X, X + 210.0, 170.0),
            down(10.0, Y, Y + 30.0, 360.0),
        ]);
        assert_eq!(plate(&d), (true, String::new()), "turned: {is_turned}");
    }
}

/// Seen from the front such a step is one line from end to end, in full or dashed.
#[test]
fn a_line_from_end_to_end_inside_of_the_side_is_a_step() {
    let floor = [450.0, 69.0, 570.0, 69.0];
    for is_dashed in [false, true] {
        let mut d = face();
        d.solid.extend(outline(PLAIN, lying));
        if is_dashed {
            d.dashed.push(floor);
        } else {
            d.solid.push(floor);
        }
        assert!(!plate(&d).0, "dashed: {is_dashed}");
    }
}

/// The walls of a hole that goes through run from face to face: they are nothing against a plate.
#[test]
fn the_walls_of_a_hole_that_goes_through_are_no_step() {
    let mut d = face();
    d.solid.extend(outline(PLAIN, lying));
    d.dashed
        .extend([51.0, 69.0].map(|x| [450.0 + x, 60.0, 450.0 + x, 90.0]));
    assert_eq!(plate(&d), (true, String::new()));
    // A dashed cone is a countersink, which is not cut right through.
    d.dashed.push([450.0 + 42.0, 60.0, 450.0 + 51.0, 69.0]);
    assert!(!plate(&d).0);
}

/// A picture of the part that is as long as no side of the face says nothing about the thickness: it is no view of its edge.
#[test]
fn what_is_as_long_as_no_side_of_the_face_stops_nothing() {
    let mut d = face();
    d.solid.extend(outline(PLAIN, standing));
    let slanted = [[560.0, 60.0], [625.0, 90.0], [600.0, 130.0], [520.0, 100.0]];
    for (i, a) in slanted.iter().enumerate() {
        let b = slanted[(i + 1) % 4];
        d.solid.push([a[0], a[1], b[0], b[1]]);
    }
    assert!(plate(&d).1.is_empty());
}
