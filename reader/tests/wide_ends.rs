//! Wide ends of dimension lines: a thick slash that is drawn as a filled shape (#577), and an open arrow of 90 degrees (#578). What only
//! looks like one is none: a chamfer, a corner, a sign of a surface or of a weld, a break line, a filled sliver. Original code.

mod common;

use common::drawn::{one, others_are_sure, read, round};
use common::text;
use pdf2sc_reader::Drawing;
use pdf2sc_reader::sizes::{Kind, Sizes};

fn line(a: [f64; 2], b: [f64; 2]) -> String {
    format!("{:.2} {:.2} m {:.2} {:.2} l S\n", a[0], a[1], b[0], b[1])
}

fn fill(corners: &[[f64; 2]]) -> String {
    let places: Vec<String> = corners
        .iter()
        .map(|p| format!("{:.2} {:.2}", p[0], p[1]))
        .collect();
    format!("{} m {} l h f\n", places[0], places[1..].join(" l "))
}

/// The corners of a slash of 9.9 points, so wide, around (x, y).
fn bar(x: f64, y: f64, wide: f64) -> [[f64; 2]; 4] {
    let (a, b) = (3.51, wide / 8.0_f64.sqrt());
    [
        [x - a - b, y - a + b],
        [x - a + b, y - a - b],
        [x + a + b, y + a - b],
        [x + a - b, y + a + b],
    ]
}

/// How one end is drawn at (x, y), for a line that comes from the side that `way` points away from.
type End = fn(f64, f64, f64) -> String;

/// Two filled triangles that share the long side between two corners of the slash, as CADCraft draws it.
fn two_triangles(x: f64, y: f64, _: f64) -> String {
    let [a, b, c, d] = bar(x, y, 1.24);
    fill(&[d, c, b]) + &fill(&[a, d, b])
}

/// One filled shape: too wide to be read as a line with a width.
fn four_corners(x: f64, y: f64, _: f64) -> String {
    fill(&bar(x, y, 1.9))
}

fn open_90(x: f64, y: f64, way: f64) -> String {
    let leg = |up: f64| line([x - way * 4.96, y + up], [x, y]);
    leg(4.96) + &leg(-4.96)
}

const ENDS: [(&str, End); 3] = [
    ("a slash of two triangles", two_triangles),
    ("a slash of four corners", four_corners),
    ("an open arrow of 90 degrees", open_90),
];

/// Lines across both ends.
fn cuts(x: f64, y: f64, long: f64) -> String {
    [x, x + long]
        .map(|x| line([x, y - 30.0], [x, y + 4.0]))
        .concat()
}

/// Without what the ends touch.
fn length(number: &str, [x, y, long]: [f64; 3], end: End) -> String {
    let both = end(x, y, -1.0) + &end(x + long, y, 1.0);
    line([x, y], [x + long, y]) + &both + &text(number, x + long / 2.0 - 5.0, y + 3.0)
}

const PLACE: [f64; 3] = [60.0, 200.0, 140.0];

fn is_at_a_line(all: &Sizes, number: &str) -> bool {
    let mut sizes = all.sizes.iter();
    sizes.any(|s| s.text == number && !s.points.is_empty())
}

#[test]
fn a_length_between_wide_ends_is_read() {
    for (what, end) in ENDS {
        let all = read(&(length("70", PLACE, end) + &cuts(60.0, 200.0, 140.0)));
        others_are_sure(&all);
        let size = one(&all, "70");
        assert_eq!((size.kind, size.value), (Kind::Length, Some(70.0)));
        assert!(size.sure(), "{what}: {:?}", size.doubts);
        for x in [60.0, 200.0] {
            let there = size.points.iter().any(|p| (p[0] - x).abs() < 0.1);
            assert!(there, "{what}: {:?}", size.points);
        }
    }
}

#[test]
fn a_chain_keeps_its_sizes_apart() {
    for (what, end) in ENDS {
        let first = length("30", [60.0, 200.0, 60.0], end) + &cuts(60.0, 200.0, 60.0);
        let next = length("40", [120.0, 200.0, 80.0], end) + &cuts(120.0, 200.0, 80.0);
        let all = read(&(first + &next));
        for (number, from, to) in [("30", 60.0, 120.0), ("40", 120.0, 200.0)] {
            let size = one(&all, number);
            let mut at: Vec<f64> = size.points.iter().map(|p| p[0].round()).collect();
            at.sort_by(f64::total_cmp);
            assert!(size.sure() && at == [from, to], "{what}: {size:?}");
        }
    }
}

/// The outer two ends of a chain never pair up over a middle one that is refused: a number would get the length of two sizes.
#[test]
fn no_size_reaches_over_a_refused_end() {
    for (what, end) in ENDS {
        let outer = line([60.0, 170.0], [60.0, 204.0]) + &line([200.0, 170.0], [200.0, 204.0]);
        let ends = [
            end(60.0, 200.0, -1.0),
            end(120.0, 200.0, 1.0),
            end(120.0, 200.0, -1.0),
            end(200.0, 200.0, 1.0),
        ];
        let pieces = |all: &[[f64; 2]]| -> String {
            let all = all.iter().map(|[a, b]| line([*a, 200.0], [*b, 200.0]));
            all.collect()
        };
        let apart = pieces(&[[60.0, 120.0], [120.0, 200.0]]);
        let whole = pieces(&[[60.0, 200.0]]);
        let gap = pieces(&[[60.0, 82.0], [98.0, 120.0], [120.0, 200.0]]);
        let cut = line([120.0, 170.0], [120.0, 204.0]);
        // At both strokes of the middle arrow.
        let touching = [115.04, 124.96].map(|x| line([x, 204.96], [x, 230.0]));
        let touching = touching.concat() + &cut;
        let mut middles = vec![
            ("nothing passes the middle", &apart, ""),
            ("nothing passes the middle, and a gap", &gap, ""),
            ("the line goes on", &whole, ""),
            ("the line goes on, and a line passes", &whole, &cut),
        ];
        if what.starts_with("an open") {
            middles.push(("the strokes do not end free", &apart, &touching));
        }
        for (how, lines, more) in middles {
            let up = if *lines == gap { 196.5 } else { 203.0 };
            let numbers = text("30", 85.0, up) + &text("40", 155.0, 203.0);
            for scale in ["", "SCALE 1:1"] {
                let note = text(scale, 300.0, 60.0);
                let page = outer.clone() + &numbers + &ends.concat() + lines + more + &note;
                let all = read(&page);
                for number in ["30", "40"] {
                    let size = all.sizes.iter().find(|s| s.text == number).unwrap();
                    let at = |x: f64| size.points.iter().any(|p| (p[0] - x).abs() < 1.0);
                    let is_over = at(60.0) && at(200.0);
                    assert!(!is_over, "{what}, {how}, {scale:?}: {size:?}");
                }
            }
        }
    }
}

/// The end that is refused is one of the next size in the row, not of this one.
#[test]
fn a_refused_end_costs_only_its_own_size() {
    for (what, end) in ENDS {
        let first = length("30", [60.0, 200.0, 60.0], end) + &cuts(60.0, 200.0, 60.0);
        let next = length("40", [140.0, 200.0, 80.0], end);
        let all = read(&(first + &next + &line([140.0, 170.0], [140.0, 204.0])));
        assert!(is_at_a_line(&all, "30"), "{what}: {all:#?}");
        assert!(!is_at_a_line(&all, "40"), "{what}: {all:#?}");
    }
}

/// No size reaches over a refused arrow that points at a narrow place from outside: 10 between 100 and 120, and a stroke at 120 that is no end.
#[test]
fn no_size_reaches_over_a_refused_end_from_outside() {
    let cut = |x: f64| line([x, 170.0], [x, 204.0]);
    let lines = line([60.0, 200.0], [100.0, 200.0])
        + &line([120.0, 200.0], [150.0, 200.0])
        + &line([180.0, 200.0], [230.0, 200.0]);
    let ends = open_90(100.0, 200.0, 1.0) + &open_90(120.0, 200.0, -1.0);
    let ends = ends + &open_90(180.0, 200.0, -1.0);
    let touching = line([124.96, 204.96], [124.96, 230.0]);
    let page = lines + &ends + &cut(100.0) + &cut(120.0) + &cut(180.0) + &touching;
    let all = read(&(page + &text("10", 136.0, 203.0)));
    let size = all.sizes.iter().find(|s| s.text == "10").unwrap();
    let at = |x: f64| size.points.iter().any(|p| (p[0] - x).abs() < 1.0);
    assert!(!(at(100.0) && at(180.0)), "{size:?}");
}

/// Two angles of 30 and 60 degrees beside each other, and no side passes the end between them.
#[test]
fn no_angle_reaches_over_a_refused_end() {
    let [mid, out] = [60.0, 30.0_f64].map(|r| (r * 3.0_f64.sqrt() / 2.0, r / 2.0));
    for (what, end) in &ENDS[..2] {
        // The way at 30 degrees: a slash at 45 degrees to it is turned by 30, so the one at 0 and at 90 are drawn, and this one.
        let turned = |x: f64, y: f64| {
            let (c, s) = (3.0_f64.sqrt() / 2.0, 0.5);
            format!(
                "q {c:.5} {s} -{s} {c:.5} {x:.3} {y:.3} cm {}Q\n",
                end(0.0, 0.0, 1.0)
            )
        };
        let (x, y) = (300.0 + mid.0, 100.0 + mid.1);
        let low = "360 100 m 360 110.53 357.23 120.88 351.96 130 c S\n";
        let high = "351.96 130 m 341.24 148.56 321.44 160 300 160 c S\n";
        let sides = line([300.0, 100.0], [380.0, 100.0]) + &line([300.0, 100.0], [300.0, 180.0]);
        let ends = end(360.0, 100.0, 1.0) + &turned(x, y) + &end(300.0, 160.0, -1.0);
        let numbers = text("30\\260", 364.0, 116.0) + &text("60\\260", 332.0, 156.0);
        let with = line([300.0 + out.0, 100.0 + out.1], [369.28, 140.0]);
        for (is_there, side) in [(true, with.as_str()), (false, "")] {
            let all = read(&(sides.clone() + side + low + high + &ends + &numbers));
            let angles = all.sizes.iter().filter(|s| s.kind == Kind::Angle);
            let found: Vec<bool> = angles.map(|s| !s.points.is_empty()).collect();
            assert_eq!(found, [is_there; 2], "{what}: {:#?}", all.sizes);
        }
    }
}

/// The edge that such an end touches can be a round one, as for a dot.
#[test]
fn a_leader_with_a_wide_end_points_at_its_hole() {
    for (what, end) in ENDS {
        let leader = line([330.0, 200.0], [370.0, 200.0]) + &end(330.0, 200.0, -1.0);
        let note = text("\\33030", 373.0, 196.5);
        let all = read(&(round(300.0, 200.0, 30.0) + &leader + &note));
        others_are_sure(&all);
        let size = all.sizes.iter().find(|s| s.value == Some(30.0));
        let found = size.map(|s| (s.kind, s.fits));
        assert_eq!(found, Some((Kind::Diameter, Some(true))), "{what}");
    }
}

/// The round line of an angle of 90 degrees, 60 points around the corner at (300, 100).
#[test]
fn an_angle_between_wide_ends_is_read() {
    for (what, end) in ENDS {
        let up = [[355.04, 104.96], [364.96, 104.96]].map(|p| line(p, [360.0, 100.0]));
        let at_the_right = match what {
            "an open arrow of 90 degrees" => up.concat(),
            _ => end(360.0, 100.0, 1.0),
        };
        let arc = "360 100 m 360 133.14 333.14 160 300 160 c S\n";
        let sides = line([300.0, 100.0], [380.0, 100.0]) + &line([300.0, 100.0], [300.0, 180.0]);
        let number = text("90\\260", 346.0, 146.0);
        let all = read(&(sides + arc + &at_the_right + &end(300.0, 160.0, -1.0) + &number));
        others_are_sure(&all);
        let size = all.sizes.iter().find(|s| s.kind == Kind::Angle);
        let found = size.map(|s| (s.value, s.fits, s.points.len()));
        assert_eq!(found, Some((Some(90.0), Some(true), 3)), "{what}: {size:?}");
    }
}

/// Without a line that it touches, each of them can be anything.
#[test]
fn a_wide_end_that_touches_nothing_is_none() {
    for (what, end) in ENDS {
        let all = read(&length("70", PLACE, end));
        assert!(!is_at_a_line(&all, "70"), "{what}: {all:#?}");
        others_are_sure(&all);
    }
}

/// What stands at both ends of a line, with a line across each of them, and is no end of it.
#[test]
fn what_only_looks_like_a_wide_end_is_none() {
    let looks: [(&str, End); 10] = [
        ("one narrow filled triangle", |x, y, _| {
            let [a, b, _, d] = bar(x, y, 1.24);
            fill(&[a, d, b])
        }),
        ("a slash that begins at the end of the line", |x, y, way| {
            fill(&bar(x + way * 3.5, y + 3.5, 1.9))
        }),
        ("a filled block", |x, y, _| fill(&bar(x, y, 4.0))),
        // The edges go on, and the line is the middle line of the part or a size up to its point.
        ("two chamfers of 45 degrees", |x, y, way| {
            let back = x - way * 4.96;
            let edge = |up: f64| line([back, y + up], [back - way * 20.0, y + up]);
            open_90(x, y, way) + &edge(4.96) + &edge(-4.96)
        }),
        ("a corner of 90 degrees", |x, y, way| {
            let back = [x - way * 9.92, y];
            let edge = |up: f64| line([x - way * 4.96, y + up], back);
            open_90(x, y, way) + &edge(4.96) + &edge(-4.96)
        }),
        ("the sign of a surface", |x, y, _| {
            line([x, y], [x - 3.0, y + 5.2]) + &line([x, y], [x + 6.0, y + 10.4])
        }),
        ("two strokes of two lengths", |x, y, way| {
            line([x, y], [x - way * 4.96, y + 4.96]) + &line([x, y], [x - way * 7.5, y - 7.5])
        }),
        ("the tail of the sign of a weld", |x, y, way| {
            open_90(x, y, -way)
        }),
        ("a break line", |x, y, way| {
            let (a, b) = ([x - way * 4.96, y + 4.96], [x - way * 4.96, y - 4.96]);
            line(a, [x, y])
                + &line([x, y], b)
                + &line(a, [a[0], y + 30.0])
                + &line(b, [b[0], y - 30.0])
        }),
        // Its strokes run from one edge to the other.
        ("a hatch in two directions", |x, y, way| {
            let edge = |up: f64| line([x, y + up], [x - way * 40.0, y + up]);
            open_90(x, y, way) + &edge(4.96) + &edge(-4.96)
        }),
    ];
    for (what, end) in looks {
        let all = read(&(length("70", PLACE, end) + &cuts(60.0, 200.0, 140.0)));
        assert!(!is_at_a_line(&all, "70"), "{what}: {all:#?}");
        others_are_sure(&all);
    }
}

/// Thousands of filled slivers at one place cost a page none of its sizes.
#[test]
fn a_crowd_of_filled_triangles_costs_no_size() {
    let [a, b, _, d] = bar(300.0, 120.0, 1.24);
    let one_more = length("70", PLACE, open_90) + &cuts(60.0, 200.0, 140.0);
    let all = read(&(fill(&[a, d, b]).repeat(9_000) + &one_more));
    others_are_sure(&all);
    assert!(is_at_a_line(&all, "70"));
}

/// The plate of #577 and #578, 60 x 40 x 10 mm with a hole of 12, drawn by CADCraft.
#[test]
fn the_six_sizes_of_the_plate_are_read() {
    for name in ["plain-tick", "plain-open-90"] {
        let file = format!(
            "{}/../tests/cadcraft/{name}.pdf",
            env!("CARGO_MANIFEST_DIR")
        );
        let page = Drawing::open(std::fs::read(file).unwrap()).unwrap().read(0);
        let all = page.unwrap().sizes().unwrap();
        for value in [60.0, 40.0, 18.0, 15.0, 10.0, 12.0] {
            let size = all.sizes.iter().find(|s| s.value == Some(value));
            let size = size.unwrap_or_else(|| panic!("{name}: no {value}"));
            assert_eq!(size.fits, Some(true), "{name}: {size:?}");
            assert!(!size.points.is_empty(), "{name}: {size:?}");
        }
    }
}
