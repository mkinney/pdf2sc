//! A number at a wrong place is never offered as one that fits (#78): on the crowded sheets of tests/sure/make.py, where it
//! was. And a bar of 0.2 to 0.8 points on the paper has its sizes at their places (tests/bars). Original code.

use pdf2sc_reader::Drawing;
use pdf2sc_reader::sizes::{Doubt, Size, Sizes};

fn read(name: &str) -> Sizes {
    let path = format!("{}/../tests/{name}.pdf", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(path).expect("the drawing");
    let page = Drawing::open(bytes).and_then(|d| d.read(0));
    let page = page.unwrap_or_else(|why| panic!("{name}: {why}"));
    page.sizes().expect("its sizes")
}

fn one<'a>(all: &'a Sizes, text: &str) -> &'a Size {
    let found = all.sizes.iter().find(|s| s.text == text);
    found.unwrap_or_else(|| panic!("no {text}: {:?}", all.sizes))
}

#[test]
fn the_digits_of_a_neighbour_are_no_more_decimals() {
    // 30.5 and 17 stand so close that they read as 30.517, and that is as long as the line to a third of a point.
    let all = read("sure/sheets/chain-216");
    let both = one(&all, "30.517");
    let glued = Doubt::Glued("30.5".into(), "17".into());
    assert!(both.doubts.contains(&glued), "{both:?}");
    assert!(both.others.contains(&"30.5".to_string()), "{both:?}");
    assert!(one(&all, "47.5").sure());
}

#[test]
fn two_numbers_that_fit_the_round_of_each_other_ask() {
    let all = read("sure/sheets/rounds-549");
    for (text, other) in [("Ø17.5", "Ø17.7"), ("Ø17.7", "Ø17.5")] {
        let size = one(&all, text);
        let its = Doubt::Swapped(other.into());
        assert!(size.doubts.contains(&its), "{size:?}");
    }
    assert!(one(&all, "Ø20").sure());
}

#[test]
fn two_numbers_at_one_round_ask() {
    let all = read("sure/sheets/rounds-954");
    assert!(!one(&all, "Ø14").sure() && !one(&all, "Ø14.2").sure());
    assert!(one(&all, "Ø13").sure());
}

#[test]
fn two_wrong_lines_do_not_make_a_scale_against_the_title_block() {
    let all = read("sure/sheets/gaps-680");
    let size = one(&all, "18");
    let its = |d: &Doubt| matches!(d, Doubt::OtherScale(said) if said == "1:2");
    assert!(size.doubts.iter().any(its), "{size:?}");
}

#[test]
fn three_of_four_sizes_are_too_few_for_a_scale_against_the_title_block() {
    // Each number of these rows was read at the line above its own, and three of them agree.
    let all = read("sure/sheets/rows-301980");
    let size = one(&all, "316");
    let its = Doubt::OtherScale("1:5".into());
    assert!(size.doubts.contains(&its), "{size:?}");
}

#[test]
fn a_number_in_the_middle_of_the_next_place_asks() {
    // Slashes for arrows: its own place was not found, and the one beside it is as long.
    let all = read("sure/sheets/gaps-301690");
    let size = one(&all, "13.5");
    assert!(size.doubts.contains(&Doubt::Twin), "{size:?}");
    assert!(one(&all, "13").sure() && one(&all, "19.5").sure());
}

#[test]
fn a_detail_with_most_of_the_sizes_has_a_scale_of_its_own() {
    // The title block says 1:2. 3 of 5 sizes fit 4:1, which stands below the detail, and 7 of 11 fit one that stands nowhere.
    for (name, fit) in [("detail-0", 3), ("detail-3", 7)] {
        let all = read(&format!("sure/sheets/{name}"));
        assert_eq!(all.sizes.iter().filter(|s| s.sure()).count(), fit, "{name}");
    }
}

#[test]
fn a_bar_thinner_than_a_point_has_its_sizes_and_none_of_them_is_sure() {
    // 0.57 points on the paper: each small number fits such a line.
    let all = read("bars/sheets/square-0.4mm-1to2-lean");
    let thin = all.sizes.iter().filter(|s| s.text == "0.4");
    let thin: Vec<&Size> = thin.collect();
    assert_eq!(thin.len(), 2, "{:?}", all.sizes);
    for size in thin {
        assert!(
            size.points.len() == 2 && size.fits == Some(true),
            "{size:?}"
        );
        assert!(!size.sure(), "{size:?}");
    }
}

/// No text says a scale, and numbers that were read at the line above their own agree on a wrong one.
#[test]
fn two_wrong_lines_do_not_make_a_scale_where_none_is_said() {
    // In the second sheet all three that have a line are near enough to make the scale, and only two of them are as long as they say.
    for (name, text) in [("unsaid-1638", "69"), ("unsaid-12664", "562")] {
        let all = read(&format!("sure/sheets/{name}"));
        let size = one(&all, text);
        let its = |d: &Doubt| matches!(d, Doubt::WeakScale(2, _));
        assert!(size.doubts.iter().any(its), "{name}: {size:?}");
        assert!(
            all.sizes.iter().all(|s| !s.sure()),
            "{name}: {:?}",
            all.sizes
        );
    }
}
