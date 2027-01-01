//! Ink that stands free, is as large as letters, and that nobody read: a number can be lost there, so the person has to know the place.
//! What is a circle, an arrow or a mark of two strokes is none.
//! Provenance: original code.

use super::arrows::Arrow;
use super::grey::Piece;
use super::lines::{Bow, Stroke};
use super::sheet::Slanted;
use crate::shapes::Point;

/// Left, top, right and bottom, in pixels.
pub type Place = [f64; 4];

/// Heights of a capital: how high such a piece is, how long one is whose letters touch, and how far two of one text stand apart.
const HIGH: [f64; 2] = [0.6, 1.5];
const LONG: f64 = 12.0;
const GAP: f64 = 0.9;
/// So much of its box is ink.
const SHARE: [f64; 2] = [0.14, 0.75];
/// With so many places it is no text that is lost, but a drawing of another kind.
const MOST: usize = 200;

fn is_like_letters(p: &Piece, cap: f64) -> bool {
    let (w, h) = (p.wide() as f64 / cap, p.high() as f64 / cap);
    let (long, short) = (w.max(h), w.min(h));
    let is = |v: f64, [low, high]: [f64; 2]| (low..=high).contains(&v);
    let share = p.n as f64 / (p.wide() * p.high()) as f64;
    is(share, SHARE) && (is(long, HIGH) && short > 0.3 || is(short, HIGH) && long < LONG)
}

/// `list`: the pieces of the whole picture. `left`: the number of its piece for each pixel, and 0 where a letter was read. `caps`: the
/// height of the letters, and those that nobody had the time to read.
pub fn pieces(list: &[Piece], left: &[u16], caps: &[f64]) -> Vec<Place> {
    let mut is_left = vec![false; usize::from(u16::MAX) + 1];
    left.iter().for_each(|id| is_left[usize::from(*id)] = true);
    let all = list.iter().filter(|p| is_left[usize::from(p.id)]);
    let of = |p: &Piece| [p.x0, p.y0, p.x1 + 1, p.y1 + 1].map(|v| v as f64);
    let is_like = |p: &&Piece| caps.iter().any(|cap| is_like_letters(p, *cap));
    all.filter(is_like).map(of).collect()
}

fn holds([x0, y0, x1, y1]: Place, [x, y]: Point, more: f64) -> bool {
    x > x0 - more && x < x1 + more && y > y0 - more && y < y1 + more
}

/// A hole, or two of them.
fn is_round(place: Place, bows: &[Bow]) -> bool {
    let size = (place[2] - place[0]).max(place[3] - place[1]);
    let is = |b: &Bow| {
        holds(place, b.circle.centre, 0.0)
            && b.circle.radius > 0.3 * size
            && b.circle.radius * b.sweep > 1.2 * size
    };
    bows.iter().any(is)
}

/// Two strokes or fewer: the cross of a hole, a corner, a dash.
fn is_mark(place: Place, strokes: &[Stroke], cap: f64) -> bool {
    let inside = |s: &&Stroke| holds(place, s.a, 0.1 * cap) && holds(place, s.b, 0.1 * cap);
    strokes.iter().filter(inside).count() <= 2
}

/// The places without those that the lines, circles and arrows of the drawing explain. Pieces of one text are one place.
pub fn places(
    all: &[Place],
    strokes: &[Stroke],
    bows: &[Bow],
    arrows: &[Arrow],
    cap: f64,
) -> Vec<Place> {
    let mut out: Vec<Place> = Vec::new();
    for own in all {
        if out.len() == MOST {
            break;
        }
        let has_tip = arrows.iter().any(|a| holds(*own, a.tip, 0.2 * cap));
        if has_tip || is_round(*own, bows) || is_mark(*own, strokes, cap) {
            continue;
        }
        let mut own = *own;
        // Those that it touches now can touch each other through it.
        while let Some(k) = out.iter().position(|o| are_near(*o, own, GAP * cap)) {
            let o = out.swap_remove(k);
            own = [
                own[0].min(o[0]),
                own[1].min(o[1]),
                own[2].max(o[2]),
                own[3].max(o[3]),
            ];
        }
        out.push(own);
    }
    out.sort_by(|a, b| a[1].total_cmp(&b[1]).then(a[0].total_cmp(&b[0])));
    out
}

/// The places without those whose pieces were all read along a line aslant (aslant.rs). `pieces`: those that the places were made of.
pub fn not_aslant(mut places: Vec<Place>, pieces: &[Place], rows: &[Slanted]) -> Vec<Place> {
    let middle = |p: &Place| [0, 1].map(|k| (p[k] + p[k + 2]) / 2.0);
    let is_read = |p: &Place| rows.iter().any(|r| r.holds(middle(p), 0.0));
    places.retain(|place| {
        let mut its = pieces.iter().filter(|p| holds(*place, middle(p), 0.0));
        !its.all(is_read)
    });
    places
}

fn are_near(a: Place, b: Place, gap: f64) -> bool {
    (0..2).all(|k| a[k] - b[k + 2] < gap && b[k] - a[k + 2] < gap)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scan::fit::{Circle, Sums};

    const CAP: f64 = 24.0;

    fn stroke(a: Point, b: Point) -> Stroke {
        Stroke {
            a,
            b,
            weight: None,
            sums: Sums::default(),
        }
    }

    #[test]
    fn what_was_read_aslant_is_not_unread_and_a_letter_beside_it_is() {
        // A row that rises to the right, with two signs on it, and a third piece beside it.
        let row = Slanted {
            text: "60".into(),
            at: [0.0, 100.0],
            along: [0.8, -0.6],
            long: 40.0,
            cap: CAP,
            unsure: Vec::new(),
        };
        let signs = [[-8.0, 72.0, 12.0, 92.0], [8.0, 60.0, 28.0, 80.0]];
        let place = [-8.0, 60.0, 28.0, 92.0];
        let rows = [row];
        assert!(not_aslant(vec![place], &signs, &rows).is_empty());
        let beside = [signs[0], signs[1], [14.0, 82.0, 28.0, 92.0]];
        assert_eq!(not_aslant(vec![place], &beside, &rows), [place]);
        assert_eq!(not_aslant(vec![place], &signs, &[]), [place]);
    }

    #[test]
    fn a_mark_and_a_hole_are_explained_and_the_letters_of_a_text_are_one_place() {
        // A cross, a hole, and two letters of three strokes side by side.
        let all = [
            [0.0, 0.0, 24.0, 24.0],
            [100.0, 0.0, 124.0, 24.0],
            [200.0, 0.0, 216.0, 24.0],
            [222.0, 0.0, 238.0, 24.0],
        ];
        let mut strokes = vec![
            stroke([0.0, 12.0], [24.0, 12.0]),
            stroke([12.0, 0.0], [12.0, 24.0]),
        ];
        for x in [200.0, 222.0] {
            strokes.push(stroke([x + 2.0, 2.0], [x + 2.0, 22.0]));
            strokes.push(stroke([x + 2.0, 2.0], [x + 14.0, 12.0]));
            strokes.push(stroke([x + 14.0, 12.0], [x + 2.0, 22.0]));
        }
        let hole = Bow {
            circle: Circle {
                centre: [112.0, 12.0],
                radius: 11.0,
            },
            from: 0.0,
            sweep: std::f64::consts::TAU,
            weight: None,
        };
        let got = places(&all, &strokes, &[hole], &[], CAP);
        assert_eq!(got, [[200.0, 0.0, 238.0, 24.0]]);
    }
}
