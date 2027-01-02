//! What stands in a row of single strokes and is drawn another way than its digits is read, or the row has a doubt there: without its point
//! 62.5 is 625 (#492, the review). And what can be edges of the part stays on the page. Original code.

mod common;

use common::signs::{At, digits, line, signs};
use common::{text, with};
use pdf2sc_reader::{Page, Text};

/// The dimension line that says the height and the pen of the sheet, with this row on another one, level or upright: then the page is turned
/// for it, as a program does.
fn content(words: &str, turn: f64, point: impl Fn(At) -> String) -> String {
    let (sin, cos) = turn.to_radians().sin_cos();
    let row = line([0.0, 0.0], 120.0, 0.0) + &signs(words, [45.0, 3.0], 0.0, point);
    line([40.0, 340.0], 120.0, 0.0)
        + &digits("245", [90.0, 343.0], 0.0)
        + &format!(
            "q {cos:.3} {sin:.3} {:.3} {cos:.3} 200 100 cm\n{row}Q\n",
            -sin
        )
}

fn sheet(words: &str, turn: f64, point: impl Fn(At) -> String) -> Page {
    with(&content(words, turn, point)).read().expect("a page")
}

/// The row that was read beside 245.
fn row(page: &Page) -> &Text {
    let other = |t: &&Text| t.text != "245" && t.text != ".";
    page.texts.iter().find(other).expect("a row")
}

fn disc([x, y]: At, r: f64) -> String {
    let on = |k: f64| {
        let (sin, cos) = (k * std::f64::consts::TAU / 24.0).sin_cos();
        format!("{:.3} {:.3}", x + r * cos, y + r * sin)
    };
    let more: Vec<String> = (1..24).map(|k| on(f64::from(k)) + " l").collect();
    format!("{} m {} h", on(0.0), more.join(" "))
}

/// What stands for a point, from the place on the line of the row where it has to be.
type Draws = fn(At) -> String;

/// The ways in which programs draw a point that are understood.
const READ: [(&str, Draws); 9] = [
    ("a short stroke", |[x, y]| {
        format!("0.5 w {x} {y} m {} {y} l S\n", x + 1.0)
    }),
    ("a filled box", |[x, y]| {
        format!("{} {y} 1 1 re f\n", x - 0.5)
    }),
    ("a filled box with an outline", |[x, y]| {
        format!("0.5 w {} {y} 1 1 re B\n", x - 0.5)
    }),
    ("a disc on the line", |at| disc(at, 0.55) + " f\n"),
    ("a disc over the line", |[x, y]| {
        disc([x, y + 0.5], 0.55) + " f\n"
    }),
    ("a wider pen", |[x, y]| {
        format!("1.3 w {} {y} m {} {y} l S\n", x - 0.5, x + 0.5)
    }),
    ("a red outline", |[x, y]| {
        format!("q 1 0 0 RG 0.5 w {} {y} 1 1 re S Q\n", x - 0.5)
    }),
    ("a stroke of no length", |[x, y]| {
        format!("q 1 J 1.2 w {x} {y} m {x} {y} l S Q\n")
    }),
    ("the same by the pen of the digits", |[x, y]| {
        format!("q 1 J 0.5 w {x} {y} m {x} {y} l S Q\n")
    }),
];

#[test]
fn a_point_is_read_whatever_draws_it() {
    for (name, point) in READ {
        for (words, turn) in [("62.5", 0.0), ("62.5", 90.0), (".625", 0.0), ("7.5", 0.0)] {
            let page = sheet(words, turn, point);
            let row = row(&page);
            assert_eq!(row.text, words, "{name}, {turn}");
            // The net may ask for a digit of these straight ones.
            assert!(row.unclear.iter().all(|d| d.sign != '.'), "{name}: {row:?}");
            // Its ink is off the page with the digits: what stays are the two dimension lines, and the line of the page itself.
            assert_eq!(page.lines.len(), 1 + 2, "{name}");
        }
    }
}

/// Ink in the row that is understood as no sign of it: nobody can say what it is, so the number has a mark of its own.
const DOUBTFUL: [(&str, Draws); 8] = [
    ("a dot at half of the height", |[x, y]| {
        format!("{} {} 1 1 re f\n", x - 0.5, y + 3.5)
    }),
    ("a stroke of dashes", |[x, y]| {
        format!("q [0.4 0.2] 0 d 0.5 w {x} {y} m {} {y} l S Q\n", x + 1.0)
    }),
    ("a dot of a square pen", |[x, y]| {
        format!("q 2 J 1.2 w {x} {y} m {x} {y} l S Q\n")
    }),
    ("one place that is closed", |[x, y]| {
        format!("q 1 J 1.2 w {x} {y} m h S Q\n")
    }),
    ("a comma by another pen", |[x, y]| {
        let y = y + 0.5;
        format!("1.3 w {x} {y} m {} {} l S\n", x - 0.5, y - 2.2)
    }),
    ("a dot on a layer that can be off", |[x, y]| {
        format!("/Rule BDC {} {y} 1 1 re f EMC\n", x - 0.5)
            .replace("/Rule BDC", "/OC << /Type /OCMD >> BDC")
    }),
    ("a dot that is cut", |[x, y]| {
        let x = x - 0.5;
        format!("q {x} {y} 0.9 2 re W n {x} {y} 1 1 re f Q\n")
    }),
    ("a small picture", |[x, y]| {
        let x = x - 0.5;
        format!("q 1 0 0 1 {x} {y} cm BI /W 1 /H 1 /CS /G /BPC 8 ID \0 EI Q\n")
    }),
];

#[test]
fn what_is_left_in_a_row_gives_it_a_doubt() {
    for (name, point) in DOUBTFUL {
        for turn in [0.0, 90.0] {
            let page = sheet("62.5", turn, point);
            assert!(page.drawn_letters == Some(2), "{name}: {:?}", page.texts);
            let has = row(&page).unclear.iter().any(|d| d.sign == '.');
            assert!(has, "{name}, {turn}: {}", row(&page).text);
        }
    }
}

/// The title block of this sheet can be text, and so can the points: as rows of letters are drawn on it, they are read.
#[test]
fn a_point_that_is_text_gives_a_doubt() {
    let rows = (0..4).map(|n| digits("2456724567", [300.0, 200.0 + 20.0 * f64::from(n)], 0.0));
    let sheet = content("62.5", 0.0, |[x, y]| text(".", x - 1.0, y)) + &rows.collect::<String>();
    let page = with(&sheet).read().expect("a page");
    let row = page.texts.iter().find(|t| t.text.replace(' ', "") == "625");
    let row = row.unwrap_or_else(|| panic!("{:?}", page.texts));
    assert!(row.unclear.iter().any(|d| d.sign == '.'));
}

/// A digit by another pen, or one that is a filled shape.
#[test]
fn a_digit_that_is_drawn_another_way_gives_a_doubt() {
    let wide = |at: At| digits("7", [at[0] - 2.0, at[1]], 0.0).replace("0.5 w", "0.9 w");
    let filled = |[x, y]: At| {
        let on = |u: f64, v: f64| format!("{} {}", x - 2.0 + u, y + v);
        let all = [
            [4.0, 8.0],
            [4.0, 7.0],
            [2.5, 0.0],
            [1.5, 0.0],
            [3.0, 7.0],
            [0.0, 7.0],
        ];
        let all: Vec<String> = all.iter().map(|[u, v]| on(*u, *v) + " l").collect();
        format!("{} m {} h f\n", on(0.0, 8.0), all.join(" "))
    };
    let between = |digit: &dyn Fn(At) -> String| {
        let content = line([100.0, 100.0], 120.0, 0.0)
            + &digits("24", [140.0, 103.0], 0.0)
            + &digit([156.0, 103.0])
            + &digits("56", [161.0, 103.0], 0.0);
        with(&content).read().expect("a page")
    };
    for (name, page) in [("a pen", between(&wide)), ("a shape", between(&filled))] {
        let rows = || page.texts.iter();
        assert!(rows().count() > 0, "{name}");
        assert!(rows().any(|t| !t.unclear.is_empty()), "{name}");
    }
}

/// What stands beside a number, or around it, and is none of it: its dimension line between two edges, a frame, the arrows.
#[test]
fn the_lines_beside_a_number_give_none() {
    let plain = line([100.0, 100.0], 120.0, 0.0) + &digits("245", [150.0, 103.0], 0.0);
    for (name, more) in [
        ("edges", "0.5 w 146 85 m 146 125 l S 174 85 m 174 125 l S\n"),
        ("a frame", "0.5 w 146 101 28 13 re S\n"),
        ("a short line under it", "0.5 w 148 101 m 172 101 l S\n"),
        (
            "arrows",
            "178 107 m 186 108.5 l 186 105.5 l h f 142 107 m 134 108.5 l 134 105.5 l h f\n",
        ),
    ] {
        let page = with(&(plain.clone() + more)).read().expect("a page");
        let [row] = &page.texts[..] else {
            panic!("{name}: {:?}", page.texts);
        };
        assert!(row.text == "245" && row.unclear.is_empty(), "{name}");
    }
}

/// A slash that goes over and under the digits stands in the row as any other.
#[test]
fn a_slash_that_is_longer_than_a_digit_is_read() {
    for (words, turn) in [
        ("1/4", 0.0),
        ("1/4", 90.0),
        ("5/6 UNE", 0.0),
        ("2 1/2", 0.0),
    ] {
        let page = sheet(words, turn, |_| String::new());
        let row = row(&page);
        let is_whole = row.text.replace(' ', "") == words.replace(' ', "");
        assert!(is_whole || !row.unclear.is_empty(), "{words}: {}", row.text);
        assert!(row.text.contains('/'), "{words}: {}", row.text);
    }
}

/// Of a fraction that lost its slash or its whole number nothing is sure.
#[test]
fn a_fraction_that_is_not_whole_has_a_doubt() {
    let slash = |[x, y]: At| format!("0.9 w {} {} m {} {} l S\n", x, y - 2.4, x + 5.0, y + 9.6);
    let page = sheet("24.5", 0.0, slash);
    for t in page.texts.iter().filter(|t| t.text != "245") {
        assert!(!t.unclear.is_empty(), "{}", t.text);
    }
    assert!(page.texts.len() > 1);
}

/// A V whose two sides stand upright is taken for a U by the net. A U has a foot, and no doubt.
#[test]
fn a_v_of_two_upright_strokes_has_a_doubt() {
    let of = |words: &str| {
        let page = sheet(words, 0.0, |_| String::new());
        let row = row(&page);
        let has = |d: &pdf2sc_reader::scan::Doubtful| d.sign == 'U' && d.other == Some('V');
        (row.text.clone(), row.unclear.iter().any(has))
    };
    for words in ["VIEW", "2V5"] {
        let (said, is_marked) = of(words);
        assert!(is_marked && said.contains('U'), "{words}: {said}");
    }
    assert_eq!(of("2U5"), ("2U5".into(), false));
}

/// An upright slot of two lines and two arcs, so wide and so high.
fn slot(x: f64, y: f64, wide: f64, high: f64) -> String {
    let (r, k) = (wide / 2.0, 0.5523 * wide / 2.0);
    let (low, top) = (y + r, y + high - r);
    let (left, right) = (x - r, x + r);
    format!(
        "1 w {left} {low} m {left} {top} l S {right} {low} m {right} {top} l S\n\
         {left} {top} m {left} {} {} {} {x} {} c {} {} {right} {} {right} {top} c S\n\
         {left} {low} m {left} {} {} {} {x} {} c {} {} {right} {} {right} {low} c S\n",
        top + k,
        x - k,
        top + r,
        top + r,
        x + k,
        top + r,
        top + k,
        low - k,
        x - k,
        low - r,
        low - r,
        x + k,
        low - r,
        low - k
    )
}

/// A row of zeros alone can be the slots of the part.
#[test]
fn a_row_of_slots_stays_on_the_page() {
    let words = line([100.0, 100.0], 120.0, 0.0) + &digits("245", [150.0, 103.0], 0.0);
    for (wide, high) in [(5.0, 9.6), (8.0, 17.0), (3.0, 8.0)] {
        for count in 2..=6 {
            let row = |more: &str| -> String {
                let one = |n: i32| slot(300.0 + 1.5 * wide * f64::from(n), 200.0, wide, high);
                (0..count).map(one).collect::<String>() + more
            };
            // With a centre line through all of them too, by the same pen.
            for more in ["", "292 204 m 380 204 l S\n"] {
                let slots = row(more);
                let (with, without) = (words.clone() + &slots, slots);
                let [with, without] = [with, without].map(|c| common::with(&c).read().unwrap());
                let said: Vec<&str> = with.texts.iter().map(|t| &t.text[..]).collect();
                assert_eq!(said, ["245"], "{count} of {wide} x {high}");
                assert_eq!(with.lines.len(), without.lines.len() + 1);
                assert_eq!(with.arcs.len(), without.arcs.len());
            }
        }
    }
}

/// Numbers with zeros are numbers.
#[test]
fn zeros_beside_another_digit_are_read() {
    let page = sheet("200", 0.0, |_| String::new());
    assert_eq!(row(&page).text, "200");
}

/// So is a zero that stands a little away from the others on their line.
#[test]
fn a_zero_alone_on_the_line_of_a_number_is_read() {
    for gap in [9.0, 11.0] {
        let words = line([100.0, 100.0], 120.0, 0.0)
            + &digits("0", [130.0, 103.0], 0.0)
            + &digits("245", [130.0 + gap, 103.0], 0.0);
        let page = with(&words).read().expect("a page");
        let said: String = page.texts.iter().map(|t| &t.text[..]).collect();
        let said = said.replace(' ', "");
        assert_eq!(said, "0245", "{gap}");
    }
}
