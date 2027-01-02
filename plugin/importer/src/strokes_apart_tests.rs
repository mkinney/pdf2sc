//! Strokes that are put together to a hidden line can leave a sheet without a part that it has as it is drawn (#581). Then it is looked at
//! once more as it is drawn. The plate is the made-up one of `color_tests`. Original code.

use crate::color_tests::with_a_step_in;
use crate::plain_tests::{made, made_from};
use crate::tests::{MODEL, REVIEW, StandIn};
use crate::tried::Answers;
use crate::{Opened, Want, open};
use pdf2sc_plugin::sketches::NO_PART;
use pdf2sc_reader::Drawing;
use serde_json::Value;

/// The plate with a step, its sizes in a thin pen, and in this pen a row of dashes through its front view that nothing of the part explains.
fn sheet() -> Vec<u8> {
    let dash = |i: u32| {
        let x = 105.0 + 9.0 * f64::from(i);
        format!("{x} 160 m {} 160 l S\n", x + 6.0)
    };
    with_a_step_in("0.18 w", 340.0, &(0..10).map(dash).collect::<String>())
}

fn name(want: Want, host: &mut StandIn) -> String {
    let Opened { design, .. } = open(sheet(), "x.pdf", want, host).expect("opened");
    let design: Value = serde_json::from_str(&design).expect("a design");
    design["name"].as_str().unwrap_or_default().to_string()
}

#[test]
fn a_part_of_the_sheet_as_it_is_drawn_is_not_lost() {
    let drawing = Drawing::open(sheet()).expect("a PDF");
    assert!(drawing.read(0).expect("a page").joins_strokes());
    assert!(made(sheet()).is_err(), "the hidden line is not in the part");
    let apart = made_from(sheet(), Answers::default(), |page| {
        page.strokes_apart = true
    });
    let solid = apart.map_err(|why| why.rule).expect("a part").built.solid;
    let given = name(MODEL, &mut StandIn::new(&solid));
    assert!(!given.starts_with(NO_PART), "{given}");
    // Who wants only the sizes gets them, and no part.
    assert!(!name(REVIEW, &mut StandIn::new(&solid)).starts_with("CHECK"));
}
