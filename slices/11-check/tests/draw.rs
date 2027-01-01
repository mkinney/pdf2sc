//! Witnesses for the projector: parts that a person can draw in the head, and what each view of them has to show.

use pdf2sc_check::draw::{Drawn, Frame, cut_open, draw};
use pdf2sc_check::flat::Path;
use pdf2sc_check::geo::FULL;
use pdf2sc_check::part::{Body, Corner, Does, Num, Part, Shape, block, rod};

fn view(bodies: Vec<Body>, frame: Frame) -> Drawn {
    draw(&Part { bodies }.made(&[]), &frame)
}

/// (seen lines, hidden lines, seen rounds, hidden rounds)
fn count(d: &Drawn) -> (usize, usize, usize, usize) {
    let n = |seen: bool, round: bool| {
        d.pieces
            .iter()
            .filter(|p| p.seen == seen && p.path.is_round() == round)
            .count()
    };
    (
        n(true, false),
        n(false, false),
        n(true, true),
        n(false, true),
    )
}

fn lengths(d: &Drawn, seen: bool) -> Vec<f64> {
    let mut all: Vec<f64> = d
        .pieces
        .iter()
        .filter(|p| p.seen == seen)
        .map(|p| (p.path.long() * 1e6).round() / 1e6)
        .collect();
    all.sort_by(f64::total_cmp);
    all
}

fn pushed(axis: usize, corners: &[(f64, f64, f64)], from: f64, to: f64, cut: bool) -> Body {
    let corners = corners
        .iter()
        .map(|&(a, b, r)| Corner {
            at: [Num::fixed(a), Num::fixed(b)],
            round: Num::fixed(r),
        })
        .collect();
    Body {
        shape: Shape::Pushed {
            axis,
            corners,
            from: Num::fixed(from),
            to: Num::fixed(to),
        },
        does: if cut { Does::Cut } else { Does::Add },
    }
}

#[test]
fn a_block_is_four_lines_from_each_side() {
    for frame in [Frame::FRONT, Frame::ABOVE, Frame::RIGHT, Frame::LEFT] {
        let d = view(vec![block(30.0, 20.0, 10.0)], frame);
        assert_eq!(count(&d), (4, 0, 0, 0), "{}: {:?}", frame.name(), d.pieces);
        assert!(!d.cannot);
    }
    assert_eq!(
        lengths(&view(vec![block(30.0, 20.0, 10.0)], Frame::RIGHT), true),
        [10.0, 10.0, 20.0, 20.0]
    );
}

#[test]
fn a_hole_through_a_block_is_a_circle_from_above_and_two_hidden_lines_from_the_front() {
    let bodies = || {
        vec![
            block(30.0, 20.0, 10.0),
            rod(2, [10.0, 8.0], [6.0, 6.0], 0.0, 10.0, true),
        ]
    };
    let above = view(bodies(), Frame::ABOVE);
    assert_eq!(count(&above), (4, 0, 1, 0), "{:?}", above.pieces);
    let round = above.pieces.iter().find(|p| p.path.is_round()).unwrap();
    assert_eq!(round.of, 1);
    assert!(
        matches!(round.path, Path::Arc { c, r, sweep, .. } if (c[0] - 10.0).abs() < 1e-6 && (c[1] - 8.0).abs() < 1e-6 && (r - 3.0).abs() < 1e-9 && sweep == FULL)
    );
    let front = view(bodies(), Frame::FRONT);
    assert_eq!(count(&front), (4, 2, 0, 0), "{:?}", front.pieces);
    assert_eq!(lengths(&front, false), [10.0, 10.0]);
}

#[test]
fn a_hole_that_ends_in_the_block_has_a_hidden_floor() {
    let front = view(
        vec![
            block(30.0, 20.0, 10.0),
            rod(2, [10.0, 8.0], [6.0, 6.0], 4.0, 10.0, true),
        ],
        Frame::FRONT,
    );
    assert_eq!(count(&front), (4, 3, 0, 0), "{:?}", front.pieces);
    assert_eq!(lengths(&front, false), [6.0, 6.0, 6.0]);
}

#[test]
fn a_pin_with_a_head_shows_its_shoulder() {
    let bodies = || {
        vec![
            rod(0, [12.0, 12.0], [24.0, 24.0], 0.0, 18.0, false),
            rod(0, [12.0, 12.0], [16.0, 16.0], 18.0, 48.0, false),
        ]
    };
    let front = view(bodies(), Frame::FRONT);
    // Seven lines: the end of the head is one line from top to bottom, and the shoulder is a part of it.
    assert_eq!(count(&front), (7, 0, 0, 0), "{:?}", front.pieces);
    assert_eq!(
        lengths(&front, true),
        [16.0, 18.0, 18.0, 24.0, 24.0, 30.0, 30.0]
    );
    // From the right the eye sees the thin end and the rim of the head around it.
    assert_eq!(count(&view(bodies(), Frame::RIGHT)), (0, 0, 2, 0));
    // From the left the head hides the thin part.
    assert_eq!(count(&view(bodies(), Frame::LEFT)), (0, 0, 1, 1));
}

#[test]
fn a_cone_is_two_lines_aslant_and_two_circles() {
    let bodies = || vec![rod(0, [10.0, 10.0], [20.0, 10.0], 0.0, 12.0, false)];
    let front = view(bodies(), Frame::FRONT);
    assert_eq!(count(&front), (4, 0, 0, 0), "{:?}", front.pieces);
    assert_eq!(lengths(&front, true), [10.0, 13.0, 13.0, 20.0]);
    assert_eq!(count(&view(bodies(), Frame::RIGHT)), (0, 0, 2, 0));
}

#[test]
fn a_step_shows_its_edge_from_above_and_a_slot_its_round_ends() {
    let step = pushed(
        1,
        &[
            (0.0, 0.0, 0.0),
            (30.0, 0.0, 0.0),
            (30.0, 5.0, 0.0),
            (12.0, 5.0, 0.0),
            (12.0, 10.0, 0.0),
            (0.0, 10.0, 0.0),
        ],
        0.0,
        20.0,
        false,
    );
    assert_eq!(count(&view(vec![step.clone()], Frame::ABOVE)), (5, 0, 0, 0));
    assert_eq!(count(&view(vec![step], Frame::FRONT)), (6, 0, 0, 0));
    let slot = pushed(
        2,
        &[
            (5.0, 6.0, 2.0),
            (20.0, 6.0, 2.0),
            (20.0, 10.0, 2.0),
            (5.0, 10.0, 2.0),
        ],
        0.0,
        10.0,
        true,
    );
    let above = view(vec![block(30.0, 20.0, 10.0), slot.clone()], Frame::ABOVE);
    assert_eq!(count(&above), (6, 0, 2, 0), "{:?}", above.pieces);
    assert!(
        above
            .pieces
            .iter()
            .filter(|p| p.path.is_round())
            .all(|p| (p.path.long() - 2.0 * FULL / 2.0).abs() < 1e-6)
    );
    // From the front: the two ends, where the round turns away, are hidden lines.
    assert_eq!(
        count(&view(vec![block(30.0, 20.0, 10.0), slot], Frame::FRONT)),
        (4, 2, 0, 0)
    );
}

#[test]
fn a_round_corner_of_a_block_is_an_arc_from_above_and_no_line_from_the_front() {
    let plate = pushed(
        2,
        &[
            (0.0, 0.0, 0.0),
            (30.0, 0.0, 0.0),
            (30.0, 20.0, 5.0),
            (0.0, 20.0, 0.0),
        ],
        0.0,
        4.0,
        false,
    );
    assert_eq!(
        count(&view(vec![plate.clone()], Frame::ABOVE)),
        (4, 0, 1, 0)
    );
    // The face runs smoothly into the round: no edge there, and the outline of the view is where the round turns away.
    let front = view(vec![plate], Frame::FRONT);
    assert_eq!(count(&front), (4, 0, 0, 0), "{:?}", front.pieces);
}

#[test]
fn a_section_shows_the_walls_of_a_hole_as_seen_lines() {
    let solid = Part {
        bodies: vec![
            block(30.0, 20.0, 10.0),
            rod(2, [10.0, 8.0], [6.0, 6.0], 0.0, 10.0, true),
        ],
    }
    .made(&[]);
    // The front view looks along y from -y: all with y below 8 is taken away.
    let d = draw(&cut_open(&solid, &Frame::FRONT, -8.0), &Frame::FRONT);
    assert_eq!(count(&d), (6, 0, 0, 0), "{:?}", d.pieces);
}

/// A seat for a screw, 2 wide around its mouth: cut through its axis, the mouth is two lines aslant. Beside the axis it is a curve.
#[test]
fn a_section_through_the_axis_of_a_cone_shows_two_lines_aslant() {
    let solid = Part {
        bodies: vec![
            block(30.0, 20.0, 10.0),
            rod(2, [10.0, 8.0], [6.0, 6.0], 0.0, 10.0, true),
            rod(2, [10.0, 8.0], [6.0, 10.0], 8.0, 10.0, true),
        ],
    }
    .made(&[]);
    let at = |y: f64| draw(&cut_open(&solid, &Frame::FRONT, -y), &Frame::FRONT);
    let d = at(8.0);
    assert!(!d.cannot, "{:?}", d.pieces);
    let slope = 2.0 * 2f64.sqrt();
    let aslant = |l: &&f64| (**l - slope).abs() < 1e-3;
    assert_eq!(lengths(&d, true).iter().filter(aslant).count(), 2);
    assert!(at(7.0).cannot);
}

#[test]
fn a_hole_across_a_round_bar_is_refused() {
    let d = view(
        vec![
            rod(0, [10.0, 10.0], [20.0, 20.0], 0.0, 40.0, false),
            rod(2, [20.0, 10.0], [6.0, 6.0], 0.0, 20.0, true),
        ],
        Frame::FRONT,
    );
    assert!(d.cannot);
    assert!(
        !view(
            vec![
                block(30.0, 20.0, 10.0),
                rod(2, [10.0, 8.0], [6.0, 6.0], 0.0, 10.0, true)
            ],
            Frame::LEFT
        )
        .cannot
    );
}

/// SolidCraft's picture of a part leaves out an edge with a bend of less than 10 degrees, and the look of the builder goes by it.
#[test]
fn an_edge_with_a_slight_bend_may_be_left_out_and_any_other_is_drawn() {
    for tenths in 5..300 {
        let bend = f64::from(tenths) / 10.0;
        if (bend - 10.0).abs() < 0.5 {
            continue;
        }
        let low = 30.0 - 40.0 * bend.to_radians().tan();
        let corners = [
            (0.0, 0.0),
            (100.0, 0.0),
            (100.0, low),
            (60.0, 30.0),
            (0.0, 30.0),
        ];
        let body = pushed(1, &corners.map(|(a, b)| (a, b, 0.0)), 0.0, 50.0, false);
        let above = view(vec![body], Frame::ABOVE);
        let slight = usize::from(bend < 10.0);
        assert_eq!(count(&above).0, 5 - slight, "{bend} degrees");
        assert_eq!(above.slight.len(), slight, "{bend} degrees");
    }
}
