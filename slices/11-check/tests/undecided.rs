//! Short strokes in the pen of the edges that can be a dash, a middle line or an edge (undecided.rs): a right part is never called
//! different for them, and what is proven stays as strict as on a sheet without them.
//! Provenance: original code.

mod dashed;

use dashed::{K, dashes, sheet, verdict};
use pdf2sc_check::check::words;
use pdf2sc_check::flat::Path;
use pdf2sc_check::geo::P2;
use pdf2sc_check::given::{Given, Kind, Place, Size, Stroke};
use pdf2sc_check::part::{Body, Corner, Does, Num, Shape, block, rod};
use pdf2sc_check::verdict::{Finding, State, Verdict, Weight};

const CHAINS: [[f64; 4]; 3] = [
    [10.0, 2.0, 2.0, 2.0],
    [12.0, 3.0, 3.0, 3.0],
    [8.0, 2.0, 1.0, 2.0],
];
/// Where the hole stands in the block of 90 x 40 x 50 mm.
const AT: P2 = [30.0, 20.0];

fn drilled(wide: f64) -> Vec<Body> {
    let hole = rod(2, AT, [wide, wide], 0.0, 50.0, true);
    vec![block(90.0, 40.0, 50.0), hole]
}

/// The middle of the hole in the view from above.
fn middle(given: &Given) -> P2 {
    let area = given.views[1].area;
    [area.left + K * AT[0], area.bottom - K * AT[1]]
}

/// The sheet of a block with one hole, whose middle lines are dashes of their own: `over` points over the circle and over the views.
fn with_middles(
    (drawn, part): (&[Body], &[Body]),
    wide: f64,
    (chain, over, pen): (&[f64], f64, f64),
) -> Given {
    let mut given = sheet(drawn, part, pen, true);
    let (c, out) = (middle(&given), K * wide / 2.0 + over);
    let line = |a: P2, b: P2| dashes(Path::Line { a, b }, pen, chain);
    let mut more = line([c[0] - out, c[1]], [c[0] + out, c[1]]);
    more.extend(line([c[0], c[1] - out], [c[0], c[1] + out]));
    for (view, at) in [(0, AT[0]), (2, AT[1])] {
        let a = given.views[view].area;
        let x = a.left + K * at;
        more.extend(line([x, a.top - over], [x, a.bottom + over]));
    }
    given.strokes.extend(more);
    given.sizes.push(Size {
        kind: Kind::Diameter,
        value: Some(wide),
        step: 0.1,
        count: 1,
        view: 1,
        place: Place::Round {
            middle: c,
            radius: K * wide / 2.0,
        },
        from_nothing: false,
        not_to_scale: false,
        words: format!("\u{d8}{wide}"),
    });
    given
}

/// Sentences that are false on the sheet of a right part, whatever their weight.
fn false_sentences(given: &Given, verdict: &Verdict) -> Vec<String> {
    let bad = |f: &&Finding| {
        let line = matches!(
            f,
            Finding::Line { .. } | Finding::Unsure { .. } | Finding::Dashes { .. }
        );
        line || f.weight() == Weight::Ask
    };
    let only = Verdict {
        findings: verdict.findings.iter().filter(bad).cloned().collect(),
        exact: verdict.exact,
    };
    words(given, &only)
}

fn wrong_in(diameters: impl Iterator<Item = f64>, overs: &[f64], pens: &[f64]) -> Vec<String> {
    let mut out = Vec::new();
    for wide in diameters {
        let bodies = drilled(wide);
        for chain in &CHAINS {
            for &over in overs {
                for &pen in pens {
                    let given = with_middles((&bodies, &bodies), wide, (chain, over, pen));
                    let said = false_sentences(&given, &verdict(&given).0);
                    if !said.is_empty() {
                        let style = format!("{chain:?}, {over} over, {pen}");
                        out.push(format!("{wide} mm, {style}: {said:?}"));
                    }
                }
            }
        }
    }
    out
}

/// A part of the class: the diameters at which an earlier rule lost the cross of the hole, and some beside them.
#[test]
fn the_middle_lines_of_a_hole_make_no_difference_at_any_diameter() {
    let some = [
        4.0, 4.5, 5.4, 5.8, 7.1, 7.5, 7.9, 8.0, 8.2, 11.0, 11.1, 14.2, 20.0,
    ];
    let wrong = wrong_in(some.into_iter(), &[3.0, 5.0, 7.0], &[0.5, 0.82, 1.0]);
    assert!(wrong.is_empty(), "{} {wrong:#?}", wrong.len());
}

/// All of it: 4 to 20 mm by 0.1, 9660 sheets. By hand: cargo test --release -p pdf2sc-check --test undecided -- --ignored
#[test]
#[ignore = "the whole class takes some minutes"]
fn the_middle_lines_make_no_difference_in_the_whole_class() {
    let all = (40..=200).map(|n| f64::from(n) / 10.0);
    let wrong = wrong_in(all, &[3.0, 4.0, 5.0, 6.0, 7.0], &[0.5, 0.82, 0.9, 1.0]);
    assert!(wrong.is_empty(), "{} {wrong:#?}", wrong.len());
}

/// What is proven stays as strict: a wrong length and an edge that is not drawn are questions beside such dashes too.
#[test]
fn a_proven_difference_is_a_question_beside_undecided_strokes() {
    for wide in [4.5, 7.9, 8.0, 11.1] {
        let right = drilled(wide);
        let mut longer = right.clone();
        longer[0] = block(91.0, 40.0, 50.0);
        for chain in &CHAINS {
            for pen in [0.82, 0.9, 1.0] {
                let style = (&chain[..], 5.0, pen);
                let given = with_middles((&right, &longer), wide, style);
                let state = verdict(&given).0.state();
                assert_eq!(state, State::Asked, "a length, {wide}, {style:?}");
                let mut given = with_middles((&right, &right), wide, style);
                let top = given.views[0].area.top;
                let on_top = |s: &Stroke| {
                    let at = [0.0, 1.0].map(|t| (s.path.at(t)[1] - top).abs());
                    at.iter().all(|off| *off < 0.01)
                };
                given.strokes.retain(|s| !on_top(s));
                let state = verdict(&given).0.state();
                assert_eq!(state, State::Asked, "an edge, {wide}, {style:?}");
            }
        }
    }
}

/// A block with a notch of 5 x 5 mm in one corner, right through it.
fn notched() -> Vec<Body> {
    let corner = |[x, y]: [f64; 2]| Corner {
        at: [Num::fixed(x), Num::fixed(y)],
        round: Num::fixed(0.0),
    };
    let corners = [[85.0, 0.0], [90.0, 0.0], [90.0, 5.0], [85.0, 5.0]];
    let notch = Body {
        shape: Shape::Pushed {
            axis: 2,
            corners: corners.map(corner).to_vec(),
            from: Num::fixed(0.0),
            to: Num::fixed(50.0),
        },
        does: Does::Cut,
    };
    vec![block(90.0, 40.0, 50.0), notch]
}

/// One side of the notch is drawn as two strokes with a gap. They can be that edge or the dashes of something hidden: this place has no
/// second check, and that is said. It is no question, and not the silence of a part that fits.
#[test]
fn where_only_such_strokes_lie_there_is_no_second_check() {
    let bodies = notched();
    let mut given = sheet(&bodies, &bodies, 1.0, true);
    let area = given.views[1].area;
    let side = [85.0, 5.0].map(|n| K * n);
    let (x, y) = (area.left + side[0], area.bottom - side[1]);
    let is_side = |s: &Stroke| {
        let [a, b] = [0.0, 1.0].map(|t| s.path.at(t));
        let level = [a, b].iter().all(|p| (p[0] - x).abs() < 0.01);
        level && (a[1].min(b[1]) - y).abs() < 0.01 && (a[1].max(b[1]) - area.bottom).abs() < 0.01
    };
    let n = given.strokes.iter().position(is_side).expect("the side");
    let whole = given.strokes.remove(n);
    given.strokes.extend(dashes(whole.path, 1.0, &[6.0, 3.0]));
    let (found, said) = verdict(&given);
    assert_eq!(found.state(), State::Marked, "{said}");
    let of = |f: &&Finding| matches!(f, Finding::InDoubt { view: 1 });
    assert_eq!(found.findings.iter().filter(of).count(), 1, "{said}");
    assert!(
        said.contains("No second check of one place in the top view"),
        "{said}"
    );
    assert!(false_sentences(&given, &found).is_empty(), "{said}");
}

/// However many they are: one mark for a view, and it is no more than a mark.
#[test]
fn a_view_has_one_mark_for_all_its_undecided_strokes() {
    let bodies = drilled(8.0);
    let given = with_middles((&bodies, &bodies), 8.0, (&CHAINS[0], 5.0, 0.9));
    let (found, said) = verdict(&given);
    let of = |view: usize| {
        let all = found.findings.iter();
        all.filter(move |f| matches!(f, Finding::Undecided { view: v, .. } if *v == view))
            .count()
    };
    assert_eq!([0, 1, 2].map(of), [0, 1, 0], "{said}");
    assert!(
        said.contains("short strokes of the top view could not be told apart"),
        "{said}"
    );
    assert_eq!(found.state(), State::Marked, "{said}");
}

/// A note whose letters are strokes as wide as the edges, in rows one above the other: the strokes of some stand in line like dashes. It
/// is not said that they are a hidden line, and the rows are named once.
#[test]
fn letters_in_strokes_are_not_called_a_hidden_line() {
    let bodies = drilled(8.0);
    let mut given = sheet(&bodies, &bodies, 0.5, false);
    let area = given.views[0].area;
    for (row, letter) in (0..5).flat_map(|row| (0..12).map(move |n| (row, n))) {
        let corner = [5.0 + 6.0 * f64::from(letter), 9.0 + 6.4 * f64::from(row)];
        let at = |i: u32| {
            let up = if i.is_multiple_of(2) { 4.4 } else { 0.0 };
            let x = area.right - 90.0 + corner[0] + 0.2 * f64::from(i);
            [x, area.top + corner[1] + up]
        };
        given.strokes.extend((0..20).map(|i| Stroke {
            path: Path::Line {
                a: at(i),
                b: at(i + 1),
            },
            width: 1.0,
            dash: vec![],
        }));
    }
    let (_, said) = verdict(&given);
    assert!(!said.contains("hidden line that the part"), "{said}");
    let rows = said.matches("short strokes in a row where the part has no hidden line");
    assert_eq!(rows.count(), 1, "{said}");
}
