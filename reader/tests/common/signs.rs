//! Signs of single strokes on a grid of 2 x 4, as those of tests/unit/make.py but for the 4, whose open form there is read as an H. Original
//! code.

use std::fmt::Write;

/// How far the next sign stands, in points.
const NEXT: f64 = 7.0;
/// The same behind a point.
const POINT: f64 = 3.5;

/// A place of the sheet, from its lower left corner.
pub type At = [f64; 2];

/// The strokes of a sign: places of the grid, each with one digit for how far along and one for how high.
fn strokes(c: char) -> &'static [&'static [[f64; 2]]] {
    match c {
        '1' => &[&[[0.5, 3.2], [1.2, 4.0], [1.2, 0.0]]],
        '2' => &[&[
            [0.0, 4.0],
            [2.0, 4.0],
            [2.0, 2.0],
            [0.0, 2.0],
            [0.0, 0.0],
            [2.0, 0.0],
        ]],
        '4' => &[&[[2.0, 0.0], [2.0, 4.0], [0.0, 1.0], [2.0, 1.0]]],
        '5' => &[&[
            [2.0, 4.0],
            [0.0, 4.0],
            [0.0, 2.0],
            [2.0, 2.0],
            [2.0, 0.0],
            [0.0, 0.0],
        ]],
        '6' => &[&[
            [2.0, 4.0],
            [0.0, 4.0],
            [0.0, 0.0],
            [2.0, 0.0],
            [2.0, 2.0],
            [0.0, 2.0],
        ]],
        '7' => &[&[[0.0, 4.0], [2.0, 4.0], [1.0, 0.0]]],
        '8' => &[
            &[
                [0.5, 0.0],
                [1.5, 0.0],
                [2.0, 0.5],
                [2.0, 1.5],
                [1.5, 2.0],
                [0.5, 2.0],
                [0.0, 1.5],
                [0.0, 0.5],
                [0.5, 0.0],
            ],
            &[
                [0.5, 2.0],
                [1.5, 2.0],
                [2.0, 2.5],
                [2.0, 3.5],
                [1.5, 4.0],
                [0.5, 4.0],
                [0.0, 3.5],
                [0.0, 2.5],
                [0.5, 2.0],
            ],
        ],
        // Longer than a digit, over and under it.
        '/' => &[&[[0.0, -1.2], [3.0, 4.8]]],
        'U' => &[&[
            [0.0, 4.0],
            [0.0, 1.0],
            [0.7, 0.0],
            [1.9, 0.0],
            [2.6, 1.0],
            [2.6, 4.0],
        ]],
        // Two upright strokes that meet in a point.
        'V' => &[&[[0.0, 4.0], [0.0, 1.3], [1.3, 0.0], [2.6, 1.3], [2.6, 4.0]]],
        'I' => &[&[[1.0, 0.0], [1.0, 4.0]]],
        'E' => &[
            &[[2.0, 4.0], [0.0, 4.0], [0.0, 0.0], [2.0, 0.0]],
            &[[0.0, 2.0], [1.6, 2.0]],
        ],
        'W' => &[&[[0.0, 4.0], [0.7, 0.0], [1.5, 3.2], [2.3, 0.0], [3.0, 4.0]]],
        _ => &[&[[0.0, 0.0], [2.0, 0.0], [2.0, 4.0], [0.0, 4.0], [0.0, 0.0]]],
    }
}

/// Signs 8 points high from this place on, turned by so many degrees, each stroke by the pen of 0.5. `point` draws what stands for a point,
/// from the place on the line of the row where it has to be.
pub fn signs(words: &str, [x, y]: At, turn: f64, point: impl Fn(At) -> String) -> String {
    let (sin, cos) = turn.to_radians().sin_cos();
    let on = |u: f64, v: f64| [x + u * cos - v * sin, y + u * sin + v * cos];
    let mut out = String::new();
    let mut along = 0.0;
    for c in words.chars() {
        if c == '.' {
            out += &point(on(along + 0.5, 0.0));
            along += POINT;
            continue;
        }
        for stroke in strokes(c).iter().filter(|_| c != ' ') {
            out += "0.5 w ";
            for (k, [u, v]) in stroke.iter().enumerate() {
                let [a, b] = on(along + 2.0 * u, 2.0 * v);
                let way = if k == 0 { 'm' } else { 'l' };
                write!(out, "{a:.3} {b:.3} {way} ").expect("written");
            }
            out += "S\n";
        }
        along += if c == ' ' { NEXT / 2.0 } else { NEXT };
    }
    out
}

/// The same without a point.
pub fn digits(words: &str, at: At, turn: f64) -> String {
    signs(words, at, turn, |_| String::new())
}

/// A dimension line with arrows, from here so far along this angle.
pub fn line([x, y]: At, long: f64, turn: f64) -> String {
    let (sin, cos) = turn.to_radians().sin_cos();
    let on = |u: f64, v: f64| format!("{:.3} {:.3}", x + u * cos - v * sin, y + u * sin + v * cos);
    format!(
        "0.3 w {} m {} l S {} m {} l {} l h f {} m {} l {} l h f\n",
        on(0.0, 0.0),
        on(long, 0.0),
        on(0.0, 0.0),
        on(8.0, 1.5),
        on(8.0, -1.5),
        on(long, 0.0),
        on(long - 8.0, 1.5),
        on(long - 8.0, -1.5)
    )
}
