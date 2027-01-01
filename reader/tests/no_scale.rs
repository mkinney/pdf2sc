//! A number of a picture was read from its letters, and only the length of its line can confirm it. Where the lengths of a
//! picture agree on no scale, each of them says so (#163): on a real picture the line of a size beside a number was read as a
//! digit, 10 became 101, and nothing was said, though the line of another 10 on the sheet was just as long. Original code.

mod common;

use common::drawn::{length, round};
use common::with;
use pdf2sc_reader::sizes::{Doubt, Size};

/// The sizes of a sheet, read as the PDF that it is or as a picture of it would be.
fn sizes(content: &str, picture: bool) -> Vec<Size> {
    let mut page = with(content).read().unwrap();
    if picture {
        page.scanned = true;
    }
    page.sizes().unwrap().sizes
}

fn says(all: &[Size]) -> Vec<(&str, bool)> {
    let all = all.iter();
    all.map(|s| (s.text.as_str(), s.doubts.contains(&Doubt::NoScale)))
        .collect()
}

#[test]
fn equal_lines_with_other_numbers_say_so_on_a_picture() {
    let misread = length("10", 60.0, 340.0, 100.0) + &length("101", 300.0, 340.0, 100.0);
    let all = sizes(&misread, true);
    assert_eq!(says(&all), [("10", true), ("101", true)]);
    for size in &all {
        // The general word of a picture comes last.
        assert_eq!(size.doubts.last(), Some(&Doubt::Picture), "{size:?}");
    }
    let said = Doubt::NoScale.to_string();
    assert!(
        said.contains("agree on no scale")
            && said.ends_with("Compare this number with the drawing."),
        "{said}"
    );
    // Two of three agree: then the third one does not fit, as before, and none says this.
    let two_agree = misread.clone() + &length("10", 60.0, 240.0, 100.0);
    let all = sizes(&two_agree, true);
    assert!(says(&all).iter().all(|s| !s.1), "{all:?}");
    let odd = all.iter().find(|s| s.text == "101").unwrap();
    assert!(odd.doubts.contains(&Doubt::DoesNotFit), "{odd:?}");
}

/// On a made-up sheet in inches (`python3 -I tests/sheets/make.py step dots --seed 2`) .625, 2.125 and 2.750 were read without
/// their point. These three agree with each other, and the others are a thousand times off: 625 stood there without a mark.
#[test]
fn numbers_that_lost_their_point_and_agree_say_so() {
    let lost = length("625", 60.0, 340.0, 62.5) + &length("2125", 300.0, 340.0, 212.5);
    let kept = length("1.500", 60.0, 240.0, 150.0);
    let all = sizes(&(lost.clone() + &kept), true);
    assert_eq!(says(&all).len(), 3, "{all:?}");
    assert!(says(&all).iter().all(|s| s.1), "{all:?}");
    // One that is off by something else does not fit, and the others are as sure as before.
    let odd = length("400", 60.0, 240.0, 150.0);
    let all = sizes(&(lost.clone() + &odd), true);
    assert!(says(&all).iter().all(|s| !s.1), "{all:?}");
    // A PDF says nothing of it.
    let all = sizes(&(lost + &kept), false);
    assert!(says(&all).iter().all(|s| !s.1), "{all:?}");
}

/// A length that is read as a diameter without a sign (#301) still has the line of a length: it counts, and says so too.
#[test]
fn a_length_that_became_a_diameter_counts_too() {
    let view = "100 110 60 100 re S\n[12 3 3 3] 0 d 130 100 m 130 220 l S [] 0 d\n";
    let turned = length("30", 100.0, 240.0, 60.0) + view + &round(130.0, 60.0, 30.0);
    let all = sizes(&(turned + &length("101", 300.0, 340.0, 100.0)), true);
    assert_eq!(says(&all).len(), 2, "{all:?}");
    let read = all.iter().find(|s| s.text == "\u{d8}30").unwrap();
    let is_ours = |d: &Doubt| matches!(d, Doubt::AsDiameter(_));
    assert!(read.doubts.iter().any(is_ours), "{read:?}");
    assert!(says(&all).iter().all(|s| s.1), "{all:?}");
}

#[test]
fn a_pdf_and_a_lone_length_say_nothing_of_it() {
    let misread = length("10", 60.0, 340.0, 100.0) + &length("101", 300.0, 340.0, 100.0);
    // The number of a PDF is its text: a drawing that is not to scale is no doubt.
    assert_eq!(
        says(&sizes(&misread, false)),
        [("10", false), ("101", false)]
    );
    // One length has nothing to agree with.
    let alone = length("10", 60.0, 340.0, 100.0);
    assert_eq!(says(&sizes(&alone, true)), [("10", false)]);
    // Lengths that agree have a scale.
    let agree = alone + &length("20", 300.0, 340.0, 200.0);
    assert_eq!(says(&sizes(&agree, true)), [("10", false), ("20", false)]);
}
