//! Dimension lines and leaders with nothing at their ends, in a PDF with exact lines (#560): each is read and has its doubt, and what
//! only looks like one is none. Original code.

mod common;

use common::drawn::{length, one, round, sizes_of};
use common::{text, with};
use pdf2sc_reader::sizes::{Doubt, Kind, Sizes};

/// How far the extension lines go past the dimension line, in points.
const PAST: f64 = 4.0;

fn line([x, y]: [f64; 2], [u, v]: [f64; 2]) -> String {
    format!("{x} {y} m {u} {v} l S\n")
}

/// Extension lines at `from` and `to`, from `part` to a little past `y`.
fn posts([from, to]: [f64; 2], y: f64, part: f64) -> String {
    let end = y + PAST * (y - part).signum();
    line([from, part], [from, end]) + &line([to, part], [to, end])
}

/// A length over a level line, with the extension lines going down to the part.
fn level(number: &str, [from, to]: [f64; 2], y: f64) -> String {
    let half = 2.5 * number.len() as f64;
    line([from, y], [to, y])
        + &posts([from, to], y, y - 30.0)
        + &text(number, (from + to) / 2.0 - half, y + 2.0)
}

/// The same upright, left of the part.
fn upright(number: &str, x: f64, [from, to]: [f64; 2], part: f64) -> String {
    let mut out = line([x, from], [x, to]);
    for y in [from, to] {
        out += &line([part, y], [x - PAST, y]);
    }
    let at = (from + to) / 2.0 - 2.5 * number.len() as f64;
    out + &format!(
        "BT /F1 10 Tf 0 1 -1 0 {} {at} Tm ({number}) Tj ET\n",
        x - 2.0
    )
}

fn read(content: &str) -> Sizes {
    sizes_of(&with(
        &(content.to_string() + &text("ALL DIMENSIONS IN MM", 400.0, 30.0)),
    ))
}

/// Two lengths that say two points for each millimetre.
fn two() -> String {
    level("100", [60.0, 260.0], 340.0) + &level("50", [340.0, 440.0], 340.0)
}

fn ends(all: &Sizes, number: &str, axis: usize) -> Vec<f64> {
    let mut at: Vec<f64> = (one(all, number).points.iter())
        .map(|p| p[axis].round())
        .collect();
    at.sort_by(f64::total_cmp);
    at
}

/// It fits its line, and has this doubt and no other one.
fn is_marked(all: &Sizes, number: &str) {
    let size = one(all, number);
    assert_eq!(size.doubts, [Doubt::NoArrows], "{number}: {size:#?}");
    assert_eq!(size.fits, Some(true), "{number}");
}

fn is_loose(all: &Sizes, number: &str) {
    assert!(one(all, number).points.is_empty(), "{all:#?}");
}

/// The smallest sheet of the issue, as SolidCraft lays it out: 60 x 40 x 10 with one hole, twice as large as it is.
#[test]
fn a_plate_has_its_six_sizes() {
    let plate = "1.4 w\n100 100 340 226 re S\n100 350 340 40 re S\n0.7 w\n";
    let hole = "1.4 w\n".to_string() + &round(202.0, 185.0, 34.0) + "0.7 w\n";
    // Through the middle, from the far side of the hole.
    let leader = line([168.5, 179.1], [470.0, 232.26]);
    let all = read(
        &(plate.to_string()
            + &hole
            + &leader
            + &text("\u{d8}12 THRU", 474.0, 229.0).replace('\u{d8}', "\\330")
            + &line([100.0, 97.0], [100.0, 36.0])
            + &line([440.0, 97.0], [440.0, 36.0])
            + &line([100.0, 40.0], [440.0, 40.0])
            + &text("60", 265.0, 42.0)
            + &line([100.0, 97.0], [100.0, 56.0])
            + &line([202.0, 140.0], [202.0, 56.0])
            + &line([100.0, 60.0], [202.0, 60.0])
            + &text("18", 146.0, 62.0)
            + &upright("40", 50.0, [100.0, 326.7], 97.0)
            + &upright("15", 76.0, [100.0, 185.0], 97.0)
            + &upright("10", 76.0, [350.0, 390.0], 97.0)),
    );
    assert_eq!(all.sizes.len(), 6, "{all:#?}");
    for (number, kind) in [
        ("60", Kind::Length),
        ("40", Kind::Length),
        ("18", Kind::Length),
        ("15", Kind::Length),
        ("\u{d8}12", Kind::Diameter),
    ] {
        assert_eq!(one(&all, number).kind, kind);
        is_marked(&all, number);
    }
    assert!(!one(&all, "10").points.is_empty());
}

#[test]
fn a_short_size_has_its_number_beside_its_place() {
    // The line goes on to both sides, in two pieces, and the number stands over the longer one.
    let short = line([470.0, 200.0], [500.0, 200.0])
        + &line([500.0, 200.0], [525.0, 200.0])
        + &posts([480.0, 490.0], 200.0, 170.0)
        + &text("5", 510.0, 202.0);
    let all = read(&(two() + &short));
    is_marked(&all, "5");
    assert_eq!(ends(&all, "5", 0), [480.0, 490.0]);
}

#[test]
fn a_chain_and_a_number_in_its_line() {
    let chain = level("30", [60.0, 120.0], 250.0) + &level("45", [120.0, 210.0], 250.0);
    let gap = line([300.0, 250.0], [360.0, 250.0])
        + &line([380.0, 250.0], [440.0, 250.0])
        + &posts([300.0, 440.0], 250.0, 220.0)
        + &text("70", 364.5, 246.5);
    let all = read(&(two() + &chain + &gap));
    for (number, at) in [
        ("30", [60.0, 120.0]),
        ("45", [120.0, 210.0]),
        ("70", [300.0, 440.0]),
    ] {
        is_marked(&all, number);
        assert_eq!(ends(&all, number, 0), at);
    }
}

/// Each number stands level: in the gap of an upright line, and behind the end of a line that is too short for it.
#[test]
fn a_level_number_in_an_upright_line_and_behind_a_line() {
    let gap = line([60.0, 100.0], [60.0, 138.0])
        + &line([60.0, 152.0], [60.0, 190.0])
        + &line([90.0, 100.0], [56.0, 100.0])
        + &line([90.0, 190.0], [56.0, 190.0])
        + &text("45", 54.5, 141.5);
    let behind = line([330.0, 150.0], [376.0, 150.0])
        + &posts([344.0, 360.0], 150.0, 120.0)
        + &text("8", 379.0, 146.5);
    let all = read(&(two() + &gap + &behind));
    is_marked(&all, "45");
    assert_eq!(ends(&all, "45", 0), [60.0, 60.0]);
    is_marked(&all, "8");
    assert_eq!(ends(&all, "8", 0), [344.0, 360.0]);
    // The line stops at its place, and the number beside it is that of something else.
    let all = read(&(two() + &gap + &behind.replace("376", "360").replace("(8)", "(12)")));
    is_marked(&all, "45");
    is_loose(&all, "12");
}

/// Two rows close together: a number with a dimension line of its own above and below is no limit of the other one. Two around the
/// only line are.
#[test]
fn stacked_numbers_are_two_sizes_or_two_limits() {
    let rows = level("93.5", [60.0, 247.0], 250.0) + &level("95.5", [60.0, 251.0], 234.0);
    let all = read(&(two() + &rows));
    is_marked(&all, "93.5");
    is_marked(&all, "95.5");
    let limits = line([60.0, 250.0], [240.0, 250.0])
        + &posts([60.0, 240.0], 250.0, 220.0)
        + &text("90.1", 140.0, 252.0)
        + &text("89.9", 140.0, 240.8);
    let all = read(&(two() + &limits));
    let size = &all.sizes.iter().find(|s| s.text.contains("90.1"));
    assert!(size.is_some_and(|s| !s.sure()), "{all:#?}");
    assert!(!all.sizes.iter().any(|s| s.text == "89.9"), "{all:#?}");
}

/// A line to a radius begins at the middle of its arc or at the arc, and can have a level piece at its number.
#[test]
fn a_leader_ends_at_its_round() {
    let hole = |x: f64, r: f64| round(x, 200.0, r);
    let (x, y) = (300.0 + 20.0 * 0.6, 200.0 + 20.0 * 0.8);
    let bent =
        line([x, y], [x + 30.0, y + 40.0]) + &line([x + 30.0, y + 40.0], [x + 45.0, y + 40.0]);
    let sheet = two()
        + &hole(100.0, 24.0)
        + &line([100.0, 200.0], [150.0, 200.0])
        + &text("R12", 153.0, 196.5)
        + &hole(300.0, 20.0)
        + &bent
        + &text("\\33020", x + 48.0, y + 36.5);
    let all = read(&sheet);
    is_marked(&all, "R12");
    is_marked(&all, "\u{d8}20");
    // A small ring at the end of a leader is another kind of end, and no hole.
    let ring = round(300.0, 200.0, 20.0)
        + &round(322.0, 200.0, 2.0)
        + &line([324.0, 200.0], [360.0, 200.0])
        + &text("\\33020", 363.0, 196.5);
    is_loose(&read(&(two() + &ring)), "\u{d8}20");
    // The line of a diameter does not begin at the middle: that is an extension line, or a centre line.
    let all = read(&sheet.replace("(R12)", "(\\33020)").replace(&bent, ""));
    assert!(
        all.sizes
            .iter()
            .all(|s| s.kind != Kind::Diameter || s.points.is_empty()),
        "{all:#?}"
    );
}

/// Is there a dimension line with arrows, then a line without any is something else.
#[test]
fn not_on_a_sheet_that_has_arrows() {
    let bare = level("70", [60.0, 200.0], 200.0);
    is_marked(&read(&(two() + &bare)), "70");
    let all =
        read(&(length("100", 60.0, 340.0, 200.0) + &length("50", 340.0, 340.0, 100.0) + &bare));
    is_loose(&all, "70");
    assert!(one(&all, "100").sure() && one(&all, "50").sure());
}

/// The size 70 at a line that is none of a dimension, each on a sheet whose other lengths have bare ends.
#[test]
fn what_only_looks_like_a_dimension_line_is_none() {
    let number = text("70", 125.0, 202.0);
    let bar = line([60.0, 200.0], [200.0, 200.0]);
    let (posts, slant) = (posts([60.0, 200.0], 200.0, 170.0), "60 160 m 200 200 l S\n");
    for (what, lines) in [
        (
            "the corner of a part",
            format!("{bar}{}", posts.replace("204", "200")),
        ),
        (
            "a shallow step",
            format!("{bar}{posts}{}", line([60.0, 204.0], [200.0, 204.0])),
        ),
        (
            "a rib from wall to wall",
            format!("{bar}{}", posts.replace("204", "230")),
        ),
        (
            "the row of a table",
            format!(
                "{bar}{}{}",
                posts.replace("204", "212"),
                line([40.0, 212.0], [260.0, 212.0])
            ),
        ),
        (
            "one line goes farther",
            format!("{bar}{}", posts.replacen("204", "209", 1)),
        ),
        (
            "small boxes at its ends",
            format!("{bar}{posts}57 197 6 6 re S\n197 197 6 6 re S\n"),
        ),
        (
            "small boxes before its ends",
            format!("{bar}{posts}60 197 6 6 re S\n194 197 6 6 re S\n"),
        ),
        (
            "only one end",
            format!("{bar}{}", line([60.0, 170.0], [60.0, 204.0])),
        ),
        (
            "it ends before the other line",
            format!("{}{posts}", line([60.6, 200.0], [199.4, 200.0])),
        ),
        (
            "a centre line",
            format!("[12 3 2 3] 0 d\n{bar}[] 0 d\n{posts}"),
        ),
        ("a hidden edge", format!("[4 2] 0 d\n{bar}[] 0 d\n{posts}")),
        (
            "a break line",
            format!("60 200 m 120 200 l 125 206 l 130 194 l 135 200 l 200 200 l S\n{posts}"),
        ),
        (
            "hatching",
            format!("{slant}{}", posts.replace("204", "210")),
        ),
        (
            "open rings",
            format!(
                "{bar}{posts}{}",
                round(60.0, 200.0, 1.5) + &round(200.0, 200.0, 1.5)
            ),
        ),
        (
            "half a slash",
            format!(
                "{bar}{posts}{}",
                line([60.0, 200.0], [64.0, 203.0]) + &line([200.0, 200.0], [204.0, 203.0])
            ),
        ),
    ] {
        let all = read(&(two() + &lines + &number));
        assert!(one(&all, "70").points.is_empty(), "{what}: {all:#?}");
        is_marked(&all, "100");
        is_marked(&all, "50");
    }
    let all = read(&(two() + &bar + &posts + &text("70", 62.0, 202.0)));
    is_loose(&all, "70");
}

/// The straight side of a slot between its two middle lines, and the line of a number in a row from a zero that goes on from it. As in the
/// made-up sheet slotted/zero-edge: there the edge took the number.
#[test]
fn an_edge_is_no_dimension_line() {
    let middles = posts([250.0, 320.0], 200.0, 170.0);
    let edge = format!("1.6 w\n{}0.6 w\n", line([250.0, 200.0], [320.0, 200.0]));
    let on = line([322.0, 200.0], [350.0, 200.0]) + &text("35", 353.0, 196.5);
    let over = text("35", 280.0, 202.0);
    let as_wide = line([250.0, 200.0], [320.0, 200.0]);
    is_marked(&read(&(two() + &as_wide + &middles + &over)), "35");
    for lines in [
        // An edge is wider than the lines of the sizes.
        edge.clone() + &middles + &over,
        edge.replace("320", "322") + &middles + &on,
        // One pen for all: the line goes on too far beside its place.
        line([250.0, 200.0], [380.0, 200.0]) + &middles + &text("35", 383.0, 196.5),
        // One pen for all, and the lines across are middle lines.
        format!("{as_wide}[12 3 2 3] 0 d\n{middles}[] 0 d\n{over}"),
    ] {
        is_loose(&read(&(two() + &lines)), "35");
    }
}

/// A filled round of many corners is a dot (#558): that line has real ends, and a line without any is then something else.
#[test]
fn a_dot_of_many_corners_is_a_real_end() {
    let dots = blot(60.0, 200.0) + &blot(200.0, 200.0);
    let all = read(&(two() + &level("70", [60.0, 200.0], 200.0) + &dots));
    assert_eq!(ends(&all, "70", 0), [60.0, 200.0]);
    assert!(!one(&all, "70").doubts.contains(&Doubt::NoArrows));
    is_loose(&all, "100");
    is_loose(&all, "50");
}

/// A filled round of many corners.
fn blot(x: f64, y: f64) -> String {
    let at = |i: u32| {
        let a = f64::from(i) * std::f64::consts::TAU / 90.0;
        format!("{:.3} {:.3}", x + 1.4 * a.cos(), y + 1.4 * a.sin())
    };
    let all: Vec<String> = (1..90).map(|i| at(i) + " l").collect();
    format!("{} m {} h f\n", at(0), all.join(" "))
}

/// A corner of 45 degrees with a bare length along each side, both 30 away: across two of their ends one meets that corner.
fn corner(angle_at: [f64; 2]) -> Sizes {
    let on = |along: f64, down: f64| {
        let s = std::f64::consts::FRAC_1_SQRT_2;
        [300.0 + s * (along + down), 100.0 + s * (along - down)]
    };
    let slant = line(on(0.0, 30.0), on(60.0, 30.0))
        + &line(on(0.0, 0.0), on(0.0, 30.0 + PAST))
        + &line(on(60.0, 0.0), on(60.0, 30.0 + PAST));
    let [x, y] = on(25.0, 28.0);
    let part = line([120.0, 100.0], [300.0, 100.0]) + &line([300.0, 100.0], on(60.0, 0.0));
    let flat = line([120.0, 70.0], [300.0, 70.0]) + &posts([120.0, 300.0], 70.0, 100.0);
    read(
        &(two()
            + &part
            + &flat
            + &text("90", 205.0, 72.0)
            + &slant
            + &format!("BT /F1 10 Tf 0.70711 0.70711 -0.70711 0.70711 {x} {y} Tm (30) Tj ET\n")
            + &text("45\\260", angle_at[0], angle_at[1])),
    )
}

/// The ends of two lengths can carry an angle: it has the same mark, for its own text and for one that only stands near.
#[test]
fn an_angle_at_the_ends_of_two_lengths_is_marked() {
    for (what, at) in [
        ("between the two ends", [310.0, 52.0]),
        ("that of something in the part", [262.0, 126.0]),
    ] {
        let all = corner(at);
        is_marked(&all, "90");
        is_marked(&all, "30");
        let size = one(&all, "45\u{b0}");
        assert_eq!(size.kind, Kind::Angle, "{what}");
        assert_eq!(size.points.len(), 3, "{what}: {size:#?}");
        assert!(!size.sure(), "{what}: {size:#?}");
        is_marked(&all, "45\u{b0}");
    }
}

/// A number that does not fit the scale of the others is no silent size.
#[test]
fn a_number_that_does_not_fit_says_so() {
    let all = read(&(two() + &level("80", [60.0, 200.0], 200.0)));
    let size = one(&all, "80");
    assert_eq!(size.fits, Some(false));
    assert!(size.doubts.contains(&Doubt::DoesNotFit) && size.doubts.contains(&Doubt::NoArrows));
}
