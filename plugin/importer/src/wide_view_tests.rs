//! A flat shape that fills its sheet, and the frame of a sheet (#385), all the way from a PDF and from a painted picture to the
//! sketches, in mm and in inches. Original code.

use crate::both_tests::common::{self as sheet, Sheet, drawn::round};
use crate::color_tests::{Leads, head, size};
use crate::tests::{MODEL, StandIn, built_from};
use crate::{Opened, open};
use pdf2sc_plugin::sketches::NO_PART;
use pdf2sc_reader::Drawing;
use serde_json::Value;

/// The page is 600 x 400 points.
const FRAME: &str = "8 8 584 384 re S\n";
const TITLE_BLOCK: &str = "440 8 m 440 36 l S 440 36 m 592 36 l S 516 8 m 516 36 l S\n";

/// The note about the unit, and the numbers: wide, high, the place of the hole and its diameter.
struct Said {
    note: &'static str,
    numbers: [&'static str; 5],
    /// How wide and high the plate is, in mm.
    plate: [f64; 2],
}

const SAID: [Said; 2] = [
    Said {
        note: "ALL DIMENSIONS IN MM",
        numbers: ["276", "132", "72", "48", "24"],
        plate: [276.0, 132.0],
    },
    Said {
        note: "ALL DIMENSIONS IN INCHES",
        numbers: ["11.50", "5.50", "3.00", "2.00", "1.00"],
        plate: [292.1, 139.7],
    },
];

/// A plate of 552 x 264 points with a hole.
fn plate(said: &Said) -> String {
    let [wide, high, across, up, hole] = said.numbers;
    let mut out = format!("24 76 552 264 re S\n{}", round(168.0, 172.0, 24.0));
    for (number, ends, from) in [
        (
            wide,
            [[24.0, 50.0], [576.0, 50.0]],
            [[24.0, 76.0], [576.0, 76.0]],
        ),
        (
            high,
            [[540.0, 76.0], [540.0, 340.0]],
            [[540.0, 76.0], [540.0, 340.0]],
        ),
        (
            across,
            [[24.0, 300.0], [168.0, 300.0]],
            [[24.0, 300.0], [168.0, 172.0]],
        ),
        (
            up,
            [[80.0, 76.0], [80.0, 172.0]],
            [[80.0, 76.0], [168.0, 172.0]],
        ),
    ] {
        out += &size(number, ends, from, Leads::Loose);
    }
    let s = 0.5_f64.sqrt();
    let [x, y] = [168.0 + 24.0 * s, 172.0 + 24.0 * s];
    out += &format!("{x} {y} m 250 237 l 262 237 l S\n");
    out + &head([x, y], [-s, -s]) + &sheet::text(&format!("\\330{hole} THRU"), 265.0, 233.5)
}

fn bytes(content: &str, note: &str) -> Vec<u8> {
    let note = sheet::text(note, 30.0, 18.0);
    let sheet = Sheet {
        content: format!("0.72 w {content}{note}"),
        ..Sheet::default()
    };
    sheet.bytes()
}

/// How wide and high each view is that came out as a sketch, in mm. `dots`: to the inch, of a painted picture.
fn sketched(bytes: Vec<u8>, dots: Option<f32>) -> Vec<[f64; 2]> {
    let (bytes, name) = match dots {
        None => (bytes, "x.pdf"),
        Some(dots) => {
            let drawing = Drawing::open(bytes).expect("a PDF");
            let painted = drawing.paint_at(0, None, dots / 72.0).expect("painted");
            let picture = painted.and_then(|p| p.packed()).expect("a picture");
            (picture.png, "x.png")
        }
    };
    let mut host = StandIn::new(&built_from(crate::tests::sheet()).solid);
    let Opened { design, report } = open(bytes, name, MODEL, &mut host).expect("opened");
    let design: Value = serde_json::from_str(&design).expect("a design");
    println!("{report}");
    let title = design["name"].as_str().expect("a name");
    assert!(title.starts_with(NO_PART), "{title}: {report}");
    let features = design["features"].as_array().expect("features").iter();
    let views = features.filter(|f| {
        let name = f["name"].as_str().unwrap_or_default();
        f["type"] == "sketch" && name.ends_with("(no part)")
    });
    views.map(|f| long(&f["sketch"])).collect()
}

fn long(sketch: &Value) -> [f64; 2] {
    let spots = sketch["points"].as_array().expect("points");
    let curves = sketch["curves"].as_array().expect("curves").iter();
    let lines = curves.filter(|c| c["type"] == "line");
    let ends: Vec<&Value> = lines
        .flat_map(|l| [&l["a"], &l["b"]])
        .map(|n| &spots[n.as_u64().expect("a number") as usize]["pos"])
        .collect();
    [0, 1].map(|k| {
        let all = ends.iter().map(|p| p[k].as_f64().expect("a place"));
        all.clone().fold(f64::MIN, f64::max) - all.fold(f64::MAX, f64::min)
    })
}

#[test]
fn a_flat_shape_that_fills_its_sheet_comes_out_as_a_sketch() {
    for said in &SAID {
        for around in ["", FRAME, &format!("{FRAME}{TITLE_BLOCK}")] {
            for dots in [None, Some(200.0)] {
                let all = sketched(bytes(&format!("{around}{}", plate(said)), said.note), dots);
                let near = |k: usize| (all[0][k] / said.plate[k] - 1.0).abs() < 0.01;
                let is_plate = all.len() == 1 && (0..2).all(near);
                assert!(is_plate, "{}, {around}, {dots:?}: {all:?}", said.note);
            }
        }
    }
}

#[test]
fn an_empty_frame_is_no_sketch() {
    for said in &SAID {
        for around in [FRAME, &format!("{FRAME}{TITLE_BLOCK}")] {
            for dots in [None, Some(200.0)] {
                let all = sketched(bytes(around, said.note), dots);
                assert!(all.is_empty(), "{}, {around}, {dots:?}: {all:?}", said.note);
            }
        }
    }
}
