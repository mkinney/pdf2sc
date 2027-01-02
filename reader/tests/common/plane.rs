//! How far pieces of line and a box are from each other, for tests that do not ask the reader for it.
//! Provenance: original code; school geometry.
#![allow(dead_code)]

use pdf2sc_reader::shapes::Point;

pub fn add(p: Point, way: Point, s: f64) -> Point {
    [p[0] + s * way[0], p[1] + s * way[1]]
}

pub fn turn([x, y]: Point, degrees: f64) -> Point {
    let (sin, cos) = degrees.to_radians().sin_cos();
    [x * cos - y * sin, x * sin + y * cos]
}

pub type Piece = [Point; 2];
/// The least x and y, then the largest.
pub type Letters = [f64; 4];

pub fn to_box([x, y]: Point, b: Letters) -> f64 {
    let out = |v: f64, low: f64, high: f64| (low - v).max(v - high).max(0.0);
    out(x, b[0], b[2]).hypot(out(y, b[1], b[3]))
}

pub fn to_piece(p: Point, [a, b]: Piece) -> f64 {
    let way = [b[0] - a[0], b[1] - a[1]];
    let long = way[0] * way[0] + way[1] * way[1];
    let on = (p[0] - a[0]) * way[0] + (p[1] - a[1]) * way[1];
    let s = if long == 0.0 {
        0.0
    } else {
        (on / long).clamp(0.0, 1.0)
    };
    let at = add(a, way, s);
    (p[0] - at[0]).hypot(p[1] - at[1])
}

pub fn meet([a, b]: Piece, [c, d]: Piece) -> bool {
    let side = |p: Point, q: Point, r: Point| {
        (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0])
    };
    side(a, b, c) * side(a, b, d) < 0.0 && side(c, d, a) * side(c, d, b) < 0.0
}

/// A piece and a box that do not meet are nearest at an end of the piece or at a corner of the box.
pub fn apart(piece: Piece, b: Letters) -> f64 {
    let c = [[b[0], b[1]], [b[2], b[1]], [b[2], b[3]], [b[0], b[3]]];
    if (0..4).any(|i| meet(piece, [c[i], c[(i + 1) % 4]])) {
        return 0.0;
    }
    let ends = piece.map(|p| to_box(p, b));
    let corners = c.map(|p| to_piece(p, piece));
    ends.into_iter()
        .chain(corners)
        .fold(f64::INFINITY, f64::min)
}

pub fn between(a: Piece, b: Piece) -> f64 {
    if meet(a, b) {
        return 0.0;
    }
    let all = [
        to_piece(a[0], b),
        to_piece(a[1], b),
        to_piece(b[0], a),
        to_piece(b[1], a),
    ];
    all.into_iter().fold(f64::INFINITY, f64::min)
}
