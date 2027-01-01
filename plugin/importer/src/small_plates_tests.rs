//! The made-up plates of `small_shapes_tests` (#361), those of `color_tests` and two with a wide side view, and what the importer says of
//! them: as a PDF, as lines that are taken for those of a picture, and as painted pictures. Original code.

use crate::both_tests::common::{self as sheet, drawn::round};
use crate::color_tests::{
    FRAME, Leads, alone_with, built, bytes, head, size, with_a_step, with_a_step_in,
};
use crate::opened::Seen;
use crate::pictured_color_tests::from_edge_to_edge;
use crate::second::Look;
use crate::solid::Solid;
use crate::tests::{MODEL, StandIn};
use crate::{Opened, one_way, open};
use pdf2sc_plugin::sketches::NO_PART;
use pdf2sc_reader::Drawing;
use serde_json::Value;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Way {
    Pdf,
    /// The lines of the PDF, taken for those of a picture.
    Taken,
    /// Painted with so many dots to the inch.
    Painted(u32),
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Plate {
    Step,
    StepNear,
    Across,
    Round,
    /// Its sizes are black too.
    Black,
    /// With a side view that is wide enough for its number, so that a painted picture of it gives a part; and with black sizes at
    /// blue edges.
    Wide,
    Blue,
    /// All in black, with its sizes in a pen of half the width of the edges: two real pens.
    Pens,
}

pub const PLATES: [Plate; 7] = [
    Plate::Step,
    Plate::StepNear,
    Plate::Across,
    Plate::Round,
    Plate::Black,
    Plate::Wide,
    Plate::Blue,
];

impl Plate {
    pub fn sheet(self, more: &str) -> Vec<u8> {
        match self {
            Plate::Step => with_a_step(340.0, more),
            Plate::StepNear => with_a_step(105.0, more),
            Plate::Across => from_edge_to_edge(more),
            Plate::Pens => with_a_step_in("0.18 w", 340.0, more),
            Plate::Round => alone_with("0.6 0 0", 340.0, more),
            Plate::Black => alone_with("0 0 0", 340.0, more),
            Plate::Wide => wide_side(["0 0 0", "0.8 0 0"], more),
            Plate::Blue => wide_side(["0 0 0.8", "0 0 0"], more),
        }
    }

    /// How wide its side view is.
    pub fn deep(self) -> f64 {
        match self {
            Plate::Wide | Plate::Blue => 40.0,
            _ => 20.0,
        }
    }

    pub fn solid(self) -> Solid {
        let of = match self {
            Plate::Step | Plate::StepNear | Plate::Across | Plate::Pens => Plate::Step,
            Plate::Round | Plate::Black => Plate::Round,
            Plate::Wide | Plate::Blue => Plate::Wide,
        };
        built(of.sheet("")).expect("a part").solid
    }

    /// Is a hidden line of its side view so high?
    pub fn hides(self, y: f64) -> bool {
        let [at, r] = match self {
            Plate::Round | Plate::Black | Plate::Wide | Plate::Blue => [200.0, 20.0],
            _ => [175.0, 10.0],
        };
        ((y - at).abs() - r).abs() < 1.0
    }

    /// Is this place in the material of the front view, so far from its edges and its hole?
    pub fn has(self, [x, y]: [f64; 2], far: f64) -> bool {
        let within = |x0: f64, y0: f64, x1: f64, y1: f64| {
            (x0 + far..=x1 - far).contains(&x) && (y0 + far..=y1 - far).contains(&y)
        };
        let (in_it, [a, b, r]) = match self {
            Plate::Round | Plate::Black | Plate::Wide | Plate::Blue => {
                (within(100.0, 150.0, 300.0, 250.0), [200.0, 200.0, 20.0])
            }
            _ => (
                within(100.0, 150.0, 300.0, 200.0) || within(100.0, 150.0, 200.0, 250.0),
                [250.0, 175.0, 10.0],
            ),
        };
        in_it && (x - a).hypot(y - b) > r + far
    }
}

/// The plate with a hole of 20 in its middle, 20 thick. `colors`: those of its edges and of its sizes.
fn wide_side([edges, own]: [&str; 2], more: &str) -> Vec<u8> {
    let plate = "100 150 200 100 re S 380 150 40 100 re S\n[6 3] 0 d 380 180 m 420 180 l S 380 220 m 420 220 l S [] 0 d\n";
    let hole = round(200.0, 200.0, 20.0);
    let mut sizes = String::new();
    for (number, ends, from) in [
        (
            "100",
            [[100.0, 120.0], [300.0, 120.0]],
            [[100.0, 150.0], [300.0, 150.0]],
        ),
        (
            "50",
            [[340.0, 150.0], [340.0, 250.0]],
            [[300.0, 150.0], [300.0, 250.0]],
        ),
        (
            "50",
            [[100.0, 290.0], [200.0, 290.0]],
            [[100.0, 250.0], [200.0, 200.0]],
        ),
        (
            "25",
            [[60.0, 150.0], [60.0, 200.0]],
            [[100.0, 150.0], [200.0, 200.0]],
        ),
        (
            "20",
            [[380.0, 120.0], [420.0, 120.0]],
            [[380.0, 150.0], [420.0, 150.0]],
        ),
    ] {
        sizes += &size(number, ends, from, Leads::Loose);
    }
    let s = 0.5_f64.sqrt();
    let tip = 200.0 + 20.0 * s;
    sizes += &format!("{tip} {tip} m 270 270 l 280 270 l S\n");
    sizes += &(head([tip, tip], [-s, -s]) + &sheet::text("\\33020 THRU", 283.0, 266.5));
    bytes(&format!(
        "{FRAME}{edges} RG {plate}{hole}{own} RG {own} rg {sizes}{more}"
    ))
}

/// What the report says of a sheet, or why there is no part.
pub type Said = Result<Vec<String>, String>;

pub fn said(bytes: Vec<u8>, how: Way, solid: &Solid) -> Said {
    let mut host = StandIn::new(solid);
    let made = match how {
        Way::Pdf => open(bytes, "x.pdf", MODEL, &mut host),
        Way::Taken => {
            let drawing = Drawing::open(bytes).expect("a PDF");
            let mut page = drawing.read(0).expect("a page");
            page.scanned = true;
            let seen = Seen {
                page,
                painted: None,
                pages: 1,
                kind: "png",
            };
            one_way(
                seen,
                &"a".repeat(64),
                Look::default(),
                "x.png",
                MODEL,
                &mut host,
            )
            .map(|made| made.opened)
        }
        Way::Painted(dots) => {
            let drawing = Drawing::open(bytes).expect("a PDF");
            let painted = drawing.paint_at(0, None, dots as f32 / 72.0);
            let picture = painted.expect("painted").and_then(|p| p.packed());
            open(picture.expect("a picture").png, "x.png", MODEL, &mut host)
        }
    };
    let Opened { design, report } = made.map_err(|why| format!("{why:?}"))?;
    let rows = report["items"].as_array().into_iter().flatten();
    let rows: Vec<String> = rows.map(|row| row.to_string()).collect();
    let design: Value = serde_json::from_str(&design).expect("a design");
    // A part that is a guess has another first line in its report, and it is a part all the same.
    let name = design["name"].as_str().unwrap_or_default();
    if name.starts_with(NO_PART) {
        Err(rows.join(" | "))
    } else {
        Ok(rows)
    }
}
