//! A side that goes aside by less than two places that are told apart is built straight, and the panel says so (#78): the way of a file
//! that was saved from the web page. All sheets are made up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, L, P, across, box_of, down, round};
use common::{built, told};

const SAYS: &str = "a small side is drawn, and the part does not have it: ";
const LOOSE: &str = "the lines of this file are not exact";
const X: f64 = 200.0;
const Y: f64 = 350.0;

/// A bar of 100 x 20 x 20 mm, 3 points for a mm, whose end leans on one side by so many points. `more`: lines of its end view.
fn bar(lean: f64, more: &[L]) -> Drawing {
    let side = X + 360.0;
    let mut d = Drawing::new();
    d.solid.extend(box_of(X, Y, X + 300.0, Y + 60.0));
    d.solid.extend(box_of(X, Y - 120.0, X + 300.0, Y - 60.0));
    let end = [
        [side, Y],
        [side + 60.0 - lean, Y],
        [side + 60.0, Y + 60.0],
        [side, Y + 60.0],
    ];
    d.solid.extend(common::lines_of(&end));
    d.solid.extend(more);
    d.sizes.extend([
        across(100.0, X, X + 300.0, Y + 100.0),
        down(20.0, Y, Y + 60.0, X - 30.0),
        down(20.0, Y - 120.0, Y - 60.0, X - 30.0),
    ]);
    d
}

/// A shaft of 40 x 60 mm, 3 points for a mm, whose right end is thinner by so many points on each side.
fn shaft(thinner: f64) -> Drawing {
    let (m, r, right) = (300.0, 60.0, X + 180.0);
    let mut d = Drawing::new();
    let outline: [P; 4] = [
        [X, m - r],
        [right, m - r + thinner],
        [right, m + r - thinner],
        [X, m + r],
    ];
    d.solid.extend(common::lines_of(&outline));
    d.sizes.push(across(60.0, X, right, m + 100.0));
    d.sizes
        .push(round("diameter", 40.0, [X + 6.0, m], r, [0.3, 2.4, 4.5]));
    d
}

/// Every end of every line so far off, now to one side and now to the other.
fn shaken(mut d: Drawing, off: f64) -> Drawing {
    let mut n = 0_u32;
    for at in d.solid.iter_mut().flatten() {
        n = (n * 7 + 3) % 11;
        *at += off * (f64::from(n) / 5.0 - 1.0);
    }
    d
}

#[test]
fn a_slant_that_is_lost_is_named() {
    let straight = told(&bar(0.0, &[]).file());
    assert!(
        !straight.contains(SAYS) && !straight.contains(LOOSE),
        "{straight}"
    );
    built(&bar(0.1, &[]).file(), SAYS);
    built(&bar(0.02, &[]).file(), SAYS);
    let round = told(&shaft(0.0).file());
    assert!(!round.contains(SAYS), "{round}");
    built(&shaft(0.1).file(), SAYS);
}

#[test]
fn the_rounding_of_a_file_is_no_slant_and_what_stands_out_from_it_is_one() {
    let off = told(&shaken(bar(0.0, &[]), 0.01).file());
    assert!(!off.contains(SAYS) && !off.contains(LOOSE), "{off}");
    built(&shaken(bar(0.1, &[]), 0.01).file(), SAYS);
}

/// A curve that a program draws in straight pieces is nearly level where it turns back.
#[test]
fn the_pieces_of_a_curve_are_no_small_sides() {
    let (cx, cy) = (X + 390.0, Y + 200.0);
    let on = |i: u32| {
        let t = f64::from(i) * std::f64::consts::TAU / 90.0 + 0.004;
        [cx + 30.0 * t.cos(), cy + 20.0 * t.sin()]
    };
    let oval: Vec<P> = (0..90).map(on).collect();
    let text = told(&bar(0.0, &common::lines_of(&oval)).file());
    assert!(!text.contains(SAYS), "{text}");
}

/// The bar whose right side goes from one place to another through these joints.
fn through(mut d: Drawing, low: P, high: P, joints: &[P]) -> Drawing {
    let whole = [low[0], low[1], high[0], high[1]];
    let at = d.solid.iter().position(|l| *l == whole);
    d.solid.remove(at.expect("the side in one line"));
    let all = [&[low][..], joints, &[high][..]].concat();
    let pieces = all.windows(2);
    d.solid
        .extend(pieces.map(|p| [p[0][0], p[0][1], p[1][0], p[1][1]]));
    d
}

/// Where the joints of the leaning side are: how far along it, and how far aside, both as shares of the whole.
fn joints(lean: f64, at: &[P]) -> Vec<P> {
    let place = |[along, aside]: &P| [X + 420.0 - lean + lean * aside, Y + 60.0 * along];
    at.iter().map(place).collect()
}

fn in_pieces(lean: f64, at: &[P]) -> Drawing {
    let (low, high) = ([X + 420.0 - lean, Y], [X + 420.0, Y + 60.0]);
    through(bar(lean, &[]), low, high, &joints(lean, at))
}

/// Joints on the straight line. `by`: 1 for pieces of one length, else they grow.
fn on_line(count: u32, by: f64) -> Vec<P> {
    let share = |i: u32| (f64::from(i) / f64::from(count)).powf(by);
    (1..count).map(|i| [share(i), share(i)]).collect()
}

fn is_named(d: &Drawing, named: bool, about: &str) {
    let text = told(&d.file());
    assert!(text.starts_with("Will be built: "), "{about}: {text}");
    assert_eq!(text.contains(SAYS), named, "{about}: {text}");
}

/// Each piece leans less than what counts as a slant, and four or more of them looked like a curve (#78).
#[test]
fn a_side_in_five_pieces_is_one_side() {
    let d = in_pieces(0.1, &on_line(5, 1.0));
    is_named(&d, true, "five pieces");
}

#[test]
fn a_side_in_pieces_is_judged_by_its_whole_lean() {
    for count in [2, 3, 5, 20] {
        for by in [1.0, 1.7] {
            let at = on_line(count, by);
            for lean in [0.0, 0.02, 0.1] {
                let about = format!("{count} pieces, {by}, {lean}");
                is_named(&in_pieces(lean, &at), lean > 0.0, &about);
            }
            for lean in [0.0, 0.1] {
                let about = format!("{count} pieces, {by}, {lean}, loose");
                is_named(&shaken(in_pieces(lean, &at), 0.01), lean > 0.0, &about);
            }
        }
    }
}

#[test]
fn a_piece_that_is_exactly_level_between_leaning_ones_changes_nothing() {
    let three = vec![[0.33, 0.5], [0.67, 0.5]];
    let five = vec![[0.2, 0.25], [0.4, 0.5], [0.6, 0.5], [0.8, 0.75]];
    for at in [three, five] {
        is_named(&in_pieces(0.02, &at), true, "0.02");
        is_named(&in_pieces(0.1, &at), true, "0.1");
        is_named(&shaken(in_pieces(0.1, &at), 0.01), true, "0.1, loose");
    }
}

/// A stair of five steps, 100 x 20 x 20 mm, whose side leans. In the end view the edge of each step ends on that side and cuts it.
fn stair(lean: f64) -> Drawing {
    let (side, bottom) = (X + 360.0, Y + 60.0);
    let right = |i: u32| X + 120.0 + 45.0 * f64::from(i);
    let level = |i: u32| Y + 12.0 * f64::from(i);
    let steps = (0..5).flat_map(|i| [[right(i), level(i)], [right(i), level(i + 1)]]);
    let front: Vec<P> = [[X, Y]]
        .into_iter()
        .chain(steps)
        .chain([[X, bottom]])
        .collect();
    let mut d = bar(lean, &[]);
    d.solid.drain(..4);
    d.solid.extend(common::lines_of(&front));
    d.solid
        .extend((0..4).map(|i| [right(i), Y - 120.0, right(i), Y - 60.0]));
    let ends = joints(lean, &on_line(5, 1.0));
    d.solid.extend(ends.iter().map(|[x, y]| [side, *y, *x, *y]));
    for i in 0..4 {
        let (off, long) = (30.0 + 15.0 * f64::from(i), 40.0 + 15.0 * f64::from(i));
        d.sizes.push(across(long, X, right(i), Y - 130.0 - off));
        d.sizes.push(down(
            4.0 * f64::from(i + 1),
            Y,
            level(i + 1),
            X - 30.0 - off,
        ));
    }
    through(d, [side + 60.0 - lean, Y], [side + 60.0, bottom], &ends)
}

/// Other lines that end on the side cut it for a program, and not for a person.
#[test]
fn a_side_that_is_cut_by_the_ends_of_other_lines_is_one_side() {
    is_named(&stair(0.0), false, "straight");
    is_named(&stair(0.02), true, "0.02");
    is_named(&stair(0.1), true, "0.1");
    is_named(&shaken(stair(0.0), 0.01), false, "straight, loose");
    is_named(&shaken(stair(0.1), 0.01), true, "0.1, loose");
}

/// The bar whose right side is hollow by so much in its middle: a round in twenty pieces, with its radius when it can be seen.
fn hollow(deep: f64) -> Drawing {
    let r = (900.0 + deep * deep) / (2.0 * deep);
    let (low, high) = ([X + 420.0, Y], [X + 420.0, Y + 60.0]);
    let centre = [X + 420.0 - deep + r, Y + 30.0];
    // From the upper end to the lower one, on the left side of the round.
    let half = (30.0 / r).asin();
    let on = |i: u32| std::f64::consts::PI + half * (1.0 - f64::from(i) / 10.0);
    let place = |i: u32| [centre[0] + r * on(i).cos(), centre[1] + r * on(i).sin()];
    let all: Vec<P> = (1..20).map(place).collect();
    let mut d = through(bar(0.0, &[]), low, high, &all);
    if deep > 1.0 {
        let its = round("radius", r / 3.0, centre, r, [on(5), on(10), on(15)]);
        let wide = across(
            (centre[0] - X - 360.0) / 3.0,
            X + 360.0,
            centre[0],
            Y - 40.0,
        );
        let high = down(10.0, Y, Y + 30.0, X + 340.0);
        d.sizes.extend([its, wide, high]);
    }
    d
}

/// A curve that the part has is no slant, also where its pieces are nearly level, and one that is lost is named.
#[test]
fn a_rounded_side_is_named_only_when_the_part_does_not_have_it() {
    is_named(&hollow(0.1), true, "0.1");
    is_named(&hollow(0.2), true, "0.2");
    is_named(&shaken(hollow(0.1), 0.01), true, "0.1, loose");
    for deep in [3.0, 6.0, 12.0] {
        is_named(&hollow(deep), false, &format!("{deep}"));
        is_named(
            &shaken(hollow(deep), 0.01),
            false,
            &format!("{deep}, loose"),
        );
    }
}

/// The bar with a round corner of 5 mm at the lower end of its leaning side, which goes there through these joints.
fn rounded(lean: f64, at: &[P]) -> Drawing {
    let (side, r) = (X + 360.0, 15.0);
    let (low, high) = ([side + 60.0 - lean, Y], [side + 60.0, Y + 60.0]);
    let [end, bottom] = [[high[0], high[1] - r], [high[0] - r, high[1]]];
    let mut d = bar(lean, &[]);
    d.solid
        .retain(|l| ![[l[0], l[1]], [l[2], l[3]]].contains(&high));
    d.solid.push([low[0], low[1], end[0], end[1]]);
    d.solid.push([bottom[0], bottom[1], side, high[1]]);
    let centre = [bottom[0], end[1]];
    let turn = std::f64::consts::TAU;
    d.arcs.push([centre[0], centre[1], r, 0.0, 0.25 * turn]);
    d.sizes.extend([
        round("radius", 5.0, centre, r, [0.4, 0.8, 1.2]),
        across(15.0, side, centre[0], Y + 100.0),
        down(15.0, Y, centre[1], side - 20.0),
    ]);
    let place = |[along, aside]: &P| [low[0] + lean * aside, Y + (60.0 - r) * along];
    let joints: Vec<P> = at.iter().map(place).collect();
    through(d, low, end, &joints)
}

/// An open round holds the end of a side as another line does.
#[test]
fn a_side_that_ends_at_a_round_corner_is_named() {
    for count in [1, 2, 5, 20] {
        let at = on_line(count, 1.0);
        for lean in [0.0, 0.1] {
            let about = format!("{count} pieces, {lean}");
            is_named(&rounded(lean, &at), lean > 0.0, &about);
            let loose = shaken(rounded(lean, &at), 0.01);
            is_named(&loose, lean > 0.0, &format!("{about}, loose"));
        }
    }
}

/// The builder gives the joints of a flat curve one place up to half a point. Such a curve is named, and a deeper one is a question.
#[test]
fn a_flat_curve_is_named_up_to_where_the_builder_asks() {
    for deep in [0.31, 0.4, 0.48] {
        let d = shaken(hollow(deep), 0.01);
        is_named(&d, true, &format!("{deep}"));
    }
    for deep in [0.55, 0.7] {
        let text = told(&shaken(hollow(deep), 0.01).file());
        let is_asked = !text.starts_with("Will be built: ") && !text.contains(SAYS);
        assert!(is_asked, "{deep}: {text}");
    }
}

/// Points for a mm on a sheet at 1:1.
const MM: f64 = 72.0 / 25.4;

/// A bar of 70 mm at 1:1, so wide and so high in mm, and these lines are its end view.
fn long_bar(wide: f64, end: &[L], off: f64) -> Drawing {
    let (long, high) = (70.0 * MM, wide * MM);
    let mut d = Drawing::new();
    d.solid.extend(box_of(150.0, Y, 150.0 + long, Y + high));
    d.solid
        .extend(box_of(150.0, Y - 90.0, 150.0 + long, Y - 90.0 + high));
    d.sizes.extend([
        across(70.0, 150.0, 150.0 + long, Y + 50.0),
        down(wide, Y, Y + high, 110.0),
        down(wide, Y - 90.0, Y - 90.0 + high, 110.0),
    ]);
    let mut d = shaken(d, off);
    d.solid.extend(end);
    d
}

/// One end of this side is 0.011 points away from the next line, more than the middle line of the file lets expect. The side leans by
/// 0.147, so it does not end in the open. Its bar came out 2.5 % too large without a word.
#[test]
fn a_side_that_leans_much_is_named_also_when_its_ends_are_off_by_more_than_most() {
    let low = Y + 262.835;
    let end = [
        [458.423, 260.001, 461.116, 260.004],
        [461.117, 259.999, 461.264, 262.838],
        [461.256, 262.831, 458.425, 262.832],
        [458.426, 262.839, 458.426, 259.997],
    ];
    let end = end.map(|[a, b, c, d]| [a, low - b, c, low - d]);
    is_named(&long_bar(1.0, &end, 0.003), true, "1 mm");
}

#[test]
fn a_side_that_leans_by_ten_times_what_the_ends_are_off_is_never_lost() {
    // Numbers that look like chance and are the same in each run (Park and Miller).
    let mut seed = 1_u64;
    let mut chance = move |off: f64| {
        seed = seed * 48_271 % 2_147_483_647;
        off * (seed as f64 / 1_073_741_823.5 - 1.0)
    };
    for wide in [1.0, 1.5, 3.0, 4.0] {
        for lean in [0.1, 0.14] {
            for off in [0.0, 0.005, 0.01] {
                for i in 0..40 {
                    let (x, side) = (460.0, 460.0 + wide * MM);
                    let low = Y + wide * MM;
                    let end = [[x, Y], [side - lean, Y], [side, low], [x, low]];
                    let mut d = long_bar(wide, &common::lines_of(&end), 0.0);
                    d.solid
                        .iter_mut()
                        .flatten()
                        .for_each(|at| *at += chance(off));
                    let about = format!("{wide} mm, {lean}, off by {off}, {i}");
                    let text = told(&d.file());
                    let is_built = text.starts_with("Will be built: ");
                    let is_said = text.contains(SAYS) || text.contains(LOOSE);
                    assert!(is_said || !is_built, "{about}: {text}");
                }
            }
        }
    }
}

/// A file with one or two digits after the point draws a slanted side in pieces as a stair.
#[test]
fn a_stair_of_rounded_places_is_one_leaning_side() {
    for step in [0.1, 0.01] {
        for count in [2, 3, 5, 20] {
            for lean in [0.0, 0.1] {
                let mut d = in_pieces(lean, &on_line(count, 1.0));
                for at in d.solid.iter_mut().flatten() {
                    *at = (*at / step).round() * step;
                }
                is_named(&d, lean > 0.0, &format!("{step}, {count} pieces, {lean}"));
            }
        }
    }
}
