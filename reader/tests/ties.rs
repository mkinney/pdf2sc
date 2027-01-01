//! Fault-catching tests for slice 7 (ties, #328). Every drawing is made up and its right answer is worked out by hand.
//! Provenance: original code.

mod common;

use common::page::{arc, blank, dim, head, line, one, rect, scaled, text};
use pdf2sc_reader::sizes::{Doubt, Kind};
use std::f64::consts::TAU;

/// `assign.rs` (line 62): a number near two parallel dimension lines of different lengths — one it fits (40 mm on 80 pt
/// at 0.5 mm/pt) and one unlabelled line it does not fit (30 mm on 60 pt).
///
/// Hand-worked answer:
/// - When "40" is slightly closer to the 40 mm line (2 pt away) than to the unlabelled 30 mm line (4 pt away), it
///   belongs to the 40 mm line (`fits == Some(true)`) with a doubt (`OnlyFits` or `AsNear`, since the unlabelled line
///   is nearly as near).
/// - When "40" is closer to the unlabelled 30 mm line (2 pt away) than to the 40 mm line (4 pt away), it must still be
///   given to the 40 mm line it fits (`points` at y = 195, `fits == Some(true)`), marked with `Doubt::OnlyFits`.
#[test]
fn number_near_unlabelled_misfitting_line_keeps_its_only_fits_mark() {
    for (y_text, closer_to_fit, case) in [
        (192.0, true, "closer to fitting line"),
        (190.0, false, "closer to misfitting line"),
    ] {
        let mut page = scaled();
        // Unlabelled 30 mm line (60 pt) at y = 180; 40 mm line (80 pt) at y = 195.
        dim(&mut page, None, 100.0, 180.0, 60.0);
        dim(&mut page, None, 100.0, 195.0, 80.0);
        text(&mut page, "40", [124.0, y_text], 10.0);

        let sizes = page.sizes().unwrap();
        let size = one(&sizes, "40");
        assert_eq!(size.fits, Some(true), "{case}: {size:?}");
        assert!(
            size.points.iter().all(|p| (p[1] - 195.0).abs() < 0.1),
            "{case}: expected 40 mm line at y=195, got {:?}",
            size.points
        );
        let marked = if closer_to_fit {
            size.doubts.contains(&Doubt::OnlyFits) || size.doubts.contains(&Doubt::AsNear(None))
        } else {
            size.doubts.contains(&Doubt::OnlyFits)
        };
        assert!(marked, "{case}: missing expected doubt: {:?}", size.doubts);
        assert!(!size.sure(), "{case}: must not be sure");
    }
}

/// `places.rs` (`at_lines`): an outside-the-frame number standing right at the narrow 16 pt (= 8 mm at 0.5 mm/pt) space
/// between two already-taken dimensions (30 mm and 40 mm). Because that narrow space shares arrows (`beside`) with the
/// taken dimensions, it is NOT in `free`, so `at_lines` recovers the number ONLY when it fits the 8 mm length.
///
/// Hand-worked answer:
/// - "8" (8 mm == 16 pt * 0.5 mm/pt) MUST be recovered as a length on `[160, 358]..[176, 358]` with `fits == Some(true)`
///   and `Doubt::Where("at the edge of the sheet")`.
/// - "99" (99 mm != 8 mm) MUST NOT be turned into a size (stays in `left`).
#[test]
fn outside_number_between_two_dimensions_counts_only_when_it_fits() {
    let build = |label: &str| {
        let mut page = blank();
        rect(&mut page, 20.0, 20.0, 580.0, 360.0);
        dim(&mut page, Some("100"), 60.0, 80.0, 200.0);
        dim(&mut page, Some("50"), 340.0, 80.0, 100.0);
        text(&mut page, "ALL DIMENSIONS IN MM", [60.0, 290.0], 10.0);
        text(&mut page, "TITLE: BLOCK", [420.0, 320.0], 10.0);
        text(&mut page, "DATE: 2026-01-01", [420.0, 340.0], 10.0);
        for (x, long, s) in [(100.0, 60.0, "30"), (176.0, 80.0, "40")] {
            let end = x + long;
            line(&mut page, [x, 358.0], [end, 358.0]);
            line(&mut page, [x, 325.0], [x, 360.0]);
            line(&mut page, [end, 325.0], [end, 360.0]);
            head(&mut page, [x, 358.0], [-1.0, 0.0]);
            head(&mut page, [end, 358.0], [1.0, 0.0]);
            text(&mut page, s, [x + long / 2.0 - 6.0, 354.0], 10.0);
        }
        text(&mut page, label, [162.0, 368.0], 10.0);
        page.sizes().unwrap()
    };

    let fits = build("8");
    let eight = one(&fits, "8");
    assert_eq!((eight.kind, eight.fits), (Kind::Length, Some(true)));
    assert!(
        eight.doubts.iter().any(|d| matches!(d, Doubt::Where(_))),
        "expected Where doubt: {:?}",
        eight.doubts
    );

    let wrong = build("99");
    assert!(
        !wrong.sizes.iter().any(|s| s.text == "99"),
        "99 must not become a size: {:#?}",
        wrong.sizes
    );
    assert!(
        wrong.left.iter().any(|l| l.text == "99"),
        "99 should remain in left: {:#?}",
        wrong.left
    );
}

/// `beside.rs` (`join`): a separate "REF" text standing directly above a length "30" (60 pt = 30 mm at 0.5 mm/pt).
///
/// Hand-worked answer:
/// - "30" takes "REF" as a word beside it and MUST be marked `reference == true` (so it is a reference size, not a driving
///   size, and `!size.sure()`).
#[test]
fn separate_ref_word_beside_a_size_marks_it_as_reference() {
    let mut page = scaled();
    dim(&mut page, Some("30"), 100.0, 200.0, 60.0);
    // Separate text directly above "30" (y = 196, top at 188): baseline at y = 185 keeps them as two runs.
    text(&mut page, "REF", [122.0, 185.0], 10.0);

    let sizes = page.sizes().unwrap();
    let size = one(&sizes, "30");
    assert_eq!(size.fits, Some(true));
    assert!(size.reference, "30 beside REF must be reference: {size:?}");
    assert!(!size.sure(), "reference size must not be sure");
}

/// `join.rs` (`above`): two stacked callout lines of very different widths (one more than twice as wide as the other),
/// where a leader from a circle (Ø10 mm, radius 10 pt at 0.5 mm/pt) with a concentric Ø20 mm circle (radius 20 pt) points
/// to the upper line.
///
/// Hand-worked answer:
/// - Both when the upper line is much shorter than the lower ("Ø10" over "Ø20 COUNTERBORE") and when the upper line is much
///   longer than the lower ("Ø10 THROUGH ALL" over "Ø20"), the shorter line is fully covered horizontally by the longer one,
///   so `above` joins them into one callout and the second diameter inherits the circle (`!points.is_empty()` and
///   `fits == Some(true)` on the concentric Ø20 circle).
#[test]
fn stacked_callout_lines_of_unequal_width_share_their_leader_circle() {
    for (top, bottom, case) in [
        ("Ø10", "Ø20 COUNTERBORE", "short over long"),
        ("Ø10 THROUGH ALL", "Ø20", "long over short"),
    ] {
        let mut page = scaled();
        // Concentric circles at (150, 220): radius 10 pt (Ø10 mm) and radius 20 pt (Ø20 mm).
        arc(&mut page, [150.0, 220.0], 10.0, 0.0, TAU);
        arc(&mut page, [150.0, 220.0], 20.0, 0.0, TAU);
        // Leader from right edge of inner circle (160, 220) to (197, 220), pointing into the upper text line.
        line(&mut page, [160.0, 220.0], [197.0, 220.0]);
        head(&mut page, [160.0, 220.0], [-1.0, 0.0]);
        // Stacked callout lines aligned at x = 200: upper at y = 223.5 (middle ~220), lower 12 pt below at y = 235.5.
        text(&mut page, top, [200.0, 223.5], 10.0);
        text(&mut page, bottom, [200.0, 235.5], 10.0);

        let sizes = page.sizes().unwrap();
        let inner = one(&sizes, "Ø10");
        let outer = one(&sizes, "Ø20");
        assert_eq!(
            (inner.kind, inner.fits),
            (Kind::Diameter, Some(true)),
            "{case}: {inner:?}"
        );
        assert_eq!(
            (outer.kind, outer.fits),
            (Kind::Diameter, Some(true)),
            "{case}: second line should share circle via callout: {outer:?}"
        );
        assert!(
            !outer.points.is_empty(),
            "{case}: expected circle points for Ø20"
        );
    }
}
