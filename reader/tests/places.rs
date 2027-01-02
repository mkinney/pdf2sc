//! Fault-catching tests for slice 6 (places, #328). Every drawing is made up and its right answer is worked out by hand.
//! Provenance: original code.

mod common;

use common::page::{arc, blank, dim, head, line, one, rect, scaled, text};
use pdf2sc_reader::sizes::{Doubt, Kind, State};
use std::f64::consts::{FRAC_PI_4, FRAC_PI_8};

/// `pairs.rs` (`Finder::shared`): two inside dimensions on one line separated by a narrow gap (16 pt = 8 mm at 0.5 mm/pt)
/// between their facing arrows, where the left dimension (60 pt = 30 mm) has either:
/// - a broken line with "30" in its gap (no outer extensions), or
/// - a continuous line extending past its left arrow only (one outer extension, no gap).
///
/// Hand-worked answer:
/// - The facing arrows at x = 160 and x = 176 form a shared outside pair (16 pt = 8 mm) whose tail reaches back along the
///   left dimension line. Because "30" stands at that tail, it fits the 30 mm pair (x = 100..160) only by scale and must
///   carry `Doubt::OnlyFits` (never silently drop its mark and become `sure()`).
#[test]
fn shared_arrow_between_dimensions_keeps_only_fits_mark() {
    // Case 1: broken dimension line with "30" in its gap (x = 124..136), no outer extensions.
    let mut gapped = scaled();
    line(&mut gapped, [100.0, 200.0], [120.0, 200.0]);
    line(&mut gapped, [140.0, 200.0], [160.0, 200.0]);
    for at in [100.0, 160.0] {
        line(&mut gapped, [at, 196.0], [at, 230.0]);
    }
    head(&mut gapped, [100.0, 200.0], [-1.0, 0.0]);
    head(&mut gapped, [160.0, 200.0], [1.0, 0.0]);
    text(&mut gapped, "30", [124.0, 203.5], 10.0);
    dim(&mut gapped, Some("40"), 176.0, 200.0, 80.0);

    let sizes = gapped.sizes().unwrap();
    let size = one(&sizes, "30");
    assert_eq!(size.fits, Some(true), "gapped: {size:?}");
    assert!(
        size.doubts.contains(&Doubt::OnlyFits),
        "gapped: dropped OnlyFits mark: {:?}",
        size.doubts
    );
    assert!(!size.sure(), "gapped: must not be sure");

    // Case 2: unbroken dimension line extending past its left arrow only (x = 70..160, no gap).
    let mut extended = scaled();
    line(&mut extended, [70.0, 200.0], [160.0, 200.0]);
    for at in [100.0, 160.0] {
        line(&mut extended, [at, 196.0], [at, 230.0]);
    }
    head(&mut extended, [100.0, 200.0], [-1.0, 0.0]);
    head(&mut extended, [160.0, 200.0], [1.0, 0.0]);
    text(&mut extended, "30", [124.0, 196.0], 10.0);
    dim(&mut extended, Some("40"), 176.0, 200.0, 80.0);

    let sizes = extended.sizes().unwrap();
    let size = one(&sizes, "30");
    assert_eq!(size.fits, Some(true), "extended: {size:?}");
    assert!(
        size.doubts.contains(&Doubt::OnlyFits),
        "extended: dropped OnlyFits mark: {:?}",
        size.doubts
    );
    assert!(!size.sure(), "extended: must not be sure");
}

/// `angles.rs` (`chains`): a 90° angle arc (true circle centre [160, 120], radius 160, angles 0..PI/2) drawn in two
/// open pieces meeting end-to-end at angle PI/4 whose fitted radii differ by 2 pt (161 pt and 159 pt, centres shifted
/// ~1.08 pt apart so `circles_of` does not merge them, while both stay within 0.09 pt <= OFF of the true circle).
/// The text "90°" (height 8) sits near the midpoint of the arc, ~122 pt (> 14 * 8) from both arrow tips so `bent` does
/// not match it either — only `chains` finds the 90° fan.
///
/// Hand-worked answer:
/// - "90°" is joined to the chained 90° fan (`kind == Angle`, `fits == Some(true)`, 3 points, `sure() == true`).
#[test]
fn chained_angle_arc_in_two_slightly_different_pieces_finds_its_angle() {
    let mut page = scaled();
    let (cx, cy, r) = (160.0_f64, 120.0_f64, 160.0_f64);
    let h = r * FRAC_PI_8.sin();
    let m = r * FRAC_PI_8.cos();
    let piece = |mid_angle: f64, r_piece: f64| {
        let d = (r_piece * r_piece - h * h).sqrt();
        let shift = d - m;
        let pc = [cx - shift * mid_angle.cos(), cy - shift * mid_angle.sin()];
        let half = (h / r_piece).asin();
        (pc, r_piece, mid_angle - half, 2.0 * half)
    };
    let (c1, r1, f1, s1) = piece(FRAC_PI_8, 161.0);
    let (c2, r2, f2, s2) = piece(FRAC_PI_4 + FRAC_PI_8, 159.0);
    arc(&mut page, c1, r1, f1, s1);
    arc(&mut page, c2, r2, f2, s2);
    // Arrow heads at the two ends of the 90° arc, pointing outward along the tangents.
    head(&mut page, [cx + r, cy], [0.0, -1.0]);
    head(&mut page, [cx, cy + r], [-1.0, 0.0]);
    // "90°" right outside the arc midpoint at 45° (122.5 pt from each tip > 14 * 8 = 112 pt).
    let at = [
        cx + (r + 12.0) * FRAC_PI_4.cos(),
        cy + (r + 12.0) * FRAC_PI_4.sin(),
    ];
    text(&mut page, "90°", at, 8.0);

    let sizes = page.sizes().unwrap();
    let angle = one(&sizes, "90°");
    assert_eq!(
        (angle.kind, angle.fits),
        (Kind::Angle, Some(true)),
        "{angle:?}"
    );
    assert_eq!(angle.points.len(), 3, "{angle:?}");
    assert!(angle.sure(), "{:?}", angle.doubts);
}

/// `arrows.rs` (`round_ends`): open-arrow legs (3 pt long, +/- 20° from the arc tangent) attached to the end of:
/// - a tiny-radius arc (radius = 2.5 < 4.0, sweep = 3.0 -> arc length = 7.5 >= 5.0), and
/// - a very short arc (radius = 20.0 >= 4.0, sweep = 0.15 -> arc length = 3.0 < 5.0).
///
/// Hand-worked answer:
/// - Neither arc is large enough to be the round dimension line of an angle, so `arrows_of` must find 0 arrows.
#[test]
fn tiny_or_short_arcs_do_not_produce_open_arrows() {
    let add_arc_with_legs =
        |page: &mut pdf2sc_reader::Page, centre: [f64; 2], radius: f64, sweep: f64| {
            arc(page, centre, radius, 0.0, sweep);
            // Start end is at angle 0: tip = (cx + radius, cy).
            // `round_ends` takes tangent at `turn = min(sweep / 2, 4 / radius)` along `way = [sin(turn), -cos(turn)]`.
            let tip = [centre[0] + radius, centre[1]];
            let turn = (sweep / 2.0).min(4.0 / radius);
            let way = [turn.sin(), -turn.cos()];
            let leg = 3.0;
            for sign in [-1.0_f64, 1.0_f64] {
                let a = sign * 0.35; // ~20 degrees on each side behind `way`
                let back = [-way[0], -way[1]];
                let dir = [
                    back[0] * a.cos() - back[1] * a.sin(),
                    back[0] * a.sin() + back[1] * a.cos(),
                ];
                line(page, tip, [tip[0] + leg * dir[0], tip[1] + leg * dir[1]]);
            }
        };

    for (radius, sweep, case) in [
        (2.5, 3.0, "tiny radius < 4"),
        (20.0, 0.15, "short arc length < 5"),
    ] {
        let mut page = blank();
        add_arc_with_legs(&mut page, [200.0, 200.0], radius, sweep);
        let sizes = page.sizes().unwrap();
        assert!(
            sizes.arrows.is_empty(),
            "{case}: expected no arrows, got {:?}",
            sizes.arrows
        );
    }
}

/// `bare.rs` (`is_beside`): two opposing arrows at x = 100 (pointing left) and x = 280 (pointing right) on y = 200,
/// with a wide 140 pt gap (120..260, wider than 7 * 10 = 70 pt) and bent leaders from each tail to label texts
/// "NOTE A" and "NOTE B".
///
/// Hand-worked answer:
/// - Both arrows lead to texts (`says` is true via `is_beside`) and the 140 pt gap is too wide to be a dimension gap,
///   so the pair is NOT a bare dimension line (`sizes.bare` is empty).
#[test]
fn two_opposing_leaders_to_texts_are_not_a_bare_dimension() {
    let mut page = scaled();
    head(&mut page, [100.0, 200.0], [-1.0, 0.0]);
    line(&mut page, [100.0, 200.0], [120.0, 200.0]);
    line(&mut page, [120.0, 200.0], [120.0, 240.0]);
    text(&mut page, "NOTE A", [122.0, 243.5], 10.0);

    head(&mut page, [280.0, 200.0], [1.0, 0.0]);
    line(&mut page, [260.0, 200.0], [280.0, 200.0]);
    line(&mut page, [260.0, 200.0], [260.0, 240.0]);
    text(&mut page, "NOTE B", [262.0, 243.5], 10.0);

    let sizes = page.sizes().unwrap();
    assert!(
        sizes.bare.is_empty(),
        "leaders must not be bare: {:?}",
        sizes.bare
    );
}

/// `bare.rs` (`Page::is_empty`, line 53): two opposing bent leaders to `"NOTE A"` and `"NOTE B"` at y = 200 from
/// x = 100 to x = 200 (centered 30 pt gap at x = 135..165), with a placed dimension `"20"` (40 pt = 20 mm) standing
/// right above the middle of the gap (x = 144..155, baseline y = 192).
///
/// Hand-worked answer:
/// - With `"20"` covering the middle of the gap (and both arrows leading to notes), there is NO bare dimension line
///   (`sizes.bare` is empty).
#[test]
fn open_gap_covered_by_a_placed_size_is_not_bare() {
    let mut page = scaled();
    head(&mut page, [100.0, 200.0], [-1.0, 0.0]);
    line(&mut page, [100.0, 200.0], [135.0, 200.0]);
    line(&mut page, [135.0, 200.0], [135.0, 250.0]);
    text(&mut page, "NOTE A", [110.0, 253.5], 10.0);

    head(&mut page, [200.0, 200.0], [1.0, 0.0]);
    line(&mut page, [165.0, 200.0], [200.0, 200.0]);
    line(&mut page, [165.0, 200.0], [165.0, 250.0]);
    text(&mut page, "NOTE B", [167.0, 253.5], 10.0);

    // 40 pt (= 20 mm) dimension at y = 181 with its number "20" below it (baseline y = 192, middle x = 150).
    line(&mut page, [130.0, 181.0], [170.0, 181.0]);
    line(&mut page, [130.0, 155.0], [130.0, 185.0]);
    line(&mut page, [170.0, 155.0], [170.0, 185.0]);
    head(&mut page, [130.0, 181.0], [-1.0, 0.0]);
    head(&mut page, [170.0, 181.0], [1.0, 0.0]);
    text(&mut page, "20", [144.0, 192.0], 10.0);

    let covered = page.sizes().unwrap();
    assert_eq!(one(&covered, "20").fits, Some(true));
    assert!(
        covered.bare.is_empty(),
        "open line covered by placed size 20 must not be bare: {:?}",
        covered.bare
    );
}

/// `stepped.rs` (`Shaped::closes`): a "2X 30" dimension (60 pt = 30 mm at 0.5 mm/pt, so 2 mm = 4 pt) over:
/// - Case 1 (`cut == false`): an L-shaped open step of 60 pt x 4 pt (one horizontal side `[100, 250]..[160, 250]` and one
///   4 pt vertical wall at x = 100).
/// - Case 2 (`cut == true`): two long horizontal lines 4 pt apart running past the dimension (`x = 80..180` at y = 250 and
///   y = 254, so `shaped` skips them) closed at both ends by taller vertical walls (`y = 240..265`, so `cut == false` skips
///   them and only `closes(..., cut = true)` finds the 2 x 30 mm band).
///
/// Hand-worked answer:
/// - In both cases a 2 mm x 30 mm feature stands between the ends of "2X 30", so "2X" could mean "2 by 30" and the size
///   MUST carry `Doubt::TimesOrBy(2, "30")`.
#[test]
fn open_step_of_matching_depth_makes_times_or_by_doubtful() {
    let mut open_step = scaled();
    dim(&mut open_step, Some("2X 30"), 100.0, 200.0, 60.0);
    line(&mut open_step, [100.0, 250.0], [160.0, 250.0]);
    line(&mut open_step, [100.0, 250.0], [100.0, 254.0]);

    let sizes = open_step.sizes().unwrap();
    let size = one(&sizes, "30");
    assert_eq!(size.fits, Some(true), "open step: {size:?}");
    assert!(
        size.doubts.contains(&Doubt::TimesOrBy(2, "30".into())),
        "2X 30 over a 2x30 mm step must ask TimesOrBy: {:?}",
        size.doubts
    );

    let mut cut_band = scaled();
    dim(&mut cut_band, Some("2X 30"), 100.0, 200.0, 60.0);
    line(&mut cut_band, [80.0, 250.0], [180.0, 250.0]);
    line(&mut cut_band, [80.0, 254.0], [180.0, 254.0]);
    line(&mut cut_band, [100.0, 240.0], [100.0, 265.0]);
    line(&mut cut_band, [160.0, 240.0], [160.0, 265.0]);

    let sizes = cut_band.sizes().unwrap();
    let size = one(&sizes, "30");
    assert_eq!(size.fits, Some(true), "cut band: {size:?}");
    assert!(
        size.doubts.contains(&Doubt::TimesOrBy(2, "30".into())),
        "2X 30 over a 2x30 mm cut band must ask TimesOrBy: {:?}",
        size.doubts
    );
}

/// `strip.rs` (`apart`): a "3X 30" dimension (60 pt = 30 mm at 0.5 mm/pt, so n = 3 corresponds to 6 pt across).
///
/// Hand-worked answer:
/// - With only a 60 pt x 40 pt (30 x 20 mm) rectangle between its ends (no pair of sides 6 pt apart), "3X 30" is a sure
///   count of 3 (NO `Doubt::TimesOrBy`).
/// - With an earlier horizontal line at y = 210 (`v = 10`) followed by two horizontal sides 6 pt apart at y = 250 and
///   y = 256 (`v = 50` and `v = 56`, no vertical end walls), `apart` must advance past y = 210 and find the 6 pt pair,
///   marking "3X 30" with `Doubt::TimesOrBy(3, "30")`.
#[test]
fn times_or_by_checks_exact_spacing_between_parallel_sides() {
    let mut no_slot = scaled();
    dim(&mut no_slot, Some("3X 30"), 100.0, 200.0, 60.0);
    rect(&mut no_slot, 100.0, 240.0, 160.0, 280.0);
    let sizes = no_slot.sizes().unwrap();
    let count = one(&sizes, "30");
    assert_eq!((count.count, count.fits), (3, Some(true)), "{count:?}");
    assert!(
        !count
            .doubts
            .iter()
            .any(|d| matches!(d, Doubt::TimesOrBy(..))),
        "no 3x30 mm slot exists, must not ask TimesOrBy: {:?}",
        count.doubts
    );

    let mut with_slot = scaled();
    dim(&mut with_slot, Some("3X 30"), 100.0, 200.0, 60.0);
    line(&mut with_slot, [100.0, 210.0], [160.0, 210.0]);
    line(&mut with_slot, [100.0, 250.0], [160.0, 250.0]);
    line(&mut with_slot, [100.0, 256.0], [160.0, 256.0]);
    let sizes = with_slot.sizes().unwrap();
    let slot = one(&sizes, "30");
    assert_eq!(slot.fits, Some(true), "{slot:?}");
    assert!(
        slot.doubts.contains(&Doubt::TimesOrBy(3, "30".into())),
        "3x30 mm parallel sides must ask TimesOrBy: {:?}",
        slot.doubts
    );
}

/// #369: a closed title-block cell holding `SHEET REV` and `1/2` with no `SCALE` anywhere is a sheet number, not a
/// scale; the scale comes from the dimension lines (`State::Lines`, `said == None`). When the cell instead holds
/// `SCALE` and `1/2`, `1/2` stays a stated scale of 1:2 (`ratio == Some([1.0, 2.0])`).
#[test]
fn sheet_rev_cell_fraction_is_not_a_scale_unless_cell_says_scale() {
    let mut sheet_rev = scaled();
    rect(&mut sheet_rev, 320.0, 260.0, 580.0, 380.0);
    line(&mut sheet_rev, [320.0, 330.0], [580.0, 330.0]);
    line(&mut sheet_rev, [460.0, 330.0], [460.0, 380.0]);
    text(&mut sheet_rev, "TITLE: BRACKET", [330.0, 285.0], 10.0);
    text(&mut sheet_rev, "MATERIAL: STEEL", [330.0, 305.0], 10.0);
    text(&mut sheet_rev, "DATE: 2026-01-01", [330.0, 355.0], 10.0);
    text(&mut sheet_rev, "SHEET REV", [470.0, 350.0], 10.0);
    text(&mut sheet_rev, "1/2", [470.0, 370.0], 10.0);

    let sizes = sheet_rev.sizes().unwrap();
    assert_eq!(sizes.scale.state, State::Lines, "{:?}", sizes.scale);
    assert_eq!(sizes.scale.said, None, "{:?}", sizes.scale);

    let mut with_scale = scaled();
    rect(&mut with_scale, 320.0, 260.0, 580.0, 380.0);
    line(&mut with_scale, [320.0, 330.0], [580.0, 330.0]);
    line(&mut with_scale, [460.0, 330.0], [460.0, 380.0]);
    text(&mut with_scale, "TITLE: BRACKET", [330.0, 285.0], 10.0);
    text(&mut with_scale, "MATERIAL: STEEL", [330.0, 305.0], 10.0);
    text(&mut with_scale, "DATE: 2026-01-01", [330.0, 355.0], 10.0);
    text(&mut with_scale, "SHEET REV", [470.0, 345.0], 10.0);
    text(&mut with_scale, "SCALE", [470.0, 358.0], 10.0);
    text(&mut with_scale, "1/2", [470.0, 371.0], 10.0);

    let sizes = with_scale.sizes().unwrap();
    assert_eq!(sizes.scale.ratio, Some([1.0, 2.0]), "{:?}", sizes.scale);
    assert_ne!(sizes.scale.state, State::Lines, "{:?}", sizes.scale);
}
