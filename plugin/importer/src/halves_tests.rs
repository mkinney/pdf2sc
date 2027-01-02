//! Two edges beside a round, as the parting line of a collar in two halves: the reader of pictures leaves them as plain lines (#565), and
//! then the person is told of them or asked, whatever their pen is. Original code.

use crate::pictured_tests::{built, page};
use pdf2sc_reader::sizes::Unit;
use pdf2sc_reader::{Page, Pen};

/// The sheet with two plain lines more, from the rim of its largest hole outward: as heavy as the edges, or as its thinnest line.
fn with_halves(is_heavy: bool) -> Page {
    let mut page = page("drawings/15-shop-sheet");
    let of = |n: f64| (n * 1000.0) as i64;
    let rounds = page.arcs.iter().filter(|(a, p)| {
        let is_whole = a.sweep > std::f64::consts::TAU - 0.01;
        is_whole && p.dash == "none"
    });
    let (round, edge) = rounds
        .max_by_key(|(a, p)| (of(p.width), of(a.radius)))
        .expect("a round");
    let pens = page.lines.iter().filter_map(|l| l.1.as_ref());
    let thin = pens.min_by_key(|p| of(p.width)).expect("a line");
    let pen = Pen {
        dash: "none",
        ..if is_heavy { edge } else { thin }.clone()
    };
    let ([x, y], r) = (round.centre, round.radius);
    for side in [-1.0, 1.0] {
        let ends = [r, r + 14.0].map(|s| [x + side * s, y]);
        page.lines.push((ends, Some(pen.clone())));
    }
    page
}

#[test]
fn edges_as_heavy_as_the_outline_give_a_question() {
    let why = built(&with_halves(true), Unit::Inch).err();
    let rule = why.expect("a question").rule;
    assert!(rule.contains("lines inside a view"), "{rule}");
}

#[test]
fn edges_in_another_pen_are_named() {
    let made = built(&with_halves(false), Unit::Inch).map_err(|w| w.rule);
    let made = made.expect("a part with its marks");
    let named =
        "2 lines inside of the view from above, in another width than its edges (if they are edges";
    let is = made.not.iter().any(|n| n.starts_with(named));
    assert!(is && made.can_be_edge, "{:#?}", made.not);
}
