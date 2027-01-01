//! What real scans have and clean drawings have not: a made-up sheet for each fault that was found on them (#163). What is on the
//! sheets stands in common/faulty.rs. Original code.
#![cfg(feature = "picture")]

mod common;
#[path = "common/faulty.rs"]
mod faulty;
#[path = "common/worn.rs"]
mod worn;

use faulty::{End, FACES, Made, crowded, length, made, print};
use pdf2sc_reader::Refusal;
use pdf2sc_reader::scan::Shot;
use pdf2sc_reader::sizes::{Doubt, Size, Sizes, Unit};
use worn::{painted, worn};

/// The sheet, painted and worn, as it is read.
fn read(of: &Made, dpi: f64, look: &str) -> Sizes {
    let clean = painted(of.sheet().bytes(), dpi);
    let page = Shot::open(&worn(&clean, look, dpi, 7).png()).and_then(|s| s.read());
    page.and_then(|p| p.sizes_in(Some(Unit::Mm))).unwrap()
}

/// How many of its ten numbers are read right. A wrong one always has a doubt of its own.
fn right(of: &Made, got: &Sizes) -> usize {
    let mut left = of.values();
    for s in &got.sizes {
        match left.iter().position(|v| s.value == Some(*v)) {
            Some(at) => drop(left.remove(at)),
            None => assert!(is_asked(s), "{} {s:?}", of.name),
        }
    }
    10 - left.len()
}

fn is_asked(s: &Size) -> bool {
    s.value.is_none() || s.doubts.iter().any(|d| *d != Doubt::Picture)
}

/// Ten lines of small print stand below ten sizes, whose letters are more than twice as high.
#[test]
fn sizes_are_read_beside_much_small_print() {
    for (name, look) in [("small print", "clean"), ("small print and points", "gray")] {
        let sheet = made(name);
        assert_eq!(right(sheet, &read(sheet, 150.0, look)), 10, "{name}");
    }
}

/// Each height of letters is one more way over all pixels of the sheet, and that time is in the limit too. Without it this sheet was
/// read as if it had room for all three heights. Now the large words are given up, all sizes stay, and the report says where nobody read.
#[test]
fn a_crowded_sheet_has_no_time_for_each_height_and_names_what_it_gives_up() {
    let shot = Shot::open(&painted(crowded(9, 25).bytes(), 300.0).png());
    let page = shot.and_then(|s| s.read()).unwrap();
    let large = page.texts.iter().filter(|t| t.height > 15.0).count();
    assert_eq!(large, 0, "{:?}", page.texts);
    let sizes = page.sizes_in(Some(Unit::Mm)).unwrap();
    assert_eq!(right(made("small print and points"), &sizes), 10);
    let said = page.asides(&sizes).into_iter().map(|a| a.text);
    let said = said.collect::<Vec<_>>().join("\n");
    assert!(said.contains("could not be read: at the"), "{said}");
}

/// Signs of a script that nobody taught to the reader, as large as the sizes: the report says where they are.
#[test]
fn letters_that_nobody_read_are_named_with_their_place() {
    let mut sheet = made("plain").sheet();
    let quiet = asides(&sheet);
    assert!(!quiet.contains("could not be read"), "{quiet}");
    for x in [520.0, 531.0] {
        let [a, b, c] = [x + 3.5, x + 7.0, x + 9.0];
        sheet.content += &format!("1 w {x} 500 m {a} 508 l {b} 500 l S {x} 508 m {b} 508 l S\n");
        sheet.content += &format!("{a} 508 m {a} 500 l {c} 504 l S\n");
    }
    let said = asides(&sheet);
    let want = "could not be read: at the top right.";
    assert!(said.contains(want), "{said}");
}

/// An old scan in black and white, with sixty specks for each square inch: some are as large as a point.
#[test]
fn sizes_are_read_among_specks() {
    for (name, dpi, least) in [
        ("plain", 200.0, 7),
        ("small print and points", 300.0, 7),
        ("slashes", 200.0, 8),
    ] {
        let sheet = made(name);
        assert!(right(sheet, &read(sheet, dpi, "specks")) >= least, "{name}");
    }
}

/// With far too many of them it is refused, and the sentence says what to do.
#[test]
fn a_scan_that_is_full_of_specks_says_what_to_do() {
    let clean = painted(made("plain").sheet().bytes(), 200.0);
    let scan = clean.specked(9000.0, 200.0, 2, 7);
    let shot = Shot::open(&scan.png());
    let why = shot.and_then(|s| s.read()).err().map(|e| e.to_string());
    assert!(why.is_some_and(|w| w.contains("Scan it again")));
}

/// An A3 sheet at 300 dpi has more pixels than are worked on. Halved, its letters would be 7 pixels high.
#[test]
fn a_large_sheet_is_not_halved() {
    let small = Made {
        size: 5.0,
        ..*made("points without a scale")
    };
    let mut sheet = small.sheet();
    sheet.box_ = "0 0 1190 842";
    let shot = Shot::open(&painted(sheet.bytes(), 300.0).png());
    let page = shot.and_then(|s| s.read()).unwrap();
    assert!(right(&small, &page.sizes_in(Some(Unit::Mm)).unwrap()) >= 9);
}

/// When a shaded picture is taken out, the pieces behind it keep their numbers: a sign that is no letter by its size stays.
#[test]
fn a_tolerance_is_read_below_a_shaded_picture() {
    let mut sheet = made("plain").sheet();
    sheet.content = format!("0.6 w q 1 0 0 1 0 250 cm {FACES} Q\n");
    for (i, number) in ["40", "62", "85", "96"].into_iter().enumerate() {
        let text = format!("{number} \\2610.2");
        let at = [60.0, 400.0 - 60.0 * i as f64];
        sheet.content += &length(&text, at, 200.0, End::Head(7.0, 2.4), 10.0);
    }
    let shot = Shot::open(&painted(sheet.bytes(), 200.0).png());
    let page = shot.and_then(|s| s.read()).unwrap();
    let got = page.sizes_in(Some(Unit::Mm)).unwrap();
    let mut all: Vec<_> = got
        .sizes
        .iter()
        .map(|s| (s.value, s.tolerance.map(|t| t.upper)))
        .collect();
    all.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let want = [40.0, 62.0, 85.0, 96.0].map(|v| (Some(v), Some(0.2)));
    assert_eq!(all, want);
}

/// What the report says besides the sizes.
fn asides(sheet: &common::Sheet) -> String {
    let shot = Shot::open(&painted(sheet.bytes(), 150.0).png());
    let page = shot.and_then(|s| s.read()).unwrap();
    let sizes = page.sizes_in(Some(Unit::Mm)).unwrap();
    let all = page.asides(&sizes).into_iter().map(|a| a.text);
    all.collect::<Vec<_>>().join("\n")
}

/// Heads that are wider than long, slashes, dots, and lines that only end: those ask, as an edge of the part looks the same.
#[test]
fn lines_that_end_without_slim_arrows_have_their_sizes() {
    let wide = Made {
        name: "very wide heads",
        ends: End::Head(3.2, 5.4),
        ..*made("plain")
    };
    let all = [&wide, made("slashes"), made("dots"), made("bare")];
    for (sheet, look) in all.into_iter().zip(["clean", "gray", "noise", "tilt"]) {
        let got = read(sheet, 200.0, look);
        assert!(right(sheet, &got) >= 9, "{}: {got:?}", sheet.name);
        let asks = got.sizes.iter().filter(|s| is_asked(s)).count();
        assert!(sheet.name != "bare" || asks == got.sizes.len(), "{got:?}");
    }
}

/// The rows of a title block go from line to line with a text over their middle, as a dimension line without arrows does. Taken for one,
/// a row was a size without a number, and a part whose last length no size says was not built for it.
#[test]
fn the_rows_of_a_table_are_no_dimension_lines() {
    for cells in [["OUTLINE", "MM", "PART"], ["12", "40", "7"]] {
        let mut sheet = made("bare").sheet();
        for y in [20.0, 37.0, 54.0, 71.0] {
            sheet.content += &format!("300 {y} m 550 {y} l S\n");
        }
        for x in [300.0, 425.0, 550.0] {
            sheet.content += &format!("{x} 20 m {x} 71 l S\n");
        }
        for (k, cell) in cells.into_iter().enumerate() {
            sheet.content += &print("NOTE", 304.0, 24.0 + 17.0 * k as f64, 8.0);
            sheet.content += &print(cell, 429.0, 24.0 + 17.0 * k as f64, 8.0);
        }
        let shot = Shot::open(&painted(sheet.bytes(), 170.0).png());
        let page = shot.and_then(|s| s.read()).unwrap();
        // The rows are longer than each size of this sheet.
        let long = 220.0 * page.width / 600.0;
        let in_table = |ends: &&[[f64; 2]; 2]| (ends[0][0] - ends[1][0]).abs() > long;
        let rows: Vec<_> = page.bare.iter().filter(in_table).collect();
        assert!(rows.is_empty(), "{cells:?}: {rows:?}");
        assert!(page.bare.len() >= 9, "{:?}", page.bare);
    }
}

/// At 100 dpi the point of small letters has a pixel or two. It is read, or the size asks: 95.6 is never a plain 956.
#[test]
fn a_small_decimal_point_is_read_or_asked_about() {
    let sheet = made("points without a scale");
    for (look, least) in [("clean", 7), ("tilt", 4)] {
        assert!(right(sheet, &read(sheet, 100.0, look)) >= least, "{look}");
    }
}

/// 1 3/4 with small digits above each other: the bar between them is what makes them a fraction.
#[test]
fn a_small_stacked_fraction_is_one_number() {
    let mut sheet = made("plain").sheet();
    sheet.content = String::from("0.6 w 1.4 w 60 180 180 60 re S 0.6 w\n");
    let numbers = [("1", "3", "4"), ("2", "1", "2"), ("3", "5", "8")];
    for (i, (whole, above, below)) in numbers.into_iter().enumerate() {
        let (y, long) = (470.0 - 60.0 * i as f64, [105.0, 150.0, 217.5][i]);
        sheet.content += &length("", [60.0, y], long, End::Head(7.0, 2.4), 10.0);
        let x = 60.0 + long / 2.0;
        sheet.content +=
            &(print(whole, x - 6.0, y + 6.0, 10.0) + &print(above, x + 1.0, y + 10.5, 6.5));
        sheet.content += &print(below, x + 1.0, y + 3.0, 6.5);
        sheet.content += &format!("{} {} m {} {} l S\n", x, y + 9.0, x + 5.6, y + 9.0);
    }
    let shot = Shot::open(&painted(sheet.bytes(), 200.0).png());
    let page = shot.and_then(|s| s.read()).unwrap();
    let got = page.sizes_in(Some(Unit::Inch)).unwrap();
    let mut all: Vec<_> = got.sizes.iter().filter_map(|s| s.value).collect();
    all.sort_by(f64::total_cmp);
    assert_eq!(all, [1.75, 2.5, 3.625], "{got:?}");
}

/// Without any line it is no drawing, and the bars of its fractions are none.
#[test]
fn fractions_alone_are_no_drawing() {
    let mut sheet = made("plain").sheet();
    sheet.content = String::from("0.6 w\n");
    for (i, [above, below]) in [["3", "4"], ["1", "2"], ["5", "8"]].into_iter().enumerate() {
        let (x, y) = (100.0 + 90.0 * i as f64, 300.0);
        sheet.content += &(print(above, x, y + 4.5, 10.0) + &print(below, x, y - 9.0, 10.0));
        sheet.content += &format!("{} {y} m {} {y} l S\n", x - 1.5, x + 7.0);
    }
    let shot = Shot::open(&painted(sheet.bytes(), 200.0).png());
    assert_eq!(shot.and_then(|s| s.read()).err(), Some(Refusal::Photo));
}

/// A speck beside one number looks like the mark of a foot, and the sheet is not in feet for that. When many have it, it is.
#[test]
fn one_mark_of_a_foot_is_not_the_unit_of_a_scan() {
    let numbers = made("plain").numbers;
    for (marked, foreign) in [(1, None), (10, Some("feet"))] {
        let mut sheet = made("plain").sheet();
        sheet.content = String::from("0.6 w 1.4 w 60 180 180 60 re S 0.6 w\n");
        for (i, number) in numbers.iter().enumerate() {
            let mark = if i < marked { "'" } else { "" };
            let at = [[50.0, 320.0][i % 2], 480.0 - 45.0 * (i / 2) as f64];
            let long = 2.0 * number.parse::<f64>().unwrap();
            let text = format!("{number}{mark}");
            sheet.content += &length(&text, at, long, End::Head(7.0, 2.4), 10.0);
        }
        let shot = Shot::open(&painted(sheet.bytes(), 200.0).png());
        let page = shot.and_then(|s| s.read()).unwrap();
        let marks = page.texts.iter().filter(|t| t.text.contains('\'')).count();
        assert!(marks >= marked.min(5), "{:?}", page.texts);
        assert_eq!(page.sizes_in(None).unwrap().foreign, foreign);
    }
}

/// Four hidden threads as old books draw them, rows of dashes with a tick from one row to the next, as bricks in a wall. From the side
/// some of that reads as letters.
fn hidden_threads() -> String {
    let mut out = String::from("0.5 w\n");
    for (i, [wide, step]) in [[5.4, 4.1], [6.1, 4.4], [4.9, 3.8], [5.7, 4.0]]
        .into_iter()
        .enumerate()
    {
        let left = 290.0 + 75.0 * i as f64;
        for row in 0..7 {
            let y = 190.0 + step * row as f64;
            for k in 0..4 {
                let x = left + (wide + 1.6) * (k as f64 + 0.5 * (row % 2) as f64);
                out += &format!("{x} {y} m {} {y} l S\n", x + wide);
                let [tick, up] = [x + 0.5 * wide, y + 0.7 * step];
                out += &format!("{tick} {y} m {tick} {up} l S\n");
            }
        }
    }
    out
}

/// A sheet that stands upright and has hardly a word: what looks like letters in its hidden threads does not turn it.
#[test]
fn hidden_threads_do_not_say_that_a_sheet_lies_on_its_side() {
    let sheet = made("plain");
    let mut with_threads = sheet.sheet();
    with_threads.content += &hidden_threads();
    for (dpi, look) in [(200.0, "gray"), (300.0, "gray"), (300.0, "noise")] {
        let clean = painted(with_threads.bytes(), dpi);
        let page = Shot::open(&worn(&clean, look, dpi, 7).png()).and_then(|s| s.read());
        let got = page.and_then(|p| p.sizes_in(Some(Unit::Mm)));
        let got = got.unwrap_or_else(|why| panic!("{dpi} {look}: {why}"));
        assert!(right(sheet, &got) >= 8, "{dpi} {look}: {got:?}");
    }
}
