//! Notes with each size in two units, as texts alone (#418). Original code; all texts are made up.

use super::settle;
use crate::sizes::Unit;
use crate::sizes::doubt::Doubt;
use crate::sizes::reading::Reading;
use crate::sizes::run::Run;
use crate::sizes::words::read_run;

fn read(text: &str, unit: Unit) -> Vec<Reading> {
    read_run(&Run::plain(text), Some(unit))
}

/// The number of the sheet's unit stays, in both orders and in both kinds of brackets.
#[test]
fn one_number_stays_of_each_two() {
    for (text, mm, inch) in [
        ("Ø.35[9] ↧.47[12]", "Ø9 ↧12", "Ø.35 ↧.47"),
        (
            "4X Ø9 [.354] X 12 [.472] DEEP",
            "4X Ø9 X 12 DEEP",
            "4X Ø.354 X .472 DEEP",
        ),
        ("⌴Ø14.0 (.551) ↧6.0 (.236)", "⌴Ø14.0 ↧6.0", "⌴Ø.551 ↧.236"),
        ("CSK Ø.71[18] X 90°", "CSK Ø18 X 90°", "CSK Ø.71 X 90°"),
        (
            "C'BORE Ø.55[14]X.24[6]DEEP",
            "C'BORE Ø14 X6 DEEP",
            "C'BORE Ø.55 X.24 DEEP",
        ),
        (
            "1/4-20 UNC ↧.5 [12.7]",
            "1/4-20 UNC ↧12.7",
            "1/4-20 UNC ↧.5",
        ),
        (".06 [1.5] X 45°", "1.5 X 45°", ".06 X 45°"),
        ("Ø5/8 [15.9] ↧3/8 [9.5]", "Ø15.9 ↧9.5", "Ø5/8 ↧3/8"),
        // Rounded, and cut off: .283 is 7.188.
        ("Ø.283 [7.18] ↧.25 [6]", "Ø7.18 ↧6", "Ø.283 ↧.25"),
        (
            "Ø.35[9] THRU (4 PLCS)",
            "Ø9 THRU (4 PLCS)",
            "Ø.35 THRU (4 PLCS)",
        ),
    ] {
        for (unit, want) in [(Unit::Mm, mm), (Unit::Inch, inch)] {
            let got = settle(text, Some(unit)).map(|s| s.text);
            assert_eq!(got.as_deref(), Some(want), "{text} in {unit}");
        }
    }
}

#[test]
fn what_is_no_such_note_stays_as_it_was() {
    for text in [
        // One size alone: twice.rs and dual.rs.
        "Ø.55[14] THRU",
        "1.000 [25.40]",
        "Ø9 ↧12",
        "4X Ø9 ↧12 (2 PLCS)",
        // Round brackets with another number in them.
        "Ø9 (4) ↧12",
        "Ø9 (.6) ↧12",
        // Three numbers.
        "Ø9 [.354] [.36] ↧12 [.472]",
        // In which unit are these limits?
        "⌴Ø.551 [14] ±.005",
    ] {
        assert!(settle(text, Some(Unit::Mm)).is_none(), "{text}");
    }
}

#[test]
fn each_size_of_the_note_has_its_own_second_number() {
    let reads = read("⌴Ø.55[14] ↧.24[6]", Unit::Mm);
    let [bore, deep] = &reads[..] else {
        panic!("{reads:?}");
    };
    assert_eq!((bore.value, bore.text.as_str()), (Some(14.0), "Ø14"));
    assert!(bore.told.iter().any(|t| t.contains(": .55.")), "{bore:?}");
    assert_eq!(deep.text, "↧6");
    assert!(deep.told.iter().any(|t| t.contains(": .24.")), "{deep:?}");
    assert!(reads.iter().all(|r| r.doubts.is_empty()), "{reads:?}");
}

/// The doubt stands at the size that has it, and only there.
#[test]
fn two_numbers_that_do_not_agree_ask() {
    let is = |r: &Reading| {
        r.doubts
            .iter()
            .any(|d| matches!(d, Doubt::NotTheSame { .. }))
    };
    for unit in [Unit::Mm, Unit::Inch] {
        for (text, wrong) in [
            ("⌴Ø.55[16] ↧.24[6]", [true, false]),
            ("⌴Ø.55[14] ↧.24[8]", [false, true]),
            ("Ø14 [.63] ↧6 [.236]", [true, false]),
            // 6.9 mm is no 6, and .3 is no 6 mm.
            ("⌴Ø14 [.551] ↧6 [.272]", [false, true]),
            ("⌴Ø.55 [14] ↧.3 [6]", [false, true]),
            // The same digits stand in the other size too.
            ("⌴Ø18 [.709] ↧8 [.24]", [false, true]),
            ("⌴Ø.625 [15.88] ↧.25 [8]", [false, true]),
            ("⌴Ø6 [.236] ↧6 [.3]", [false, true]),
            ("⌴Ø6 [.3] ↧6 [.236]", [true, false]),
        ] {
            let got: Vec<bool> = read(text, unit).iter().map(is).collect();
            assert_eq!(got, wrong, "{text} in {unit}");
        }
        assert!(read("CSK Ø.55[16] X 90°", unit).iter().any(is));
    }
}

/// The hole is taken in the unit of its brackets. The depth has only one number, and that can be in the other unit.
#[test]
fn a_depth_with_one_number_asks_when_the_hole_was_turned() {
    let deep = |text: &str, unit| {
        let reads = read(text, unit);
        reads.last().map(|r| r.doubts.clone()).unwrap_or_default()
    };
    assert_eq!(deep("⌴Ø.55[14] ↧.24", Unit::Mm), [Doubt::DepthUnit]);
    assert_eq!(deep("⌴Ø.55[14] X .24 DEEP", Unit::Mm), [Doubt::DepthUnit]);
    assert_eq!(deep("⌴Ø.55[14] ↧.24", Unit::Inch), []);
}

/// Which sizes of the note ask for their unit, by their place in it?
fn open(text: &str, unit: Unit) -> Vec<bool> {
    let is = |r: &Reading| r.doubts.contains(&Doubt::DepthUnit);
    read(text, unit).iter().map(is).collect()
}

/// A number without a second one asks when it is written like those of the other unit, wherever it stands, and else not. A first
/// size without one asks always: the brackets in its note are of another size, and before #418 it was compared with them.
#[test]
fn a_number_alone_that_looks_like_the_other_unit_asks() {
    for (text, unit, want) in [
        ("⌴Ø14 ↧.24 [6]", Unit::Inch, [true, false]),
        ("⌴Ø14 ↧.240 [6.1]", Unit::Inch, [true, false]),
        ("⌴Ø14 [.55] ↧.24", Unit::Mm, [false, true]),
        ("⌴Ø.55 [14] ↧6", Unit::Inch, [false, true]),
        ("Ø9 [.354] ↧12", Unit::Mm, [false, false]),
        ("Ø9.5 ↧12 [.472]", Unit::Mm, [true, false]),
        ("Ø.35 [9] ↧.5", Unit::Inch, [false, false]),
        ("Ø1 [25.4] ↧.5", Unit::Inch, [false, false]),
        // Right behind the sign or the word of a counterbore or a countersink, and before DIA or DRILL.
        ("⌴14 ↧6 [.236]", Unit::Inch, [true, false]),
        ("⌴14 ↧.24[6]", Unit::Inch, [true, false]),
        ("C'BORE 14 X 6 [.236] DEEP", Unit::Inch, [true, false]),
        ("14 C'BORE X 6 [.236] DEEP", Unit::Inch, [true, false]),
        ("9.5 DIA ↧12 [.472]", Unit::Inch, [true, false]),
        ("9.5 DRILL ↧12 [.472]", Unit::Inch, [true, false]),
        ("4X 9.5 DIA ↧12 [.472]", Unit::Inch, [true, false]),
        ("9 X 12 [.472] DEEP", Unit::Inch, [true, false]),
        // As many digits as both others: larger than the mm, or smaller than the inches.
        ("Ø.25 [6.35] ↧19.05", Unit::Inch, [false, true]),
        ("Ø14.0 [.551] ↧0.24", Unit::Mm, [false, true]),
        ("Ø.25 [6.35] ↧2.50", Unit::Inch, [false, false]),
        (".25 [6.3] DIA ↧19.05", Unit::Inch, [false, true]),
        ("⌴Ø14 [.551] ↧0.5", Unit::Mm, [false, false]),
        // Only the sum says that round brackets hold a second unit: before #418 the whole note was a question.
        (".25 (6.3) DIA ↧19.05", Unit::Inch, [false, true]),
        ("⌴Ø14 (.551) ↧6", Unit::Mm, [false, true]),
        // The number of another size has the same digits in it.
        ("⌴Ø.625 [15.88] ↧6", Unit::Inch, [false, true]),
        ("⌴Ø16 [.63] ↧6 [.24]", Unit::Mm, [false, false]),
        // The same number twice, and as often.
        ("6X Ø.250 [6.35] ↧6", Unit::Inch, [false, true]),
        ("⌴6 ↧6 [.236]", Unit::Inch, [true, false]),
        ("⌴Ø6 [.236] ↧6", Unit::Inch, [false, true]),
    ] {
        assert_eq!(open(text, unit), want, "{text} in {unit}");
    }
    // No size of the note: the pitch of a thread, how many, and an angle.
    for text in [
        "M6X1 ↧12 [.472]",
        "1/4-20 UNC ↧12.7 [.5]",
        "4X Ø14 [.551] ↧6 [.236]",
        "Ø14 [.551] ↧6 [.236] (4 PLCS)",
        "CSK Ø18 [.709] X 90°",
    ] {
        assert!(!open(text, Unit::Inch).contains(&true), "{text}");
    }
}

/// Ø1 and 1/2 are two sizes, and 1 1/2 is another one.
#[test]
fn two_numbers_are_never_joined_to_one() {
    for (text, unit) in [
        ("Ø1 [25.4] 1/2 [12.7]", Unit::Inch),
        ("⌴Ø1 [25.4] 1/2 [12.7]", Unit::Inch),
        ("Ø1 [25.4] 1/2 [12.7] THRU", Unit::Inch),
        ("Ø25.4 [1] 12.7 [1/2]", Unit::Inch),
        ("Ø1 [25.4] 1/2 [12.7]", Unit::Mm),
    ] {
        let reads = read(text, unit);
        let is_one = |r: &Reading| r.value == Some(1.5) || r.text.contains("1 1/2");
        assert!(!reads.iter().any(is_one), "{text}: {reads:?}");
        assert!(reads.iter().any(|r| !r.doubts.is_empty()), "{text}");
    }
    // The word says what the second one is.
    for text in [
        "Ø1 [25.4] 1/2 [12.7] DEEP",
        "Ø25.4 [1] 12.7 [1/2] DEEP",
        "Ø1 [25.4] X 1/2 [12.7] DEEP",
    ] {
        let reads = read(text, Unit::Inch);
        let [hole, deep] = &reads[..] else {
            panic!("{text}: {reads:?}");
        };
        assert_eq!(hole.value, Some(1.0), "{text}");
        assert_eq!(deep.text.trim_start_matches("X "), "1/2 DEEP", "{text}");
    }
    let half = settle("Ø1 [25.4] 1/2 DEEP ⌴", Some(Unit::Inch)).map(|s| s.text);
    assert_eq!(half.as_deref(), Some("Ø1 X 1/2 DEEP ⌴"));
}

/// Then all sizes of the note are in the unit of its first number, also when the order changes in it.
#[test]
fn a_sheet_without_a_unit_never_mixes_them() {
    for (text, want) in [
        ("⌴Ø.55[14] ↧6[.24]", "⌴Ø.55 ↧.24"),
        ("⌴Ø14[.55] ↧.24[6]", "⌴Ø14 ↧6"),
        ("Ø.71[18] CSK 82°", "Ø.71 CSK 82°"),
    ] {
        let got = settle(text, None).map(|s| s.text);
        assert_eq!(got.as_deref(), Some(want), "{text}");
    }
    let unit = |text: &str| read_run(&Run::plain(text), None)[0].unit;
    assert_eq!(unit("⌴Ø14[.55] ↧6[.24]"), Some(Unit::Mm));
    // Two numbers that do not agree say none.
    assert_eq!(unit("⌴Ø14[.63] ↧6[.24]"), None);
}

/// 14 mm can also be fourteen of them.
#[test]
fn a_whole_number_in_round_brackets_asks() {
    let reads = read("⌴Ø.55 (14) ↧.24 (6.1)", Unit::Inch);
    assert_eq!(reads[0].doubts, [Doubt::MaybeCount("(14)".into())]);
    assert!(reads[1].doubts.is_empty(), "{reads:?}");
}

#[test]
fn limits_are_those_of_the_number_that_stays() {
    let limits = |r: &Reading| r.tolerance.map(|t| [t.upper, t.lower]);
    let reads = read("Ø.354 ±.005 [9 ±0.13] ↧.5 [12.7]", Unit::Mm);
    assert_eq!(limits(&reads[0]), Some([0.13, -0.13]), "{reads:?}");
    assert!(reads[0].doubts.is_empty(), "{reads:?}");
    for text in [
        "Ø.354 ±.005 [9 ±0.5] ↧.5 [12.7]",
        "Ø.354 ±.005 [9] ↧.5 [12.7]",
    ] {
        let reads = read(text, Unit::Mm);
        let says = |d: &Doubt| matches!(d, Doubt::OtherSays(_));
        assert!(reads[0].doubts.iter().any(says), "{text}: {reads:?}");
    }
}
