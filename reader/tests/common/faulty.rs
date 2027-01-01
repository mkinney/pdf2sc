//! Made-up sheets with what real scans have and clean drawings have not: much small print, small points, a shaded picture, ends of
//! dimension lines that are no slim arrows. Each number stands at a line of its own. Original code.
#![allow(dead_code)] // the tests and examples/worn each use a part of it

use crate::common::Sheet;

/// How a dimension line ends.
#[derive(Clone, Copy, PartialEq)]
pub enum End {
    /// Filled: how long and how wide, in points.
    Head(f64, f64),
    Slash,
    Dot,
    Bare,
}

pub struct Made {
    pub name: &'static str,
    /// How large the letters of the sizes are, in points of the font.
    pub size: f64,
    pub ends: End,
    pub numbers: [&'static str; 10],
    /// Lines of small print, and the size of its letters.
    pub print: usize,
    pub small: f64,
    /// The lines are as long as their numbers say.
    pub scaled: bool,
    pub shaded: bool,
}

const WHOLE: [&str; 10] = ["100", "50", "62", "37", "88", "24", "45", "64", "75", "42"];
const POINTS: [&str; 10] = [
    "62.5", "37.5", "88.4", "24.2", "45.5", "64.8", "71.3", "41.9", "95.6", "33.1",
];
const PRINT: [&str; 4] = [
    "REMOVE ALL BURRS AND BREAK SHARP EDGES BEFORE THE PARTS ARE CLEANED AND PACKED FOR THE NEXT SHOP",
    "THIS SHEET WAS MADE UP TO TEST A READER AND SHOWS NO REAL PART OF ANY KIND OR MAKER WHATEVER",
    "PAINT WITH TWO COATS OF GREY AND LET EACH OF THEM DRY WELL IN A WARM ROOM WITHOUT ANY DUST IN IT",
    "HOLES ARE FREE OF CHIPS AND THREADS ARE OILED BY HAND WHEN THE PARTS LEAVE THE SHOP FOR THE STORE",
];

/// Faces as of a picture in 3D, with a line around each.
pub const FACES: &str =
    "0.62 g 0.2 G 400 170 90 60 re B 0.75 g 400 230 m 430 255 l 520 255 l 490 230 l b
0.5 g 490 170 m 520 195 l 520 255 l 490 230 l b 0 g 0 G
";

const PLAIN: Made = Made {
    name: "plain",
    size: 10.0,
    ends: End::Head(7.0, 2.4),
    numbers: WHOLE,
    print: 0,
    small: 4.5,
    scaled: true,
    shaded: false,
};

pub const ALL: [Made; 9] = [
    PLAIN,
    Made {
        name: "small print",
        size: 11.0,
        print: 10,
        ..PLAIN
    },
    Made {
        name: "small print and points",
        numbers: POINTS,
        size: 11.0,
        print: 10,
        scaled: false,
        ..PLAIN
    },
    Made {
        name: "points without a scale",
        numbers: POINTS,
        size: 8.0,
        scaled: false,
        ..PLAIN
    },
    Made {
        name: "shaded",
        numbers: POINTS,
        shaded: true,
        ..PLAIN
    },
    Made {
        name: "wide heads",
        ends: End::Head(4.0, 4.6),
        ..PLAIN
    },
    Made {
        name: "slashes",
        ends: End::Slash,
        ..PLAIN
    },
    Made {
        name: "dots",
        ends: End::Dot,
        ..PLAIN
    },
    Made {
        name: "bare",
        ends: End::Bare,
        ..PLAIN
    },
];

pub fn made(name: &str) -> &'static Made {
    ALL.iter().find(|m| m.name == name).unwrap()
}

/// `text` with its left end at x, so large.
pub fn print(text: &str, x: f64, y: f64, size: f64) -> String {
    format!("BT /F1 {size} Tf 1 0 0 1 {x} {y} Tm ({text}) Tj ET\n")
}

/// Points that a text of digits is wide in Helvetica.
pub fn wide(text: &str, size: f64) -> f64 {
    let one = |c: char| if ".,".contains(c) { 0.278 } else { 0.556 };
    text.chars().map(one).sum::<f64>() * size
}

impl End {
    /// At the end of a level line. `way`: 1 when it is its right end.
    fn draw(self, x: f64, y: f64, way: f64) -> String {
        match self {
            End::Head(long, wide) => {
                let (back, up, down) = (x - long * way, y + wide / 2.0, y - wide / 2.0);
                format!("{x} {y} m {back} {up} l {back} {down} l f\n")
            }
            End::Slash => {
                let [a, b, c, d] = [x - 3.0, y - 3.0, x + 3.0, y + 3.0];
                format!("{a} {b} m {c} {d} l S\n")
            }
            End::Dot => format!("q 3.6 w 1 J {x} {y} m {x} {y} l S Q\n"),
            End::Bare => String::new(),
        }
    }
}

/// A level length with its number above it, and the lines that it goes to.
pub fn length(number: &str, [x, y]: [f64; 2], long: f64, ends: End, size: f64) -> String {
    let to = x + long;
    let mut out = format!("{x} {y} m {to} {y} l S\n");
    for at in [x, to] {
        out += &format!("{at} {} m {at} {} l S\n", y - 16.0, y + 5.0);
    }
    out += &(ends.draw(x, y, -1.0) + &ends.draw(to, y, 1.0));
    out + &print(number, x + (long - wide(number, size)) / 2.0, y + 3.0, size)
}

impl Made {
    pub fn values(&self) -> Vec<f64> {
        self.numbers.iter().map(|n| n.parse().unwrap()).collect()
    }

    pub fn sheet(&self) -> Sheet {
        let mut out = String::from("0.6 w\n");
        for (i, number) in self.numbers.iter().enumerate() {
            let (x, y) = ([50.0, 320.0][i % 2], 480.0 - 45.0 * (i / 2) as f64);
            let long = if self.scaled {
                2.0 * number.parse::<f64>().unwrap()
            } else {
                // No two of them say the same scale.
                90.0 + 13.0 * ((i * 7) % 10) as f64
            };
            out += &length(number, [x, y], long, self.ends, self.size);
        }
        // The part, with nothing at it.
        out += "1.4 w 60 180 180 60 re S 0.6 w\n";
        for k in 0..self.print {
            let line = PRINT[k % PRINT.len()];
            out += &print(line, 40.0, 150.0 - 11.0 * k as f64, self.small);
        }
        if self.shaded {
            out += FACES;
        }
        Sheet {
            content: out,
            box_: "0 0 600 520",
            ..Sheet::default()
        }
    }
}

/// An A3 sheet with the ten sizes, so many rows of small print over them, and so many rows of large words beside them. Each height of
/// letters is looked at by itself.
pub fn crowded(small: usize, large: usize) -> Sheet {
    let mut out = made("small print and points").sheet().content;
    for k in 0..small {
        out += &print(PRINT[k % PRINT.len()], 30.0, 500.0 + 6.5 * k as f64, 4.5);
    }
    for k in 0..large {
        let words: String = PRINT[k % PRINT.len()].chars().take(30).collect();
        out += &print(&words, 620.0, 20.0 + 31.0 * k as f64, 27.0);
    }
    Sheet {
        content: out,
        box_: "0 0 1190 842",
        ..Sheet::default()
    }
}
