//! Letters, numbers and small marks in strokes of one pen, as a drawing program draws them, and what the reader makes of a page
//! of them: for the tests of fractions with a level bar.
//! Provenance: original code; the letters are drawn here.

// Each test file takes only what it needs of this.
#![allow(dead_code)]

use pdf2sc_letters::ink::Stroke;
use pdf2sc_letters::{Found, Page, Reader};
use pdf2sc_sheet::Point;

/// The strokes of a letter in a box 6 wide and 10 high, y down.
fn letter(c: char) -> Vec<Vec<Point>> {
    let round = |x: f64, y: f64, rx: f64, ry: f64, from: i32, to: i32| -> Vec<Point> {
        let at = |k: i32| f64::from(from + (to - from) * k / 24).to_radians();
        let point = |k| [x + rx * at(k).cos(), y + ry * at(k).sin()];
        (0..=24).map(point).collect()
    };
    match c {
        '1' => vec![vec![[1.5, 2.0], [3.5, 0.0], [3.5, 10.0]]],
        '2' => {
            let mut all = round(3.0, 2.8, 2.8, 2.8, -170, 30);
            all.extend([[0.2, 10.0], [6.0, 10.0]]);
            vec![all]
        }
        '3' => {
            let mut all = round(3.0, 2.5, 2.5, 2.5, -150, 90);
            all.extend(round(3.0, 7.4, 2.8, 2.6, -90, 150));
            vec![all]
        }
        '4' => vec![vec![[4.5, 10.0], [4.5, 0.0], [0.0, 7.0], [6.0, 7.0]]],
        '5' => {
            let mut all = vec![[5.5, 0.0], [1.0, 0.0], [0.6, 4.4]];
            all.extend(round(3.0, 6.8, 2.8, 3.2, -140, 140));
            vec![all]
        }
        '6' => {
            let mut all = vec![[4.8, 0.0], [1.6, 3.6], [0.3, 6.4]];
            all.extend(round(3.0, 7.0, 2.7, 3.0, 180, 540));
            vec![all]
        }
        '7' => vec![vec![[0.2, 0.0], [5.8, 0.0], [2.0, 10.0]]],
        '8' => vec![
            round(3.0, 2.5, 2.3, 2.5, 90, 450),
            round(3.0, 7.5, 2.8, 2.5, -90, 270),
        ],
        'D' => {
            let mut all = vec![[0.0, 10.0], [0.0, 0.0], [2.0, 0.0]];
            all.extend(round(2.0, 5.0, 4.0, 5.0, -90, 90));
            all.push([0.0, 10.0]);
            vec![all]
        }
        'R' => {
            let mut all = vec![[0.0, 10.0], [0.0, 0.0], [3.0, 0.0]];
            all.extend(round(3.0, 2.6, 2.8, 2.6, -90, 90));
            all.push([0.0, 5.2]);
            vec![all, vec![[3.0, 5.2], [6.0, 10.0]]]
        }
        'I' => vec![vec![[0.0, 0.0], [0.0, 10.0]]],
        'L' => vec![vec![[0.0, 0.0], [0.0, 10.0], [5.0, 10.0]]],
        '.' => vec![vec![[0.5, 9.7], [0.5, 10.0]]],
        ',' => vec![vec![[0.8, 9.5], [0.0, 11.8]]],
        '-' => vec![vec![[0.5, 5.0], [4.0, 5.0]]],
        ' ' => Vec::new(),
        _ => panic!("{c} is not drawn here"),
    }
}

/// From one letter to the next.
fn step(c: char) -> f64 {
    match c {
        'I' | '.' | ',' => 2.5,
        '-' => 6.5,
        ' ' => 6.0,
        _ => 8.5,
    }
}

/// From the left of the first letter to the right of the last one.
pub fn wide(text: &str) -> f64 {
    let all: f64 = text.chars().map(step).sum();
    (all - 2.5).max(0.0)
}

/// The strokes of a text whose capitals have their heads at `y`.
pub fn lines(text: &str, [mut x, y]: Point) -> Vec<Vec<Point>> {
    let mut all = Vec::new();
    for c in text.chars() {
        let own = letter(c).into_iter();
        all.extend(own.map(|l| l.into_iter().map(|[u, v]| [x + u, y + v]).collect()));
        x += step(c);
    }
    all
}

/// A page of such strokes, level or on its side.
pub fn page_of(lines: Vec<Vec<Point>>, pen: f64, on_its_side: bool) -> Page {
    let turned = |[x, y]: Point| match on_its_side {
        true => [y, 200.0 - x],
        false => [x, y],
    };
    let stroke = |points: Vec<Point>| Stroke {
        points: points.into_iter().map(turned).collect(),
        pen,
    };
    Page {
        strokes: lines.into_iter().map(stroke).collect(),
        ..Page::default()
    }
}

/// A page with letters at their places and with straight strokes.
pub fn page(letters: &[(&str, Point)], bars: &[[Point; 2]], on_its_side: bool) -> Page {
    let mut all: Vec<Vec<Point>> = bars.iter().map(|b| b.to_vec()).collect();
    all.extend(letters.iter().flat_map(|(text, at)| lines(text, *at)));
    page_of(all, 0.9, on_its_side)
}

/// A text with one fraction in it, drawn with a level bar: what stands before it, above and below the bar, and behind it.
pub struct Size<'a> {
    pub before: &'a str,
    pub over: &'a str,
    pub under: &'a str,
    pub behind: &'a str,
    /// The clear space between the bar and the digits.
    pub gap: f64,
    /// How far the bar reaches beyond the wider number on each side.
    pub beyond: f64,
    pub pen: f64,
}

impl Size<'_> {
    /// Its strokes. The middle of the bar lies at 60.
    pub fn lines(&self) -> Vec<Vec<Point>> {
        let most = wide(self.over).max(wide(self.under));
        let left = match self.before.is_empty() {
            true => 20.0,
            false => 23.0 + wide(self.before),
        };
        let right = left + most + 2.0 * self.beyond;
        let middle = (left + right) / 2.0;
        let off = self.pen + self.gap;
        let over = [middle - wide(self.over) / 2.0, 50.0 - off];
        let under = [middle - wide(self.under) / 2.0, 60.0 + off];
        [
            vec![vec![[left, 60.0], [right, 60.0]]],
            lines(self.over, over),
            lines(self.under, under),
            lines(self.before, [20.0, 55.0]),
            lines(self.behind, [right + 3.0, 55.0]),
        ]
        .concat()
    }

    pub fn page(&self, on_its_side: bool) -> Page {
        page_of(self.lines(), self.pen, on_its_side)
    }
}

thread_local! {
    static READER: Reader = Reader::new().expect("the numbers of the crate are whole");
}

pub fn read(page: &Page) -> Vec<Found> {
    READER.with(|reader| reader.read(page).expect("a page that can be read").texts)
}

pub fn said(found: &[Found]) -> Vec<&str> {
    found
        .iter()
        .map(|f| f.claim.value().letters.as_str())
        .collect()
}
