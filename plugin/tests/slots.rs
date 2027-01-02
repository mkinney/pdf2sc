//! A slot with round ends (#301): its width or the radius of one end says how round both are, and a length can go to its outermost
//! points. All drawings are made up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, Said, across, box_of, down, round};
use common::{asked, built, told};
use pdf2sc_plugin::assume::{Taken, assume, take_all};
use pdf2sc_plugin::build::Stop;
use pdf2sc_plugin::build::plan::{Which, plan_with};
use pdf2sc_plugin::file::{File, Kind, read};
use pdf2sc_plugin::measured::measure;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

/// The upper left corner of the front view, 3 points for a mm.
const X: f64 = 100.0;
const Y: f64 = 100.0;
const MID: f64 = Y + 78.0;

fn at(mm: f64) -> f64 {
    X + 3.0 * mm
}

/// A plate of 98 x 52 x 10 mm with a hole of 12 mm, 20 mm from the left at half height. `slots`: from where to where each slot goes
/// over all, from the left. All are 14 wide, at half height too. The slots have no sizes yet.
fn plate(slots: &[[f64; 2]]) -> Drawing {
    let mut d = Drawing::new();
    d.solid.extend(box_of(X, Y, at(98.0), Y + 156.0));
    d.solid.extend(box_of(480.0, Y, 510.0, Y + 156.0));
    d.arcs.push([at(20.0), MID, 18.0, 0.0, TAU]);
    for way in [18.0, -18.0, 21.0, -21.0] {
        d.dashed.push([480.0, MID + way, 510.0, MID + way]);
    }
    for [from, to] in slots {
        let [a, b] = [at(from + 7.0), at(to - 7.0)];
        for y in [MID - 21.0, MID + 21.0] {
            d.solid.push([a, y, b, y]);
        }
        d.arcs.extend([
            [a, MID, 21.0, FRAC_PI_2, PI],
            [b, MID, 21.0, 3.0 * FRAC_PI_2, PI],
        ]);
    }
    d.sizes.extend([
        across(98.0, X, at(98.0), 310.0),
        down(52.0, Y, Y + 156.0, 60.0),
        across(10.0, 480.0, 510.0, 310.0),
        across(20.0, X, at(20.0), 270.0),
        down(26.0, Y, MID, 80.0),
        round("diameter", 12.0, [at(20.0), MID], 18.0, [0.3, 2.4, 4.5]).words("THRU"),
    ]);
    d
}

/// The one slot from 40 to 84 mm, with these sizes.
fn with(sizes: Vec<Said>) -> Drawing {
    let mut d = plate(&[[40.0, 84.0]]);
    d.sizes.extend(sizes);
    d
}

fn from_left(mm: f64) -> Said {
    across(mm, X, at(mm), 280.0)
}

fn over_all() -> Vec<Said> {
    vec![from_left(40.0), across(44.0, at(40.0), at(84.0), 290.0)]
}

fn middles() -> Vec<Said> {
    vec![from_left(47.0), across(30.0, at(47.0), at(77.0), 290.0)]
}

fn width(mm: f64) -> Said {
    down(mm, MID - 21.0, MID + 21.0, 420.0)
}

/// The radius at the left end.
fn end(mm: f64) -> Said {
    round("radius", mm, [at(47.0), MID], 21.0, [2.2, 3.1, 4.0])
}

const SLOT: &str = "slot 1 in the front view, through";

#[test]
fn a_slot_is_as_round_as_it_is_wide() {
    for mut sizes in [over_all(), middles()] {
        sizes.push(width(14.0));
        let text = told(&with(sizes).file());
        assert!(
            text.starts_with("Will be built: ") && text.contains(SLOT),
            "{text}"
        );
        assert!(!text.contains("Assumed: "), "{text}");
    }
}

#[test]
fn the_radius_of_an_end_says_how_wide_it_is() {
    for sizes in [over_all(), middles()] {
        for radius in [end(7.0), end(7.0).times(2), end(7.0).words("FULL R")] {
            let mut sizes = sizes.clone();
            sizes.push(radius);
            built(&with(sizes).file(), SLOT);
        }
    }
}

#[test]
fn both_have_to_agree() {
    let both = |radius: f64| {
        let mut sizes = over_all();
        sizes.extend([width(14.0), end(radius)]);
        with(sizes).file()
    };
    built(&both(7.0), SLOT);
    asked(&both(8.0), "sizes that do not add up");
    // So do its length and its middles.
    let mut all = [over_all(), middles()].concat();
    all.push(width(14.0));
    built(&with(all.clone()).file(), SLOT);
    all[3].value = 32.0;
    asked(&with(all).file(), "sizes that do not add up");
}

#[test]
fn full_r_alone_says_no_size() {
    let mut d = with([over_all(), vec![width(14.0)]].concat());
    d.notes.push(("FULL R", "other", [at(40.0), MID]));
    let text = told(&d.file());
    assert!(text.contains(SLOT) && !text.contains("FULL R"), "{text}");
    d.sizes.pop();
    asked(&d.file(), "a round without a size");
}

#[test]
fn a_width_for_two_slots_has_to_say_so() {
    let two = |n: u32| {
        let mut d = plate(&[[30.0, 58.0], [66.0, 94.0]]);
        d.sizes.extend([
            from_left(30.0),
            across(28.0, at(30.0), at(58.0), 290.0),
            across(66.0, X, at(66.0), 300.0),
            across(28.0, at(66.0), at(94.0), 290.0),
        ]);
        d.sizes
            .push(round("radius", 7.0, [at(37.0), MID], 21.0, [2.2, 3.1, 4.0]).times(n));
        d.file()
    };
    // Four ends, and nobody says whether the one size is for all of them.
    asked(&two(1), "a size at one of several equal rounds");
    asked(&two(3), "counts more or fewer rounds");
    built(&two(4), "slot 2 in the front view, through");
}

#[test]
fn a_place_without_a_size_stays_a_question() {
    // How far the slot is from the left is missing.
    asked(
        &with(vec![across(44.0, at(40.0), at(84.0), 290.0), width(14.0)]).file(),
        "a place without a size",
    );
    // How long it is, too.
    asked(
        &with(vec![from_left(40.0), width(14.0)]).file(),
        "a place without a size",
    );
}

#[test]
fn a_plate_with_round_ends_is_one_too() {
    // 60 x 20 x 10 mm over all, and nothing in it.
    let link = |high: f64| {
        let mut d = Drawing::new();
        let (a, b, m, r) = (at(10.0), at(50.0), Y + 30.0, 30.0);
        d.solid.extend([[a, Y, b, Y], [a, Y + 60.0, b, Y + 60.0]]);
        d.solid.extend(box_of(480.0, Y, 510.0, Y + 60.0));
        d.arcs
            .extend([[a, m, r, FRAC_PI_2, PI], [b, m, r, 3.0 * FRAC_PI_2, PI]]);
        d.sizes.extend([
            across(60.0, X, at(60.0), 310.0),
            down(high, Y, Y + 60.0, 60.0),
            across(10.0, 480.0, 510.0, 310.0),
        ]);
        d
    };
    built(&link(20.0).file(), "a plate of ");
    // Not as it is drawn: the person has to look at it.
    built(&link(30.0).file(), "not ticked: total_height");
}

/// Forbids to measure on the sheet.
const WORDS: &str = "DO NOT SCALE DRAWING";

/// A plate of 90 x 55 x 12 mm with a slot that is open at its right edge. It is drawn 10 wide, in the middle of the height, and its
/// round begins 50 mm from the left. `wide`: the size across it. `words`: whether the sheet forbids to measure.
fn open_slot(wide: Option<f64>, words: bool) -> File {
    let (mid, r, c) = (Y + 82.5, 15.0, at(55.0));
    let mut d = Drawing::new();
    d.solid.extend([
        [X, Y, at(90.0), Y],
        [X, Y + 165.0, at(90.0), Y + 165.0],
        [X, Y, X, Y + 165.0],
        [at(90.0), Y, at(90.0), mid - r],
        [at(90.0), mid + r, at(90.0), Y + 165.0],
        [c, mid - r, at(90.0), mid - r],
        [c, mid + r, at(90.0), mid + r],
    ]);
    d.arcs.push([c, mid, r, FRAC_PI_2, PI]);
    d.solid.extend(box_of(480.0, Y, 516.0, Y + 165.0));
    for y in [mid - r, mid + r] {
        d.solid.push([480.0, y, 516.0, y]);
    }
    d.sizes.extend([
        across(90.0, X, at(90.0), 310.0),
        down(55.0, Y, Y + 165.0, 60.0),
        across(12.0, 480.0, 516.0, 310.0),
        across(55.0, X, c, 290.0),
        down(27.5, Y, mid, 80.0),
    ]);
    let size = |mm| down(mm, mid - r, mid + r, 420.0);
    d.sizes.extend(wide.map(size));
    if words {
        d.notes.push((WORDS, "other", [300.0, 400.0]));
    }
    let mut file = read(d.file().to_string().as_bytes()).ok().unwrap();
    file.unread = Some(Vec::new());
    file
}

/// Whether a size was taken as half of another one, and not measured.
fn has_half(file: &File) -> bool {
    let is = |by: Option<&str>| by == Some("half of a printed width");
    file.dimensions
        .iter()
        .any(|d| is(d.read_by.name.as_deref()))
}

/// What a yes adds: what it is, its value and its sentence.
type Added = (Kind, f64, String);

/// What a yes to all adds, and what is built then.
fn with_a_yes(file: &mut File) -> Result<(Vec<Added>, String), Stop> {
    let all: Vec<Taken> = measure(file, true)?;
    let one = |t: &Taken| {
        let d = &file.dimensions[t.size];
        assert!(d.doubtful);
        (d.kind, d.value.unwrap(), t.whole.clone())
    };
    let all = all.iter().map(one).collect();
    let (_, why) = take_all(file, true);
    assert!(why.is_none());
    let plan = plan_with(file, Which::None)?;
    // By what they are: a note shifts the places of the sizes behind it.
    let used = plan.sizes.iter().map(|i| &file.dimensions[*i]);
    let used: Vec<_> = used.map(|d| (d.kind, d.value)).collect();
    Ok((all, format!("{:?} {used:?}", plan.will)))
}

#[test]
fn the_end_of_an_open_slot_is_half_as_large_as_it_is_wide_whatever_is_said_about_the_scale() {
    let made = |words: bool| {
        let mut file = open_slot(Some(10.0), words);
        // Not without a yes.
        let why = assume(&mut file, true).err().expect("a question");
        assert_eq!(why.rule, "a round without a size");
        let (all, built) = with_a_yes(&mut file).map_err(|s| s.about).expect("a part");
        (all, built, has_half(&file))
    };
    let plain = made(false);
    assert_eq!(made(true), plain);
    assert!(plain.2);
    let [(Kind::Radius, 5.0, whole)] = plain.0.as_slice() else {
        panic!("{:?}", plain.0);
    };
    assert_eq!(
        whole,
        "No size was read for this radius, in the front view. Its two sides are 10 mm apart on the drawing and run into it, so half of that was taken: 5 mm."
    );
}

#[test]
fn without_its_width_the_end_is_measured_and_the_words_forbid_it() {
    let mut file = open_slot(None, false);
    let (all, _) = with_a_yes(&mut file).map_err(|s| s.about).expect("a part");
    assert!(all.iter().any(|a| a.0 == Kind::Radius && a.1 == 5.0));
    assert!(!has_half(&file));
    let why = with_a_yes(&mut open_slot(None, true)).err();
    let why = why.expect("a question");
    assert_eq!(why.rule, "a round without a size");
    assert!(why.about.contains(WORDS), "{}", why.about);
}
